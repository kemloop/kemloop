//! The libp2p stack shared by nodes and clients.
//!
//! Transport: QUIC v1 (`libp2p-quic`), TLS 1.3 by rustls with the aws-lc-rs provider,
//! which offers the hybrid post-quantum key exchange X25519MLKEM768 first. Peer
//! identities are libp2p Ed25519 keys (spec/05 §6 explains why that is acceptable).

use std::time::Duration;

use libp2p::allow_block_list::{self, BlockedPeers};
use libp2p::core::transport::OptionalTransport;
use libp2p::multiaddr::Protocol;
use libp2p::request_response::{self, ProtocolSupport};
use libp2p::swarm::dial_opts::DialOpts;
use libp2p::swarm::NetworkBehaviour;
use libp2p::{identify, identity, kad, ping, Multiaddr, PeerId, StreamProtocol, Swarm};

use crate::outside::{self, OutsideTransport};
use crate::protocol::{Codec, PROTOCOL};

/// Kademlia protocol id of the Kemloop network (keeps it apart from other DHTs).
pub const KAD_PROTOCOL: StreamProtocol = StreamProtocol::new("/kemloop/kad/1");
/// Identify protocol version string.
pub const IDENTIFY_VERSION: &str = "/kemloop/id/1";

/// Whether this peer serves the mailbox protocol or only uses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Node,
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
}

/// Builds the swarm. With `outside`, it also reaches nodes beyond the local network.
pub(crate) fn build_swarm(
    keypair: identity::Keypair,
    role: Role,
    outside: Option<iroh::Endpoint>,
) -> Swarm<Behaviour> {
    let outside = match outside {
        Some(e) => OptionalTransport::some(OutsideTransport::new(e, keypair.public().to_peer_id())),
        None => OptionalTransport::none(),
    };
    libp2p::SwarmBuilder::with_existing_identity(keypair)
        .with_tokio()
        .with_quic_config(|mut c| {
            c.handshake_timeout = Duration::from_secs(3);
            c
        })
        .with_other_transport(|_| outside)
        .expect("the transport is already built")
        .with_behaviour(|key| {
            let id = key.public().to_peer_id();
            let mut kad_config = kad::Config::new(KAD_PROTOCOL);
            kad_config.set_query_timeout(Duration::from_secs(10));
            let mut kad =
                kad::Behaviour::with_config(id, kad::store::MemoryStore::new(id), kad_config);
            kad.set_mode(Some(match role {
                Role::Node => kad::Mode::Server,
                Role::Client => kad::Mode::Client,
            }));
            let support = match role {
                Role::Node => ProtocolSupport::Full,
                Role::Client => ProtocolSupport::Outbound,
            };
            Behaviour {
                kad,
                mailbox: request_response::Behaviour::with_codec(
                    Codec,
                    [(PROTOCOL, support)],
                    request_response::Config::default()
                        .with_request_timeout(Duration::from_secs(30)),
                ),
                identify: identify::Behaviour::new(identify::Config::new(
                    IDENTIFY_VERSION.into(),
                    key.public(),
                )),
                ping: ping::Behaviour::default(),
                resting: Default::default(),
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
pub(crate) fn bootstrap(swarm: &mut Swarm<Behaviour>, addrs: &[Multiaddr]) -> usize {
    let mut peers: Vec<(PeerId, Vec<Multiaddr>)> = Vec::new();
    for addr in addrs {
        let Some((peer, _)) = split_peer(addr) else {
            tracing::warn!(%addr, "bootstrap address without /p2p/<peer id>, ignored");
            continue;
        };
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
