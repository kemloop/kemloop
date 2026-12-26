//! Reaching nodes outside the local network (`spec/05-mailbox-protocol.md` §9).
//!
//! Home routers refuse incoming connections, so two homes cannot connect by
//! themselves. [iroh](https://github.com/n0-computer/iroh) solves it without
//! opening ports: a node keeps a connection to a public *bridge* (a relay) and
//! publishes, under its own key, which bridge that is. Whoever knows the node's
//! peer id reaches it through the bridge, which passes the traffic, encrypted
//! between the two ends. iroh can also connect them directly; Kemloop does not
//! let it, so that only the bridge sees IP addresses (ADR 0016).
//!
//! This module presents such connections to libp2p as one more transport, next
//! to QUIC. The address of a node on it is just `/p2p/<peer id>`: iroh and
//! libp2p both identify a peer by the same Ed25519 key.

use std::future::Future;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{ready, Context, Poll};
use std::time::Duration;

use futures::future::BoxFuture;
use futures::{AsyncRead, AsyncWrite, FutureExt};
use iroh::address_lookup::{PkarrPublisher, PkarrResolver, N0_DNS_PKARR_RELAY_PROD};
use iroh::dns::{BoxIter, DnsError, DnsResolver, Resolver, TxtRecordData};
use iroh::endpoint::{self, presets, Connection, RecvStream, SendStream, Side};
use iroh::{Endpoint, EndpointId, RelayMap, RelayMode, RelayUrl, SecretKey, Watcher};
use libp2p::core::muxing::StreamMuxerEvent;
use libp2p::core::transport::{DialOpts, ListenerId, TransportError, TransportEvent};
use libp2p::core::StreamMuxer;
use libp2p::multiaddr::Protocol;
use libp2p::{identity, Multiaddr, PeerId, Transport};
use tokio::sync::mpsc;

/// The protocol name inside the TLS handshake.
const ALPN: &[u8] = b"/kemloop/outside/1";
/// How long to try to reach a node: through a bridge it takes a second or two,
/// more on mobile data, and a computer that is off never answers.
const DIAL_WAIT: Duration = Duration::from_secs(12);

/// Which public services introduce the two ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bridges {
    /// Relay URLs. Empty: the public ones of the iroh project.
    pub relays: Vec<String>,
    /// Where nodes publish which relay they use (a pkarr relay).
    pub directory: String,
    /// The open network to join ([`crate::entry`]): clients find its nodes there
    /// without knowing any, and nodes announce themselves in it, for anyone to
    /// use. `None` to reach only nodes whose peer id is known.
    pub network: Option<String>,
}

impl Bridges {
    /// The public bridges and the global Kemloop network.
    pub fn global() -> Self {
        Self {
            network: Some(crate::entry::GLOBAL.to_owned()),
            ..Self::default()
        }
    }
}

impl Default for Bridges {
    fn default() -> Self {
        Self {
            relays: Vec::new(),
            directory: N0_DNS_PKARR_RELAY_PROD.to_owned(),
            network: None,
        }
    }
}

/// The address of a node outside the local network: `/p2p/<peer id>`.
pub fn address(peer: PeerId) -> Multiaddr {
    Multiaddr::empty().with(Protocol::P2p(peer))
}

/// The peer id, if this is the address of a node outside the local network.
pub fn peer_of(addr: &Multiaddr) -> Option<PeerId> {
    let mut parts = addr.iter();
    match (parts.next(), parts.next()) {
        (Some(Protocol::P2p(peer)), None) => Some(peer),
        _ => None,
    }
}

pub(crate) fn endpoint_id(peer: &PeerId) -> Option<EndpointId> {
    // An Ed25519 peer id holds the public key itself.
    let key = identity::PublicKey::try_decode_protobuf(peer.as_ref().digest()).ok()?;
    EndpointId::from_bytes(&key.try_into_ed25519().ok()?.to_bytes()).ok()
}

fn peer_id(id: &EndpointId) -> Option<PeerId> {
    let key = identity::ed25519::PublicKey::try_from_bytes(id.as_bytes()).ok()?;
    Some(identity::PublicKey::from(key).to_peer_id())
}

/// Resolves names as any other program of the device does. The resolver of iroh
/// reads the system's DNS servers itself, which on Android needs Java code and
/// ignores the user's private DNS.
#[derive(Debug)]
struct SystemDns;

impl SystemDns {
    fn lookup<T: Send + 'static>(
        host: String,
        pick: fn(IpAddr) -> Option<T>,
    ) -> BoxFuture<'static, Result<BoxIter<T>, DnsError>> {
        async move {
            // A name that does not resolve gives no addresses.
            let found: Vec<T> = tokio::net::lookup_host((host.trim_end_matches('.'), 0))
                .await
                .map(|list| list.filter_map(|a| pick(a.ip())).collect())
                .unwrap_or_default();
            Ok(Box::new(found.into_iter()) as BoxIter<T>)
        }
        .boxed()
    }
}

impl Resolver for SystemDns {
    fn lookup_ipv4(&self, host: String) -> BoxFuture<'static, Result<BoxIter<Ipv4Addr>, DnsError>> {
        Self::lookup(host, |ip| match ip {
            IpAddr::V4(ip) => Some(ip),
            IpAddr::V6(_) => None,
        })
    }

    fn lookup_ipv6(&self, host: String) -> BoxFuture<'static, Result<BoxIter<Ipv6Addr>, DnsError>> {
        Self::lookup(host, |ip| match ip {
            IpAddr::V4(_) => None,
            IpAddr::V6(ip) => Some(ip),
        })
    }

    fn lookup_txt(
        &self,
        _: String,
    ) -> BoxFuture<'static, Result<BoxIter<TxtRecordData>, DnsError>> {
        // Only the DNS form of the directory needs them; Kemloop asks over HTTPS.
        async { Ok(Box::new(std::iter::empty()) as BoxIter<TxtRecordData>) }.boxed()
    }

    fn clear_cache(&self) {}

    fn reset(&self) -> Box<dyn Resolver> {
        Box::new(Self)
    }
}

/// Starts iroh with the libp2p key. Only a node (`serve`) publishes which
/// bridge it uses; a client can reach nodes but not be reached.
pub(crate) async fn bind(
    keypair: &identity::Keypair,
    bridges: &Bridges,
    serve: bool,
) -> io::Result<Endpoint> {
    let key = keypair
        .clone()
        .try_into_ed25519()
        .map_err(io::Error::other)?;
    let secret: [u8; 32] = key.secret().as_ref().try_into().map_err(io::Error::other)?;
    // Two Kemloop peers always agree on the post-quantum exchange; the bridges
    // themselves may only know the classical ones.
    let mut provider = rustls::crypto::aws_lc_rs::default_provider();
    let hybrid = rustls::crypto::aws_lc_rs::kx_group::X25519MLKEM768;
    provider.kx_groups.retain(|g| g.name() != hybrid.name());
    provider.kx_groups.insert(0, hybrid);

    let relays = if bridges.relays.is_empty() {
        RelayMode::Default
    } else {
        let urls = bridges
            .relays
            .iter()
            .map(|r| r.parse::<RelayUrl>().map_err(io::Error::other))
            .collect::<io::Result<Vec<_>>>()?;
        RelayMode::Custom(RelayMap::from_iter(urls))
    };
    let directory: url::Url = bridges.directory.parse().map_err(io::Error::other)?;
    let mut builder = Endpoint::builder(presets::Empty)
        // Only the bridge: a direct connection would show each end the IP
        // address of the other.
        .clear_ip_transports()
        .crypto_provider(Arc::new(provider))
        .secret_key(SecretKey::from_bytes(&secret))
        .relay_mode(relays)
        .dns_resolver(DnsResolver::custom(SystemDns))
        .address_lookup(PkarrResolver::builder(directory.clone()));
    if serve {
        // Publishes the bridge only, never the computer's IP addresses.
        builder = builder
            .alpns(vec![ALPN.to_vec()])
            .address_lookup(PkarrPublisher::builder(directory));
    }
    builder.bind().await.map_err(io::Error::other)
}

/// Whether the endpoint is connected to a bridge, so that others can reach it.
pub(crate) fn connected(endpoint: &Endpoint) -> bool {
    endpoint
        .home_relay_status()
        .get()
        .iter()
        .any(|r| r.is_connected())
}

/// Errors of the transport.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("no answer outside the local network")]
    Timeout,
    #[error("the peer's key is not valid")]
    Key,
    #[error("outside connection: {0}")]
    Connect(String),
    #[error(transparent)]
    Connection(#[from] endpoint::ConnectionError),
}

type Upgrade = BoxFuture<'static, Result<(PeerId, Muxer), Error>>;

/// The libp2p transport over iroh.
pub(crate) struct OutsideTransport {
    endpoint: Endpoint,
    own: PeerId,
    listener: Option<Listener>,
}

struct Listener {
    id: ListenerId,
    announced: bool,
    incoming: mpsc::Receiver<endpoint::Incoming>,
    accept: tokio::task::JoinHandle<()>,
}

impl OutsideTransport {
    pub(crate) fn new(endpoint: Endpoint, own: PeerId) -> Self {
        Self {
            endpoint,
            own,
            listener: None,
        }
    }
}

impl Drop for OutsideTransport {
    fn drop(&mut self) {
        if let Some(l) = &self.listener {
            l.accept.abort();
        }
        // Says goodbye to the bridge and the peers.
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let endpoint = self.endpoint.clone();
            runtime.spawn(async move { endpoint.close().await });
        }
    }
}

async fn within<T>(f: impl Future<Output = Result<T, Error>>) -> Result<T, Error> {
    tokio::time::timeout(DIAL_WAIT, f)
        .await
        .unwrap_or(Err(Error::Timeout))
}

impl Transport for OutsideTransport {
    type Output = (PeerId, Muxer);
    type Error = Error;
    type ListenerUpgrade = Upgrade;
    type Dial = Upgrade;

    fn listen_on(
        &mut self,
        id: ListenerId,
        addr: Multiaddr,
    ) -> Result<(), TransportError<Self::Error>> {
        if peer_of(&addr) != Some(self.own) || self.listener.is_some() {
            return Err(TransportError::MultiaddrNotSupported(addr));
        }
        let (tx, incoming) = mpsc::channel(16);
        let endpoint = self.endpoint.clone();
        let accept = tokio::spawn(async move {
            while let Some(i) = endpoint.accept().await {
                if tx.send(i).await.is_err() {
                    break;
                }
            }
        });
        self.listener = Some(Listener {
            id,
            announced: false,
            incoming,
            accept,
        });
        Ok(())
    }

    fn remove_listener(&mut self, id: ListenerId) -> bool {
        match self.listener.take_if(|l| l.id == id) {
            Some(l) => {
                l.accept.abort();
                true
            }
            None => false,
        }
    }

    fn dial(
        &mut self,
        addr: Multiaddr,
        _opts: DialOpts,
    ) -> Result<Self::Dial, TransportError<Self::Error>> {
        let Some(peer) = peer_of(&addr) else {
            return Err(TransportError::MultiaddrNotSupported(addr));
        };
        let id = endpoint_id(&peer).ok_or(TransportError::Other(Error::Key))?;
        let endpoint = self.endpoint.clone();
        Ok(within(async move {
            let c = endpoint
                .connect(id, ALPN)
                .await
                .map_err(|e| Error::Connect(e.to_string()))?;
            Ok((peer, Muxer::new(c)))
        })
        .boxed())
    }

    fn poll(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<TransportEvent<Self::ListenerUpgrade, Self::Error>> {
        let own = address(self.own);
        let Some(l) = &mut self.listener else {
            // A listener added later is polled by the swarm right away.
            return Poll::Pending;
        };
        if !l.announced {
            l.announced = true;
            return Poll::Ready(TransportEvent::NewAddress {
                listener_id: l.id,
                listen_addr: own,
            });
        }
        match ready!(l.incoming.poll_recv(cx)) {
            Some(incoming) => Poll::Ready(TransportEvent::Incoming {
                listener_id: l.id,
                upgrade: within(async move {
                    let c = incoming.await.map_err(|e| Error::Connect(e.to_string()))?;
                    let peer = peer_id(&c.remote_id()).ok_or(Error::Key)?;
                    Ok((peer, Muxer::new(c)))
                })
                .boxed(),
                local_addr: own,
                // Who it is becomes known with the handshake.
                send_back_addr: Multiaddr::empty(),
            }),
            None => {
                let listener_id = l.id;
                self.listener = None;
                Poll::Ready(TransportEvent::ListenerClosed {
                    listener_id,
                    reason: Ok(()),
                })
            }
        }
    }
}

type Opening = BoxFuture<'static, Result<(SendStream, RecvStream), endpoint::ConnectionError>>;

/// One connection, with its streams as libp2p expects them.
pub(crate) struct Muxer {
    connection: Connection,
    inbound: Opening,
    outbound: Option<Opening>,
}

impl Muxer {
    fn new(connection: Connection) -> Self {
        tracing::debug!(
            dialed = connection.side() == Side::Client,
            "outside connection"
        );
        Self {
            inbound: Self::accept(&connection),
            outbound: None,
            connection,
        }
    }

    fn accept(c: &Connection) -> Opening {
        let c = c.clone();
        async move { c.accept_bi().await }.boxed()
    }
}

impl StreamMuxer for Muxer {
    type Substream = Stream;
    type Error = Error;

    fn poll_inbound(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Result<Self::Substream, Self::Error>> {
        let got = ready!(self.inbound.poll_unpin(cx));
        self.inbound = Self::accept(&self.connection);
        Poll::Ready(got.map(Stream::new).map_err(Error::from))
    }

    fn poll_outbound(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Result<Self::Substream, Self::Error>> {
        let c = self.connection.clone();
        let opening = self
            .outbound
            .get_or_insert_with(|| async move { c.open_bi().await }.boxed());
        let got = ready!(opening.poll_unpin(cx));
        self.outbound = None;
        Poll::Ready(got.map(Stream::new).map_err(Error::from))
    }

    fn poll_close(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.connection.close(0u32.into(), b"");
        Poll::Ready(Ok(()))
    }

    fn poll(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
    ) -> Poll<Result<StreamMuxerEvent, Self::Error>> {
        // The end of the connection shows in `poll_inbound`.
        Poll::Pending
    }
}

/// One stream of a connection.
pub(crate) struct Stream {
    send: SendStream,
    recv: RecvStream,
}

impl Stream {
    fn new((send, recv): (SendStream, RecvStream)) -> Self {
        Self { send, recv }
    }
}

impl AsyncRead for Stream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut [u8],
    ) -> Poll<io::Result<usize>> {
        self.recv.poll_read(cx, buf).map_err(Into::into)
    }
}

impl AsyncWrite for Stream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.send)
            .poll_write(cx, buf)
            .map_err(Into::into)
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        // iroh sends what is written without waiting for more.
        Poll::Ready(Ok(()))
    }

    fn poll_close(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        // An error means that it was closed before.
        let _ = self.send.finish();
        Poll::Ready(Ok(()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iroh::EndpointAddr;
    use iroh_relay::server::{RelayConfig, Server, ServerConfig};

    #[test]
    fn one_key_two_names() {
        let peer = identity::Keypair::generate_ed25519().public().to_peer_id();
        assert_eq!(peer_id(&endpoint_id(&peer).unwrap()), Some(peer));
        assert_eq!(peer_of(&address(peer)), Some(peer));
        let near: Multiaddr = format!("/ip4/192.168.1.2/udp/4100/quic-v1/p2p/{peer}")
            .parse()
            .unwrap();
        assert_eq!(peer_of(&near), None);
        assert_eq!(endpoint_id(&PeerId::random()), None, "not an Ed25519 key");
    }

    /// The gate of the first step of PRP-0003: neither end learns the other's
    /// IP address, even when both are on one computer and could connect directly.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn neither_end_learns_an_ip_address() {
        let mut config = ServerConfig::default();
        config.relay = Some(RelayConfig::new((Ipv4Addr::LOCALHOST, 0)));
        let relay = Server::spawn(config).await.unwrap();
        let relay_url = format!("http://{}", relay.http_addr().unwrap());
        let bridges = Bridges {
            relays: vec![relay_url.clone()],
            directory: "http://localhost:1/pkarr".into(),
            network: None,
        };
        let key = identity::Keypair::generate_ed25519;
        let node = bind(&key(), &bridges, true).await.unwrap();
        let client = bind(&key(), &bridges, false).await.unwrap();
        node.online().await;

        let to = EndpointAddr::new(node.id()).with_relay_url(relay_url.parse().unwrap());
        let (dialed, accepted) =
            tokio::join!(async { client.connect(to, ALPN).await.unwrap() }, async {
                node.accept().await.unwrap().await.unwrap()
            },);
        // iroh looks for a direct path during the first moments of a connection.
        for _ in 0..20 {
            for end in [&dialed, &accepted] {
                let paths = end.paths();
                assert!(paths.iter().count() > 0);
                assert!(paths.iter().all(|p| p.is_relay()));
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        for endpoint in [&node, &client] {
            assert!(endpoint.bound_sockets().is_empty());
            assert_eq!(endpoint.addr().ip_addrs().count(), 0);
        }
    }
}
