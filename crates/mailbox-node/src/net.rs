//! The libp2p stack shared by nodes and clients.
//!
//! Transport: QUIC v1 (`libp2p-quic`), TLS 1.3 by rustls with the aws-lc-rs provider,
//! which offers the hybrid post-quantum key exchange X25519MLKEM768 first. Peer
//! identities are libp2p Ed25519 keys (spec/05 §6 explains why that is acceptable).

use std::collections::HashSet;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll};
use std::time::Duration;

use libp2p::allow_block_list::{self, BlockedPeers};
use libp2p::connection_limits::{self, ConnectionLimits};
use libp2p::core::transport::{
    DialOpts as TransportDialOpts, ListenerId, OptionalTransport, TransportError, TransportEvent,
};
use libp2p::multiaddr::Protocol;
use libp2p::request_response::{self, ProtocolSupport};
use libp2p::swarm::dial_opts::DialOpts;
use libp2p::swarm::NetworkBehaviour;
use libp2p::{
    identify, identity, kad, ping, quic, Multiaddr, PeerId, StreamProtocol, Swarm, Transport,
};

use crate::outside::{self, OutsideTransport};
use crate::protocol::{Codec, PROTOCOL};

/// Kademlia protocol id of the Kemloop network (keeps it apart from other DHTs).
pub const KAD_PROTOCOL: StreamProtocol = StreamProtocol::new("/kemloop/kad/1");
/// Identify protocol version string.
pub const IDENTIFY_VERSION: &str = "/kemloop/id/1";

/// Whether this peer serves the mailbox protocol or only uses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Node { max_connections: u32 },
    Client,
}

#[derive(NetworkBehaviour)]
pub(crate) struct Behaviour {
    pub kad: kad::Behaviour<kad::store::MemoryStore>,
    pub mailbox: request_response::Behaviour<Codec>,
    pub identify: identify::Behaviour,
    pub ping: ping::Behaviour,
    /// Peers not to dial for a while.
    pub resting: allow_block_list::Behaviour<BlockedPeers>,
    pub limits: connection_limits::Behaviour,
}

/// The IP addresses that this device may connect to directly: those it was given
/// or found on its own network. Peers of the open network announce addresses
/// too, and connecting to one would show this device's IP address to whoever
/// is there; those peers are only reached through a bridge.
#[derive(Clone, Default)]
pub(crate) struct Direct(Arc<Mutex<HashSet<Multiaddr>>>);

impl Direct {
    fn bare(addr: &Multiaddr) -> Multiaddr {
        split_peer(addr).map_or_else(|| addr.clone(), |(_, a)| a)
    }

    fn allow(&self, addr: &Multiaddr) {
        let mut set = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        set.insert(Self::bare(addr));
    }

    fn allows(&self, addr: &Multiaddr) -> bool {
        let set = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        set.contains(&Self::bare(addr))
    }
}

/// QUIC that dials only the addresses in `only`, if given.
struct Near<T> {
    inner: T,
    only: Option<Direct>,
}

impl<T: Transport + Unpin> Transport for Near<T> {
    type Output = T::Output;
    type Error = T::Error;
    type ListenerUpgrade = T::ListenerUpgrade;
    type Dial = T::Dial;

    fn listen_on(
        &mut self,
        id: ListenerId,
        addr: Multiaddr,
    ) -> Result<(), TransportError<Self::Error>> {
        self.inner.listen_on(id, addr)
    }

    fn remove_listener(&mut self, id: ListenerId) -> bool {
        self.inner.remove_listener(id)
    }

    fn dial(
        &mut self,
        addr: Multiaddr,
        opts: TransportDialOpts,
    ) -> Result<Self::Dial, TransportError<Self::Error>> {
        if self.only.as_ref().is_some_and(|only| !only.allows(&addr)) {
            return Err(TransportError::MultiaddrNotSupported(addr));
        }
        self.inner.dial(addr, opts)
    }

    fn poll(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<TransportEvent<Self::ListenerUpgrade, Self::Error>> {
        Pin::new(&mut self.inner).poll(cx)
    }
}

/// Builds the swarm. With `outside`, it also reaches nodes beyond the local network,
/// connects directly only to the addresses in `direct`, and tells other peers no
/// IP address of this device.
pub(crate) fn build_swarm(
    keypair: identity::Keypair,
    role: Role,
    outside: Option<iroh::Endpoint>,
    direct: &Direct,
) -> Swarm<Behaviour> {
    let only = outside.is_some().then(|| direct.clone());
    let is_outside = outside.is_some();
    let outside = match outside {
        Some(e) => OptionalTransport::some(OutsideTransport::new(e, keypair.public().to_peer_id())),
        None => OptionalTransport::none(),
    };
    libp2p::SwarmBuilder::with_existing_identity(keypair)
        .with_tokio()
        .with_other_transport(|key| {
            let mut c = quic::Config::new(key);
            c.handshake_timeout = Duration::from_secs(3);
            let inner = quic::tokio::Transport::new(c);
            Near { inner, only }
        })
        .expect("the transport is already built")
        .with_other_transport(|_| outside)
        .expect("the transport is already built")
        .with_behaviour(|key| {
            let id = key.public().to_peer_id();
            let mut kad_config = kad::Config::new(KAD_PROTOCOL);
            kad_config.set_query_timeout(Duration::from_secs(10));
            let mut kad =
                kad::Behaviour::with_config(id, kad::store::MemoryStore::new(id), kad_config);
            kad.set_mode(Some(match role {
                Role::Node { .. } => kad::Mode::Server,
                Role::Client => kad::Mode::Client,
            }));
            let support = match role {
                Role::Node { .. } => ProtocolSupport::Full,
                Role::Client => ProtocolSupport::Outbound,
            };
            let limits = match role {
                Role::Node { max_connections } => ConnectionLimits::default()
                    .with_max_established_incoming(Some(max_connections))
                    .with_max_pending_incoming(Some(max_connections))
                    .with_max_established_per_peer(Some(8)),
                Role::Client => ConnectionLimits::default(),
            };
            Behaviour {
                kad,
                mailbox: request_response::Behaviour::with_codec(
                    Codec,
                    [(PROTOCOL, support)],
                    request_response::Config::default()
                        .with_request_timeout(Duration::from_secs(30)),
                ),
                identify: identify::Behaviour::new(
                    identify::Config::new(IDENTIFY_VERSION.into(), key.public())
                        .with_hide_listen_addrs(is_outside),
                ),
                ping: ping::Behaviour::default(),
                resting: Default::default(),
                limits: connection_limits::Behaviour::new(limits),
            }
        })
        .expect("behaviour construction is infallible")
        .with_swarm_config(|c| c.with_idle_connection_timeout(Duration::from_secs(120)))
        .build()
}

/// Splits `/…/p2p/<peer id>` into the peer id and the address without it.
pub fn split_peer(addr: &Multiaddr) -> Option<(PeerId, Multiaddr)> {
    let mut a = addr.clone();
    match a.pop() {
        Some(Protocol::P2p(peer)) => Some((peer, a)),
        _ => None,
    }
}

/// Whether an address is on this computer (`/ip4/127.0.0.1/…`).
pub(crate) fn is_loopback(addr: &Multiaddr) -> bool {
    match addr.iter().next() {
        Some(Protocol::Ip4(ip)) => ip.is_loopback(),
        Some(Protocol::Ip6(ip)) => ip.is_loopback(),
        _ => false,
    }
}

/// Whether a peer announces an address outside the local network.
pub(crate) fn is_outside(peer: PeerId, info: &identify::Info) -> bool {
    info.listen_addrs
        .iter()
        .any(|a| outside::peer_of(a) == Some(peer))
}

/// Whether a peer announces, through identify, that it is a node.
pub(crate) fn is_node(info: &identify::Info) -> bool {
    info.protocols.contains(&KAD_PROTOCOL)
}

/// Adds the addresses a peer announces through identify to Kademlia, if it is a node.
/// A node that listens on every interface also announces its loopback address, which
/// is only of use when the peer is on this computer (`same_computer`).
pub(crate) fn learn(
    swarm: &mut Swarm<Behaviour>,
    peer: PeerId,
    info: &identify::Info,
    same_computer: bool,
) {
    if is_node(info) {
        for a in &info.listen_addrs {
            if is_loopback(a) && !same_computer {
                continue;
            }
            swarm.behaviour_mut().kad.add_address(&peer, a.clone());
        }
    }
}

/// Adds bootstrap addresses (which must end in `/p2p/<peer id>`) and dials them.
/// All the addresses of a peer are one attempt, which fails only when none of
/// them answers: a node of this Wi-Fi can also have an address outside it, and
/// one failing says nothing about the other.
/// Never pass here an IP address that another peer told ([`Direct`]).
pub(crate) fn bootstrap(
    swarm: &mut Swarm<Behaviour>,
    direct: &Direct,
    addrs: &[Multiaddr],
) -> usize {
    let mut peers: Vec<(PeerId, Vec<Multiaddr>)> = Vec::new();
    for addr in addrs {
        let Some((peer, _)) = split_peer(addr) else {
            tracing::warn!(%addr, "bootstrap address without /p2p/<peer id>, ignored");
            continue;
        };
        if outside::peer_of(addr).is_none() {
            direct.allow(addr);
        }
        swarm.behaviour_mut().kad.add_address(&peer, addr.clone());
        match peers.iter_mut().find(|(p, _)| *p == peer) {
            Some((_, list)) => list.push(addr.clone()),
            None => peers.push((peer, vec![addr.clone()])),
        }
    }
    let mut n = 0;
    for (peer, list) in peers {
        if swarm
            .dial(DialOpts::peer_id(peer).addresses(list).build())
            .is_ok()
        {
            n += 1;
        }
    }
    if n > 0 {
        let _ = swarm.behaviour_mut().kad.bootstrap();
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A peer of the network cannot make this device show its IP address by
    /// telling an address of its own.
    #[tokio::test]
    async fn dials_only_addresses_it_was_given() {
        let key = identity::Keypair::generate_ed25519();
        let peer = PeerId::random();
        let given: Multiaddr = "/ip4/192.168.1.2/udp/4100/quic-v1".parse().unwrap();
        let told: Multiaddr = "/ip4/203.0.113.7/udp/4100/quic-v1".parse().unwrap();
        let direct = Direct::default();
        direct.allow(&given.clone().with(Protocol::P2p(peer)));
        let mut near = Near {
            inner: quic::tokio::Transport::new(quic::Config::new(&key)),
            only: Some(direct),
        };
        let opts = TransportDialOpts {
            role: libp2p::core::Endpoint::Dialer,
            port_use: libp2p::core::transport::PortUse::New,
        };
        assert!(near.dial(given, opts).is_ok());
        assert!(matches!(
            near.dial(told.clone(), opts),
            Err(TransportError::MultiaddrNotSupported(_))
        ));
        near.only = None;
        assert!(near.dial(told, opts).is_ok());
    }
}
