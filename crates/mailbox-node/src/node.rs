//! A running mailbox node.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures::StreamExt;
use libp2p::multiaddr::Protocol;
use libp2p::request_response::{self, Message};
use libp2p::swarm::SwarmEvent;
use libp2p::{identify, identity, Multiaddr, PeerId};
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

use crate::lan;
use crate::mailbox::{system_clock, Clock, Limits, Mailbox};
use crate::net::{self, BehaviourEvent, Role};
use crate::protocol::{ErrorCode, Request, Response};
use crate::store::StoreError;

/// How often a node looks for other nodes on its local network.
const LAN_EVERY: Duration = Duration::from_secs(30);

/// Node errors.
#[derive(Debug, thiserror::Error)]
pub enum NodeError {
    /// Opening the store failed.
    #[error(transparent)]
    Store(#[from] StoreError),
    /// A listen address could not be used.
    #[error("cannot listen on {0}: {1}")]
    Listen(Multiaddr, String),
}

/// How to run a node.
pub struct NodeConfig {
    /// Directory for the database (`mailbox.redb`).
    pub data_dir: PathBuf,
    /// Addresses to listen on, e.g. `/ip4/0.0.0.0/udp/4100/quic-v1`.
    pub listen: Vec<Multiaddr>,
    /// Other nodes, as `/…/p2p/<peer id>`.
    pub bootstrap: Vec<Multiaddr>,
    /// The node's libp2p key.
    pub keypair: identity::Keypair,
    /// Node limits.
    pub limits: Limits,
    /// Time source.
    pub clock: Clock,
    /// How often expired packets are swept.
    pub sweep_every: Duration,
    /// UDP port on which to answer devices of the local network that look for a
    /// node ([`lan::LAN_PORT`]), and to look for other nodes there. `None` to do neither.
    pub lan: Option<u16>,
    /// Called with what happens in the node, from its own task: it must be quick.
    pub events: Option<EventSink>,
}

impl NodeConfig {
    /// A configuration with a fresh key, the system clock and default limits.
    pub fn new(data_dir: PathBuf, listen: Vec<Multiaddr>, bootstrap: Vec<Multiaddr>) -> Self {
        Self {
            data_dir,
            listen,
            bootstrap,
            keypair: identity::Keypair::generate_ed25519(),
            limits: Limits::default(),
            clock: system_clock(),
            sweep_every: Duration::from_secs(60),
            lan: None,
            events: None,
        }
    }
}

/// Reads the node's libp2p key from `<dir>/node.key`, or creates it.
pub fn load_or_create_key(dir: &Path) -> std::io::Result<identity::Keypair> {
    let path = dir.join("node.key");
    match std::fs::read(&path) {
        Ok(bytes) => {
            return identity::Keypair::from_protobuf_encoding(&bytes)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let key = identity::Keypair::generate_ed25519();
    let bytes = key
        .to_protobuf_encoding()
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    std::fs::create_dir_all(dir)?;
    std::fs::write(&path, bytes)?;
    Ok(key)
}

/// Something that happened in a node, for an activity log. It names no accounts,
/// packets or contents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeEvent {
    /// A device of another computer or phone connected.
    DeviceConnected,
    /// It left.
    DeviceLeft,
    /// Another node connected.
    NodeConnected,
    /// It left.
    NodeLeft,
    /// A packet arrived complete and its recipient was notified.
    PacketStored,
    /// The recipient collected a packet.
    PacketDelivered,
    /// This many packets expired without being collected.
    PacketsExpired(u64),
    /// A request was refused because it was wrong or the node could not serve it.
    /// Asking for something the node does not hold is normal and not reported.
    Refused {
        /// The request's name.
        request: &'static str,
        /// Why.
        reason: String,
    },
}

/// Receives the events of a node ([`NodeConfig::events`]).
pub type EventSink = Arc<dyn Fn(NodeEvent) + Send + Sync>;

/// What a node is doing, in numbers: no accounts, packet ids or contents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Activity {
    /// Devices of other computers and phones connected now.
    pub devices: usize,
    /// Other nodes connected now.
    pub nodes: usize,
    /// Packets collected by their recipients since the node started.
    pub delivered: u64,
}

/// A connected peer.
#[derive(Clone, Copy, Default)]
struct Seen {
    /// It connects from this same computer.
    same_computer: bool,
    is_node: bool,
    /// Its arrival was reported, so its leaving will be.
    reported: bool,
}

#[derive(Default)]
struct Live {
    peers: HashMap<PeerId, Seen>,
    delivered: u64,
}

/// A node running in the background on the current Tokio runtime.
pub struct Node {
    peer_id: PeerId,
    addresses: Vec<Multiaddr>,
    mailbox: Arc<Mailbox>,
    live: Arc<Mutex<Live>>,
    discoverable: bool,
    stop: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<()>>,
}

impl Node {
    /// Opens the store, starts listening and joins the network.
    pub async fn start(cfg: NodeConfig) -> Result<Self, NodeError> {
        std::fs::create_dir_all(&cfg.data_dir).map_err(|e| StoreError::from(redb::Error::Io(e)))?;
        let mailbox = Arc::new(Mailbox::open(
            &cfg.data_dir.join("mailbox.redb"),
            cfg.limits,
            cfg.clock,
        )?);
        let peer_id = cfg.keypair.public().to_peer_id();
        let mut swarm = net::build_swarm(cfg.keypair, Role::Node);
        for a in &cfg.listen {
            swarm
                .listen_on(a.clone())
                .map_err(|e| NodeError::Listen(a.clone(), e.to_string()))?;
        }
        // Wait until every listener reports its address.
        let mut addresses = Vec::new();
        while addresses.len() < cfg.listen.len() {
            if let SwarmEvent::NewListenAddr { address, .. } = swarm.select_next_some().await {
                addresses.push(address.with(Protocol::P2p(peer_id)));
            }
        }
        net::bootstrap(&mut swarm, &cfg.bootstrap);

        let port = addresses.iter().find_map(|a| {
            a.iter().find_map(|p| match p {
                Protocol::Udp(p) => Some(p),
                _ => None,
            })
        });
        let (found_tx, mut found) = mpsc::channel::<Vec<Multiaddr>>(1);
        // Ends with the node: dropping the set stops its tasks.
        let mut lan_tasks = tokio::task::JoinSet::new();
        let mut discoverable = false;
        if let (Some(lan_port), Some(port)) = (cfg.lan, port) {
            match lan::Responder::bind(lan_port).await {
                Ok(r) => {
                    discoverable = true;
                    lan_tasks.spawn(r.run(port, peer_id));
                }
                // Another node on this computer answers there.
                Err(e) => tracing::warn!(%e, lan_port, "devices will not find this node"),
            }
            lan_tasks.spawn(async move {
                loop {
                    let nodes = lan::find(lan_port, lan::FIND_WAIT).await;
                    if found_tx.send(nodes).await.is_err() {
                        break;
                    }
                    tokio::time::sleep(LAN_EVERY).await;
                }
            });
        }
        tracing::info!(%peer_id, ?addresses, "mailbox node listening");

        let (stop, mut stopped) = oneshot::channel();
        let mb = mailbox.clone();
        let live = Arc::new(Mutex::new(Live::default()));
        let seen = live.clone();
        let sweep_every = cfg.sweep_every;
        let events = cfg.events;
        let task = tokio::spawn(async move {
            let _lan_tasks = lan_tasks;
            let live = || seen.lock().unwrap_or_else(PoisonError::into_inner);
            let report = |e: NodeEvent| {
                if let Some(f) = &events {
                    f(e);
                }
            };
            let mut sweep = tokio::time::interval(sweep_every);
            loop {
                tokio::select! {
                    _ = &mut stopped => break,
                    _ = sweep.tick() => match mb.sweep() {
                        Ok(0) => {}
                        Ok(n) => {
                            tracing::info!(packets = n, "expired packets deleted");
                            report(NodeEvent::PacketsExpired(n));
                        }
                        Err(e) => tracing::error!(%e, "sweep failed"),
                    },
                    Some(nodes) = found.recv() => {
                        let new: Vec<Multiaddr> = nodes
                            .into_iter()
                            .filter(|a| net::split_peer(a).is_some_and(|(p, _)| {
                                p != peer_id && !swarm.is_connected(&p)
                            }))
                            .collect();
                        net::bootstrap(&mut swarm, &new);
                    }
                    ev = swarm.select_next_some() => match ev {
                        SwarmEvent::Behaviour(BehaviourEvent::Mailbox(
                            request_response::Event::Message {
                                peer,
                                message: Message::Request { request, channel, .. },
                                ..
                            },
                        )) => {
                            let kind = request.name();
                            let done = match request {
                                Request::Collected { .. } => Some(NodeEvent::PacketDelivered),
                                Request::Notify { .. } => Some(NodeEvent::PacketStored),
                                _ => None,
                            };
                            let response = mb.handle(request);
                            match (&response, done) {
                                (Response::Ok, Some(done)) => {
                                    if done == NodeEvent::PacketDelivered {
                                        live().delivered += 1;
                                    }
                                    report(done);
                                }
                                (Response::Error { code, message }, _)
                                    if !matches!(code, ErrorCode::NotFound | ErrorCode::Gone) =>
                                {
                                    report(NodeEvent::Refused {
                                        request: kind,
                                        reason: message.clone(),
                                    });
                                }
                                _ => {}
                            }
                            // Names and sizes only: no contents, accounts or packet ids.
                            tracing::debug!(%peer, request = kind, result = %response.summary(), "request handled");
                            let _ = swarm.behaviour_mut().mailbox.send_response(channel, response);
                        }
                        SwarmEvent::Behaviour(BehaviourEvent::Identify(
                            identify::Event::Received { peer_id, info, .. },
                        )) => {
                            let (seen, new) = {
                                let mut live = live();
                                let seen = live.peers.entry(peer_id).or_default();
                                seen.is_node = net::is_node(&info);
                                let new = !seen.reported && (seen.is_node || !seen.same_computer);
                                seen.reported |= new;
                                (*seen, new)
                            };
                            if new {
                                report(if seen.is_node {
                                    NodeEvent::NodeConnected
                                } else {
                                    NodeEvent::DeviceConnected
                                });
                            }
                            net::learn(&mut swarm, peer_id, &info, seen.same_computer);
                        }
                        SwarmEvent::ConnectionEstablished { peer_id, endpoint, .. } => {
                            tracing::debug!(%peer_id, "connected");
                            live().peers.entry(peer_id).or_default().same_computer =
                                net::is_loopback(endpoint.get_remote_address());
                        }
                        SwarmEvent::ConnectionClosed { peer_id, num_established: 0, .. } => {
                            tracing::debug!(%peer_id, "disconnected");
                            let gone = live().peers.remove(&peer_id);
                            if let Some(seen) = gone.filter(|s| s.reported) {
                                report(if seen.is_node {
                                    NodeEvent::NodeLeft
                                } else {
                                    NodeEvent::DeviceLeft
                                });
                            }
                        }
                        _ => {}
                    },
                }
            }
        });
        Ok(Self {
            peer_id,
            addresses,
            mailbox,
            live,
            discoverable,
            stop: Some(stop),
            task: Some(task),
        })
    }

    /// The node's libp2p peer id.
    pub fn peer_id(&self) -> PeerId {
        self.peer_id
    }

    /// Listen addresses, ending in `/p2p/<peer id>`, for others to bootstrap from.
    pub fn addresses(&self) -> &[Multiaddr] {
        &self.addresses
    }

    /// The node's mailbox (for metrics and tests).
    pub fn mailbox(&self) -> &Arc<Mailbox> {
        &self.mailbox
    }

    /// Whether devices on the local network can find this node ([`NodeConfig::lan`]).
    pub fn discoverable(&self) -> bool {
        self.discoverable
    }

    /// What the node is doing now.
    pub fn activity(&self) -> Activity {
        let live = self.live.lock().unwrap_or_else(PoisonError::into_inner);
        let nodes = live.peers.values().filter(|p| p.is_node).count();
        let devices = live
            .peers
            .values()
            .filter(|p| !p.is_node && !p.same_computer)
            .count();
        Activity {
            devices,
            nodes,
            delivered: live.delivered,
        }
    }

    /// Stops the node and closes its connections. Stored data stays on disk.
    pub async fn stop(mut self) {
        if let Some(s) = self.stop.take() {
            let _ = s.send(());
        }
        if let Some(t) = self.task.take() {
            let _ = t.await;
        }
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        if let Some(s) = self.stop.take() {
            let _ = s.send(());
        }
    }
}
