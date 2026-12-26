//! Finding mailbox nodes on the local network without typing addresses
//! (`spec/05-mailbox-protocol.md` §8).
//!
//! A device sends a small UDP query to the broadcast address of its network.
//! Every node there answers it directly with its QUIC port and peer id. The
//! address to use is the one the answer came from, so an answer can never point
//! at another computer. Only the node waits for broadcasts: a phone just asks,
//! which needs no special permission or multicast lock on Android.
//!
//! An answer proves nothing about the node, like any address in the network:
//! QUIC checks the peer id on connecting, and nodes only see encrypted envelopes.

use std::collections::BTreeMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;

use libp2p::multiaddr::Protocol;
use libp2p::{Multiaddr, PeerId};
use tokio::net::UdpSocket;
use tokio::time::{timeout_at, Instant};

/// UDP port on which nodes wait for queries.
pub const LAN_PORT: u16 = 24100;
/// How long [`find`] waits for answers by default.
pub const FIND_WAIT: Duration = Duration::from_millis(1500);

const QUERY_MAGIC: &[u8; 5] = b"KLLQ\x01";
const REPLY_MAGIC: &[u8; 5] = b"KLLR\x01";
const NONCE_LEN: usize = 16;
/// Queries are padded to this length, longer than any answer, so that a node
/// cannot be used to amplify traffic.
const QUERY_LEN: usize = 128;
/// After the first answer, how much longer to wait for other nodes.
const MORE_WAIT: Duration = Duration::from_millis(500);

fn query(nonce: &[u8; NONCE_LEN]) -> Vec<u8> {
    let mut q = Vec::with_capacity(QUERY_LEN);
    q.extend_from_slice(QUERY_MAGIC);
    q.extend_from_slice(nonce);
    q.resize(QUERY_LEN, 0);
    q
}

fn parse_query(bytes: &[u8]) -> Option<&[u8]> {
    if bytes.len() != QUERY_LEN {
        return None;
    }
    bytes.strip_prefix(QUERY_MAGIC)?.get(..NONCE_LEN)
}

fn reply(nonce: &[u8], port: u16, peer: &PeerId) -> Vec<u8> {
    let mut r = Vec::with_capacity(QUERY_LEN);
    r.extend_from_slice(REPLY_MAGIC);
    r.extend_from_slice(nonce);
    r.extend_from_slice(&port.to_be_bytes());
    r.extend_from_slice(&peer.to_bytes());
    r
}

fn parse_reply(bytes: &[u8], nonce: &[u8; NONCE_LEN]) -> Option<(u16, PeerId)> {
    let rest = bytes.strip_prefix(REPLY_MAGIC)?.strip_prefix(nonce)?;
    let (port, peer) = rest.split_first_chunk::<2>()?;
    let port = u16::from_be_bytes(*port);
    Some((port, PeerId::from_bytes(peer).ok()?)).filter(|(p, _)| *p != 0)
}

/// Whether an address belongs to this computer or a private network.
fn is_local(ip: Ipv4Addr) -> bool {
    ip.is_loopback() || ip.is_private() || ip.is_link_local()
}

/// This computer's IPv4 addresses on its networks (none when it is on no network).
pub fn local_addresses() -> Vec<Ipv4Addr> {
    let mut list: Vec<Ipv4Addr> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|i| match i.ip() {
            IpAddr::V4(ip) if !ip.is_loopback() && !ip.is_link_local() => Some(ip),
            _ => None,
        })
        .collect();
    list.sort();
    list
}

/// Answers the queries of the local network for one node.
pub(crate) struct Responder {
    socket: UdpSocket,
}

impl Responder {
    pub(crate) async fn bind(port: u16) -> io::Result<Self> {
        Ok(Self {
            socket: UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)).await?,
        })
    }

    /// Runs until dropped: the node listens for QUIC on `port` as `peer`.
    pub(crate) async fn run(self, port: u16, peer: PeerId) {
        let mut buf = [0u8; 512];
        loop {
            // Windows reports a send that nobody received as an error of the
            // next receive; it says nothing about this socket.
            let Ok((n, from)) = self.socket.recv_from(&mut buf).await else {
                tokio::time::sleep(Duration::from_millis(50)).await;
                continue;
            };
            let IpAddr::V4(ip) = from.ip() else { continue };
            if !is_local(ip) {
                continue;
            }
            if let Some(nonce) = parse_query(&buf[..n]) {
                let _ = self.socket.send_to(&reply(nonce, port, &peer), from).await;
            }
        }
    }
}

/// The sockets to ask from, each with where to send the query: this computer,
/// and the broadcast address of every network it is on.
async fn askers(port: u16) -> Vec<(UdpSocket, Vec<SocketAddrV4>)> {
    let mut from = vec![(
        Ipv4Addr::LOCALHOST,
        vec![SocketAddrV4::new(Ipv4Addr::LOCALHOST, port)],
    )];
    for i in if_addrs::get_if_addrs().unwrap_or_default() {
        if let if_addrs::IfAddr::V4(a) = i.addr {
            if !a.ip.is_loopback() {
                let mut to = vec![SocketAddrV4::new(Ipv4Addr::BROADCAST, port)];
                to.extend(a.broadcast.map(|b| SocketAddrV4::new(b, port)));
                from.push((a.ip, to));
            }
        }
    }
    if from.len() == 1 {
        // The list of networks is not available: let the system choose one.
        from.push((
            Ipv4Addr::UNSPECIFIED,
            vec![SocketAddrV4::new(Ipv4Addr::BROADCAST, port)],
        ));
    }
    let mut out = Vec::new();
    for (ip, to) in from {
        if let Ok(s) = UdpSocket::bind((ip, 0)).await {
            if s.set_broadcast(true).is_ok() {
                out.push((s, to));
            }
        }
    }
    out
}

/// Looks for nodes on this computer and its local networks, for at most `wait`.
/// Returns one address per node, ending in `/p2p/<peer id>`.
pub async fn find(port: u16, wait: Duration) -> Vec<Multiaddr> {
    let mut nonce = [0u8; NONCE_LEN];
    if getrandom::fill(&mut nonce).is_err() {
        return Vec::new();
    }
    let packet = query(&nonce);
    let end = Instant::now() + wait;
    let (tx, mut rx) = tokio::sync::mpsc::channel(64);
    let mut tasks = tokio::task::JoinSet::new();
    for (socket, targets) in askers(port).await {
        let (packet, tx) = (packet.clone(), tx.clone());
        tasks.spawn(async move {
            // Wi-Fi may drop a broadcast, so ask more than once.
            let mut again = tokio::time::interval(Duration::from_millis(400));
            let mut buf = [0u8; 512];
            loop {
                tokio::select! {
                    _ = again.tick() => for t in &targets {
                        let _ = socket.send_to(&packet, t).await;
                    },
                    got = socket.recv_from(&mut buf) => match got {
                        Ok((n, SocketAddr::V4(from))) => {
                            if let Some((port, peer)) = parse_reply(&buf[..n], &nonce) {
                                if is_local(*from.ip())
                                    && tx.send((peer, *from.ip(), port)).await.is_err()
                                {
                                    return;
                                }
                            }
                        }
                        // See `Responder::run`.
                        _ => tokio::time::sleep(Duration::from_millis(50)).await,
                    },
                }
            }
        });
    }
    drop(tx);
    let mut found: BTreeMap<PeerId, (Ipv4Addr, u16)> = BTreeMap::new();
    let mut until = end;
    while let Ok(Some((peer, ip, port))) = timeout_at(until, rx.recv()).await {
        if found.is_empty() {
            until = end.min(Instant::now() + MORE_WAIT);
        }
        // A node on this computer also answers through the network; its
        // loopback address keeps working when the Wi-Fi changes.
        let at = found.entry(peer).or_insert((ip, port));
        if ip.is_loopback() {
            *at = (ip, port);
        }
    }
    found
        .into_iter()
        .map(|(peer, (ip, port))| {
            Multiaddr::from(ip)
                .with(Protocol::Udp(port))
                .with(Protocol::QuicV1)
                .with(Protocol::P2p(peer))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        let peer = PeerId::random();
        let nonce = [7; NONCE_LEN];
        let q = query(&nonce);
        assert_eq!(parse_query(&q), Some(&nonce[..]));
        assert_eq!(parse_query(&q[..QUERY_LEN - 1]), None);
        let r = reply(&nonce, 4100, &peer);
        assert!(r.len() <= QUERY_LEN, "an answer is never longer");
        assert_eq!(parse_reply(&r, &nonce), Some((4100, peer)));
        assert_eq!(parse_reply(&r, &[8; NONCE_LEN]), None, "another query");
        assert_eq!(parse_reply(&r[..r.len() - 1], &nonce), None);
        assert_eq!(parse_reply(&reply(&nonce, 0, &peer), &nonce), None);
        assert_eq!(parse_query(&r), None);
    }

    #[tokio::test]
    async fn finds_a_node_once() {
        let responder = Responder::bind(0).await.unwrap();
        let port = responder.socket.local_addr().unwrap().port();
        let peer = PeerId::random();
        let task = tokio::spawn(responder.run(4100, peer));
        let found = find(port, FIND_WAIT).await;
        assert_eq!(
            found,
            vec![format!("/ip4/127.0.0.1/udp/4100/quic-v1/p2p/{peer}")
                .parse()
                .unwrap()]
        );
        task.abort();
        let _ = task.await;
        assert!(find(port, Duration::from_millis(300)).await.is_empty());
    }
}
