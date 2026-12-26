//! A running mailbox node.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt;
use libp2p::multiaddr::Protocol;
use libp2p::request_response::{self, Message};
use libp2p::swarm::SwarmEvent;
use libp2p::{identify, identity, Multiaddr, PeerId};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::mailbox::{system_clock, Clock, Limits, Mailbox};
use crate::net::{self, BehaviourEvent, Role};
use crate::store::StoreError;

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
        }
    }
}

/// A node running in the background on the current Tokio runtime.
pub struct Node {
    peer_id: PeerId,
    addresses: Vec<Multiaddr>,
    mailbox: Arc<Mailbox>,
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
        tracing::info!(%peer_id, ?addresses, "mailbox node listening");

        let (stop, mut stopped) = oneshot::channel();
        let mb = mailbox.clone();
        let sweep_every = cfg.sweep_every;
        let task = tokio::spawn(async move {
            let mut sweep = tokio::time::interval(sweep_every);
            loop {
                tokio::select! {
                    _ = &mut stopped => break,
                    _ = sweep.tick() => match mb.sweep() {
                        Ok(0) => {}
                        Ok(n) => tracing::info!(packets = n, "expired packets deleted"),
                        Err(e) => tracing::error!(%e, "sweep failed"),
                    },
                    ev = swarm.select_next_some() => match ev {
                        SwarmEvent::Behaviour(BehaviourEvent::Mailbox(
                            request_response::Event::Message {
                                peer,
                                message: Message::Request { request, channel, .. },
                                ..
                            },
                        )) => {
                            let kind = request.name();
                            let response = mb.handle(request);
                            // Names and sizes only: no contents, accounts or packet ids.
                            tracing::debug!(%peer, request = kind, result = %response.summary(), "request handled");
                            let _ = swarm.behaviour_mut().mailbox.send_response(channel, response);
                        }
                        SwarmEvent::Behaviour(BehaviourEvent::Identify(
                            identify::Event::Received { peer_id, info, .. },
                        )) => net::learn(&mut swarm, peer_id, &info),
                        SwarmEvent::ConnectionEstablished { peer_id, .. } => {
                            tracing::debug!(%peer_id, "connected");
                        }
                        SwarmEvent::ConnectionClosed { peer_id, .. } => {
                            tracing::debug!(%peer_id, "disconnected");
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
