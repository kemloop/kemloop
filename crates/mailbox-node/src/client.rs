//! The client side of the mailbox protocol: how a sender places fragments and how a
//! recipient fetches them and confirms collection (`spec/05-mailbox-protocol.md` §2).

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures::StreamExt;
use libp2p::kad::{self, QueryId, QueryResult};
use libp2p::request_response::{self, Message, OutboundRequestId};
use libp2p::swarm::{DialError, SwarmEvent};
use libp2p::{identify, identity, Multiaddr, PeerId};
use packet::sealed::{InboxKind, SealedQuery, MAX_QUERY_INBOXES};
use packet::{
    device_authorized, reassemble, AnyReceipt, Attestation, Challenge, Claim, Digest32, Fragment,
    FragmentParams, InboxEntry, InboxQuery, PacketInfo, PacketReceipt, PrekeyKind, RetentionProof,
    SealedNotice, SignedPrekey, SignedReceipt,
};
use pq_crypto::{Address, DeviceCertificate, IdentityKey, VerifyingKey};
use sha3::{Digest, Sha3_256};
use tokio::sync::{mpsc, oneshot};
use tokio::time::Instant;

use crate::entry::Entries;
use crate::mailbox::system_clock;
use crate::net::{self, BehaviourEvent, Role};
use crate::outside::{self, Bridges};
use crate::protocol::{ErrorCode, Request, Response};

/// Client errors.
#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    /// No mailbox node is known.
    #[error("no mailbox nodes reachable")]
    NoNodes,
    /// A fragment could not be placed on any node.
    #[error("fragment {0} could not be stored: {1}")]
    Placement(u16, String),
    /// Fewer than k fragments could be fetched.
    #[error("only {got} of the {need} fragments needed could be fetched")]
    NotEnoughFragments {
        /// Fragments fetched.
        got: usize,
        /// Fragments needed (k).
        need: usize,
    },
    /// The rebuilt envelope did not match the receipt.
    #[error(transparent)]
    Packet(#[from] packet::Error),
    /// A request failed at the network level.
    #[error("request failed: {0}")]
    Network(String),
    /// The nodes that should keep a sealed packet are of a version that does not
    /// know them.
    #[error("the nodes do not know sealed packets")]
    EarlierNodes,
    /// The client task stopped.
    #[error("client stopped")]
    Stopped,
}

/// While no node has answered, how long to keep trying, and how often.
const FIRST_TRIES: Duration = Duration::from_secs(20);
const TRY_EVERY: Duration = Duration::from_secs(2);
/// How long a client leaves alone a node that did not answer. Home computers
/// come and go, and every lookup would wait again for those that are off.
const REST: Duration = Duration::from_secs(300);
/// After the first node answers, how long [`Client::connect`] waits for others.
const MORE_NODES: Duration = Duration::from_millis(2500);

/// How often it looks again for entries to the open network until a node answers.
const LOOK_EVERY: Duration = Duration::from_secs(4);

/// How long the nodes found for an account's directory are used again without a
/// new lookup, unless one of them fails: a chat asks for the same ones each time.
const DIRECTORY_FRESH: Duration = Duration::from_secs(60);

/// How long a node that does not know sealed packets is taken for one of an
/// earlier version: its computer may update it meanwhile.
const EARLIER_FOR: Duration = Duration::from_secs(600);

/// Pages read at most of the sealed inboxes of one node.
const MAX_PAGES: usize = 100;

/// How many points of the network [`Client::survey`] asks about.
const SURVEY_POINTS: usize = 4;

/// The key a fragment is placed near: `SHA3-256(packet_id ‖ index u16)` (spec/05 §2).
pub fn placement_key(packet_id: &Digest32, index: u16) -> Vec<u8> {
    let mut h = Sha3_256::new();
    h.update(packet_id);
    h.update(index.to_be_bytes());
    h.finalize().to_vec()
}

/// How many fragments of `len` bytes travel at the same time: all those of a
/// message, and one by one those of a large file, so that a slow connection does
/// not run out of time for each.
fn at_once(len: usize) -> usize {
    (256 * 1024 / len.max(1)).clamp(1, 16)
}

/// How many nodes keep an account's directory: its published keys and inbox (spec/05 §7).
pub const DIRECTORY_REPLICAS: usize = 3;

/// The key an account's directory is placed near: `SHA3-256("kemloop/directory/v1" ‖ address)`.
pub fn directory_key(account: &Address) -> Vec<u8> {
    let mut h = Sha3_256::new();
    h.update(b"kemloop/directory/v1");
    h.update(account.as_bytes());
    h.finalize().to_vec()
}

/// A key taken for one device of an account, checked to speak for that account.
#[derive(Clone, Debug)]
pub struct TakenKey {
    /// The device's certificate, `None` for the identity key.
    pub certificate: Option<DeviceCertificate>,
    /// The published key.
    pub key: SignedPrekey,
}

/// What an account's inbox holds after a position, merged from its directory nodes.
#[derive(Clone, Debug, Default)]
pub struct InboxPage {
    /// Entries, oldest first, each once.
    pub receipts: Vec<InboxEntry>,
    /// Some node has more entries after the last one.
    pub more: bool,
    /// For each node that answered: the keys it still holds for the asking device,
    /// per kind in [`PrekeyKind::ALL`] order.
    pub prekeys_left: Vec<(PeerId, Vec<u16>)>,
}

/// Erasure-code parameters for a network of `nodes` mailbox nodes (spec/05 §2).
///
/// With 16 or more nodes: the default `k = 10, n = 16`, one fragment per node, so any
/// 6 nodes may fail. With fewer, each node holds `m = ceil(16 / nodes)` fragments,
/// `n = m × nodes`, and the code tolerates `f = max(1, (nodes − 1) / 2)` failed nodes:
/// `k = n − m × f`. With one node there is no redundancy across nodes.
pub fn params_for(nodes: usize) -> FragmentParams {
    if nodes <= 1 || nodes >= 16 {
        return FragmentParams::default();
    }
    let m = 16usize.div_ceil(nodes);
    let f = ((nodes - 1) / 2).max(1);
    let n = m * nodes;
    FragmentParams {
        k: (n - m * f) as u8,
        n: n as u8,
    }
}

/// A node of the network, as [`Client::survey`] sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeenNode {
    /// Its peer id.
    pub peer: PeerId,
    /// This client is connected to it now.
    pub connected: bool,
}

/// Where the fragments of a packet were stored.
#[derive(Clone, Debug, Default)]
pub struct Placement {
    /// `(fragment index, node)` pairs.
    pub holders: Vec<(u16, PeerId)>,
}

impl Placement {
    /// The distinct nodes holding at least one fragment.
    pub fn nodes(&self) -> BTreeSet<PeerId> {
        self.holders.iter().map(|(_, p)| *p).collect()
    }
}

enum Cmd {
    Closest(Vec<u8>, oneshot::Sender<Vec<PeerId>>),
    Request(PeerId, Request, oneshot::Sender<Result<Response, String>>),
    Peers(oneshot::Sender<Vec<PeerId>>),
    Outside(oneshot::Sender<Vec<PeerId>>),
    Connected(oneshot::Sender<Vec<PeerId>>),
}

/// The nodes near some directory keys and inboxes, and when they were looked up.
type Directories = HashMap<Vec<u8>, (Instant, Vec<PeerId>)>;

/// A connection to the mailbox network. Cheap to clone.
#[derive(Clone)]
pub struct Client {
    peer_id: PeerId,
    cmd: mpsc::Sender<Cmd>,
    /// The directory nodes looked up lately ([`DIRECTORY_FRESH`]).
    directories: Arc<Mutex<Directories>>,
    /// Nodes that refused something sealed as not valid, and when.
    earlier: Arc<Mutex<HashMap<PeerId, Instant>>>,
}

impl Client {
    /// Joins the network through `bootstrap` nodes (`/…/p2p/<peer id>`), with a fresh key.
    pub async fn connect(bootstrap: &[Multiaddr]) -> Result<Self, ClientError> {
        Self::connect_with(identity::Keypair::generate_ed25519(), bootstrap, None).await
    }

    /// Like [`Client::connect`], also reaching nodes outside the local network
    /// through `bridges`; their addresses are [`outside::address`]. If the
    /// bridges name an open network, `bootstrap` may be empty: the client finds
    /// its nodes by itself ([`crate::entry`]).
    pub async fn connect_outside(
        bootstrap: &[Multiaddr],
        bridges: &Bridges,
    ) -> Result<Self, ClientError> {
        let key = identity::Keypair::generate_ed25519();
        Self::connect_with(key, bootstrap, Some(bridges)).await
    }

    /// Like [`Client::connect`], with a given libp2p key and, if any, the bridges
    /// of [`Client::connect_outside`].
    pub async fn connect_with(
        keypair: identity::Keypair,
        bootstrap: &[Multiaddr],
        bridges: Option<&Bridges>,
    ) -> Result<Self, ClientError> {
        let peer_id = keypair.public().to_peer_id();
        let endpoint = match bridges {
            Some(b) => Some(
                outside::bind(&keypair, b, false)
                    .await
                    .map_err(|e| ClientError::Network(e.to_string()))?,
            ),
            None => None,
        };
        let entries = match (&endpoint, bridges) {
            (Some(e), Some(b)) => Entries::new(e, b),
            _ => None,
        };
        let direct = net::Direct::default();
        let mut swarm = net::build_swarm(keypair, Role::Client, endpoint, &direct);
        if net::bootstrap(&mut swarm, &direct, bootstrap) == 0 && entries.is_none() {
            return Err(ClientError::NoNodes);
        }
        // Looks for entries to the open network while it already connects to the
        // nodes it knows. Without entries the receiver ends at once.
        let (entry_tx, mut entry_rx) = mpsc::channel::<Vec<Multiaddr>>(1);
        if let Some(entries) = entries {
            tokio::spawn(async move {
                let start = Instant::now();
                while start.elapsed() < FIRST_TRIES {
                    let nodes = entries.find(system_clock()()).await;
                    let nodes = nodes.into_iter().map(outside::address).collect();
                    if entry_tx.send(nodes).await.is_err() {
                        break;
                    }
                    tokio::time::sleep(LOOK_EVERY).await;
                }
            });
        }
        let first = bootstrap.to_vec();
        let (tx, mut rx) = mpsc::channel::<Cmd>(64);
        let (ready_tx, ready_rx) = oneshot::channel();
        tokio::spawn(async move {
            let mut ready = Some(ready_tx);
            let mut closest: HashMap<QueryId, (oneshot::Sender<Vec<PeerId>>, Vec<PeerId>)> =
                HashMap::new();
            let mut requests: HashMap<
                OutboundRequestId,
                oneshot::Sender<Result<Response, String>>,
            > = HashMap::new();
            let mut same_computer = HashSet::new();
            let mut connected: HashSet<PeerId> = HashSet::new();
            let mut resting: VecDeque<(Instant, PeerId)> = VecDeque::new();
            let mut wait: Option<Instant> = None;
            let mut entering = true;
            let start = Instant::now();
            let mut tried = start;
            let mut tick = tokio::time::interval(Duration::from_millis(500));
            loop {
                tokio::select! {
                    _ = tick.tick() => {
                        while resting.front().is_some_and(|(at, _)| at.elapsed() > REST) {
                            let Some((_, p)) = resting.pop_front() else { break };
                            swarm.behaviour_mut().resting.unblock_peer(p);
                        }
                        // A node that has just started takes a few seconds to
                        // tell the directory which bridge it uses.
                        if connected.is_empty() && start.elapsed() < FIRST_TRIES && tried.elapsed() > TRY_EVERY {
                            tried = Instant::now();
                            net::bootstrap(&mut swarm, &direct, &first);
                        }
                        if wait.is_some_and(|w| w.elapsed() > MORE_NODES) {
                            if let Some(r) = ready.take() {
                                let _ = r.send(());
                            }
                        }
                    }
                    // Once connected, the nodes themselves tell of the others.
                    Some(nodes) = entry_rx.recv(), if entering => {
                        entering = connected.is_empty();
                        let new: Vec<Multiaddr> = nodes
                            .into_iter()
                            .filter(|a| {
                                outside::peer_of(a).is_some_and(|p| !swarm.is_connected(&p))
                            })
                            .collect();
                        net::bootstrap(&mut swarm, &direct, &new);
                        if new.is_empty() && swarm.network_info().num_peers() == 0 {
                            // Nothing to wait for, unless a known node is slow.
                            wait.get_or_insert_with(Instant::now);
                        }
                    }
                    cmd = rx.recv() => match cmd {
                        None => break,
                        Some(Cmd::Closest(key, reply)) => {
                            let id = swarm.behaviour_mut().kad.get_closest_peers(key);
                            closest.insert(id, (reply, Vec::new()));
                        }
                        Some(Cmd::Request(peer, req, reply)) => {
                            let id = swarm.behaviour_mut().mailbox.send_request(&peer, req);
                            requests.insert(id, reply);
                        }
                        Some(Cmd::Peers(reply)) => {
                            let peers = swarm
                                .behaviour_mut()
                                .kad
                                .kbuckets()
                                .flat_map(|b| {
                                    b.iter().map(|e| *e.node.key.preimage()).collect::<Vec<_>>()
                                })
                                .collect();
                            let _ = reply.send(peers);
                        }
                        Some(Cmd::Connected(reply)) => {
                            let _ = reply.send(connected.iter().copied().collect());
                        }
                        Some(Cmd::Outside(reply)) => {
                            let mut peers = Vec::new();
                            for bucket in swarm.behaviour_mut().kad.kbuckets() {
                                for e in bucket.iter() {
                                    if e.node.value.iter().any(|a| outside::peer_of(a).is_some()) {
                                        peers.push(*e.node.key.preimage());
                                    }
                                }
                            }
                            let _ = reply.send(peers);
                        }
                    },
                    ev = swarm.select_next_some() => match ev {
                        SwarmEvent::Behaviour(BehaviourEvent::Kad(
                            kad::Event::OutboundQueryProgressed { id, result, step, .. },
                        )) => match result {
                            QueryResult::Bootstrap(_) => {
                                if step.last {
                                    if let Some(r) = ready.take() {
                                        let _ = r.send(());
                                    }
                                }
                            }
                            QueryResult::GetClosestPeers(res) => {
                                let infos = match res {
                                    Ok(ok) => ok.peers,
                                    Err(kad::GetClosestPeersError::Timeout { peers, .. }) => peers,
                                };
                                if let Some((_, acc)) = closest.get_mut(&id) {
                                    for p in infos {
                                        for a in p.addrs {
                                            swarm.behaviour_mut().kad.add_address(&p.peer_id, a);
                                        }
                                        acc.push(p.peer_id);
                                    }
                                }
                                if step.last {
                                    if let Some((reply, acc)) = closest.remove(&id) {
                                        let _ = reply.send(acc);
                                    }
                                }
                            }
                            _ => {}
                        },
                        SwarmEvent::Behaviour(BehaviourEvent::Mailbox(ev)) => match ev {
                            request_response::Event::Message {
                                message: Message::Response { request_id, response },
                                ..
                            } => {
                                if let Some(r) = requests.remove(&request_id) {
                                    let _ = r.send(Ok(response));
                                }
                            }
                            request_response::Event::OutboundFailure { request_id, error, .. } => {
                                if let Some(r) = requests.remove(&request_id) {
                                    let _ = r.send(Err(error.to_string()));
                                }
                            }
                            _ => {}
                        },
                        SwarmEvent::Behaviour(BehaviourEvent::Identify(
                            identify::Event::Received { peer_id, info, .. },
                        )) => {
                            if net::is_node(&info) {
                                connected.insert(peer_id);
                                wait.get_or_insert_with(Instant::now);
                            }
                            let same = same_computer.contains(&peer_id);
                            net::learn(&mut swarm, peer_id, &info, same);
                        }
                        SwarmEvent::ConnectionClosed { peer_id, num_established: 0, .. } => {
                            connected.remove(&peer_id);
                        }
                        SwarmEvent::OutgoingConnectionError {
                            peer_id: Some(p),
                            error: DialError::Transport(_),
                            ..
                        } if !connected.is_empty() && !swarm.is_connected(&p) => {
                            if swarm.behaviour_mut().resting.block_peer(p) {
                                resting.push_back((Instant::now(), p));
                            }
                        }
                        SwarmEvent::ConnectionEstablished { peer_id, endpoint, .. }
                            if net::is_loopback(endpoint.get_remote_address()) =>
                        {
                            same_computer.insert(peer_id);
                        }
                        _ => {}
                    },
                }
            }
        });
        // Wait for the first bootstrap round (bounded, so an idle network does not hang).
        let _ = tokio::time::timeout(std::time::Duration::from_secs(10), ready_rx).await;
        Ok(Self {
            peer_id,
            cmd: tx,
            directories: Arc::default(),
            earlier: Arc::default(),
        })
    }

    /// This client's libp2p peer id.
    pub fn peer_id(&self) -> PeerId {
        self.peer_id
    }

    async fn call<T>(&self, f: impl FnOnce(oneshot::Sender<T>) -> Cmd) -> Result<T, ClientError> {
        let (tx, rx) = oneshot::channel();
        self.cmd
            .send(f(tx))
            .await
            .map_err(|_| ClientError::Stopped)?;
        rx.await.map_err(|_| ClientError::Stopped)
    }

    /// Asks a node about the test chain. `None` if it does not keep the chain.
    pub async fn ask_chain(
        &self,
        node: PeerId,
        question: Vec<u8>,
    ) -> Result<Option<Vec<u8>>, ClientError> {
        match self.request(node, Request::Chain { question }).await? {
            Response::Chain(answer) => Ok(Some(answer)),
            Response::Error {
                code: ErrorCode::Limit,
                message,
            } => Err(ClientError::Network(message)),
            _ => Ok(None),
        }
    }

    /// Mailbox nodes in the local routing table.
    pub async fn nodes(&self) -> Result<Vec<PeerId>, ClientError> {
        self.call(Cmd::Peers).await
    }

    /// How many nodes this client is connected to now.
    pub async fn connected_nodes(&self) -> Result<usize, ClientError> {
        Ok(self.call(Cmd::Connected).await?.len())
    }

    /// The nodes that answer now, by asking for those near a few random points
    /// of the network. A small network is seen whole; of a large one, a sample.
    pub async fn survey(&self) -> Result<Vec<SeenNode>, ClientError> {
        let asks = (0..SURVEY_POINTS).map(|_| self.closest(PeerId::random().to_bytes()));
        let mut peers: BTreeSet<PeerId> = BTreeSet::new();
        for found in futures::future::join_all(asks).await {
            peers.extend(found?);
        }
        let connected: HashSet<PeerId> = self.call(Cmd::Connected).await?.into_iter().collect();
        peers.extend(&connected);
        let seen = |peer| SeenNode {
            peer,
            connected: connected.contains(&peer),
        };
        Ok(peers.into_iter().map(seen).collect())
    }

    /// Those of [`Client::nodes`] that can be reached from outside their local network.
    pub async fn outside_nodes(&self) -> Result<Vec<PeerId>, ClientError> {
        self.call(Cmd::Outside).await
    }

    /// Introduces the nodes of different homes that this client knows to each
    /// other, so that all of them, and everyone who uses them, see one network
    /// (spec/05 §9). Nodes that do not answer are skipped.
    pub async fn introduce(&self) -> Result<(), ClientError> {
        let nodes = self.outside_nodes().await?;
        if nodes.len() < 2 {
            return Ok(());
        }
        let asks = nodes.iter().map(|to| {
            let others = nodes.iter().filter(|n| *n != to).take(8);
            let nodes = others.map(|n| n.to_bytes()).collect();
            self.request(*to, Request::Meet { nodes })
        });
        futures::future::join_all(asks).await;
        Ok(())
    }

    /// Nodes closest to `key`, nearest first (Kademlia distance).
    pub async fn closest(&self, key: Vec<u8>) -> Result<Vec<PeerId>, ClientError> {
        let target = kad::KBucketKey::new(key.clone());
        let mut peers = self.call(|tx| Cmd::Closest(key, tx)).await?;
        peers.sort_by_key(|p| kad::KBucketKey::from(*p).distance(&target));
        peers.dedup();
        Ok(peers)
    }

    /// Sends one request to one node.
    pub async fn request(&self, peer: PeerId, req: Request) -> Result<Response, ClientError> {
        let answer = self.call(|tx| Cmd::Request(peer, req, tx)).await?;
        if answer.is_err() {
            self.known_directories().clear();
        }
        answer.map_err(ClientError::Network)
    }

    /// The nodes near each of these fragments of a packet, nearest first.
    async fn lookups(
        &self,
        packet_id: &Digest32,
        indexes: impl Iterator<Item = u16>,
    ) -> Result<Vec<Vec<PeerId>>, ClientError> {
        let asks = indexes.map(|i| self.closest(placement_key(packet_id, i)));
        futures::future::join_all(asks).await.into_iter().collect()
    }

    /// Stores every fragment on the closest node that is not yet over its share
    /// (`ceil(n / nodes)` fragments), trying the next node on failure. When the nodes
    /// with room are gone, the others take more than their share: a message with less
    /// redundancy is better than one that is not sent.
    ///
    /// Fragments travel at the same time: through a bridge or on mobile data each
    /// answer takes long, and waiting for them one by one took many seconds.
    pub async fn send(
        &self,
        receipt: &impl PacketReceipt,
        fragments: &[Fragment],
    ) -> Result<Placement, ClientError> {
        self.place(receipt.encode(), fragments, HashSet::new())
            .await
    }

    /// [`Client::send`] for a sealed receipt: only to nodes that know them.
    pub async fn send_sealed(
        &self,
        notice: &SealedNotice,
        fragments: &[Fragment],
    ) -> Result<Placement, ClientError> {
        let skip = self.earlier_nodes();
        match self.place(notice.receipt.encode(), fragments, skip).await {
            Err(ClientError::Placement(..)) if !self.earlier_nodes().is_empty() => {
                Err(ClientError::EarlierNodes)
            }
            other => other,
        }
    }

    /// `gone` are nodes not to use.
    async fn place(
        &self,
        rbytes: Vec<u8>,
        fragments: &[Fragment],
        mut gone: HashSet<PeerId>,
    ) -> Result<Placement, ClientError> {
        let nodes = self.nodes().await?.len();
        let Some(first) = fragments.first() else {
            return Ok(Placement::default());
        };
        if nodes == 0 {
            return Err(ClientError::NoNodes);
        }
        let n = fragments.len();
        let cap = n.div_ceil(nodes.min(n).max(1));
        let indexes = fragments.iter().map(|f| f.index);
        let near = self.lookups(&first.packet_id, indexes).await?;
        let sealed = AnyReceipt::is_sealed(&rbytes);
        let width = at_once(first.data.len());
        let mut load: HashMap<PeerId, usize> = HashMap::new();
        let mut placement = Placement::default();
        // `gone` gets the nodes that do not answer: a home computer may be off,
        // and waiting for it again for every fragment would take minutes.
        let mut refused: HashSet<(usize, PeerId)> = HashSet::new();
        let mut last = "no candidate node".to_string();
        let mut pending: Vec<usize> = (0..n).collect();
        while !pending.is_empty() {
            let mut round = Vec::with_capacity(pending.len());
            for i in pending.drain(..) {
                let usable = |p: &&PeerId| !gone.contains(*p) && !refused.contains(&(i, **p));
                let has_room = |p: &&PeerId| load.get(*p).copied().unwrap_or(0) < cap;
                let peer = near[i]
                    .iter()
                    .filter(usable)
                    .find(has_room)
                    .or_else(|| near[i].iter().find(usable))
                    .copied()
                    .ok_or_else(|| ClientError::Placement(fragments[i].index, last.clone()))?;
                *load.entry(peer).or_default() += 1;
                round.push((i, peer));
            }
            let answers: Vec<_> = futures::stream::iter(round)
                .map(|(i, peer)| {
                    let req = Request::Store {
                        receipt: rbytes.clone(),
                        fragment: fragments[i].to_bytes(),
                    };
                    async move { (i, peer, self.request(peer, req).await) }
                })
                .buffer_unordered(width)
                .collect()
                .await;
            for (i, peer, answer) in answers {
                match answer {
                    Ok(Response::Ok) => {
                        placement.holders.push((fragments[i].index, peer));
                        continue;
                    }
                    Ok(other) => {
                        refused.insert((i, peer));
                        if sealed && self.is_earlier(peer, &other) {
                            gone.insert(peer);
                        }
                        last = format!("{other:?}");
                    }
                    Err(e) => {
                        gone.insert(peer);
                        last = e.to_string();
                    }
                }
                if let Some(l) = load.get_mut(&peer) {
                    *l -= 1;
                }
                pending.push(i);
            }
        }
        placement.holders.sort();
        Ok(placement)
    }

    /// Fetches any `k` fragments of a packet (its receipt's [`PacketReceipt::info`]), rebuilds the
    /// envelope and checks it against `packet_id`. Also returns every reachable node
    /// that holds fragments of the packet, including nodes it did not need to fetch
    /// from, to confirm collection to all of them afterwards.
    pub async fn fetch(&self, r: &PacketInfo) -> Result<(Vec<u8>, BTreeSet<PeerId>), ClientError> {
        let (k, n) = (usize::from(r.params.k), usize::from(r.params.n));
        let near = self.lookups(&r.packet_id, 0..n as u16).await?;
        let width = at_once(r.envelope_len as usize / k.max(1));
        let mut got: Vec<Fragment> = Vec::new();
        // What each node asked so far holds of this packet.
        let mut asked: HashMap<PeerId, Vec<u16>> = HashMap::new();
        let mut failed: HashSet<(u16, PeerId)> = HashSet::new();
        loop {
            // First the fragments whose place is known, no more than needed.
            let mut want: Vec<(u16, PeerId)> = Vec::new();
            for index in 0..n as u16 {
                if got.len() + want.len() >= k {
                    break;
                }
                if got.iter().any(|f| f.index == index) {
                    continue;
                }
                let holder = asked
                    .iter()
                    .find(|(p, held)| held.contains(&index) && !failed.contains(&(index, **p)));
                want.extend(holder.map(|(p, _)| (index, *p)));
            }
            if !want.is_empty() {
                let answers: Vec<_> = futures::stream::iter(want)
                    .map(|(index, peer)| {
                        let req = Request::Fetch {
                            packet_id: r.packet_id,
                            index,
                        };
                        async move { (index, peer, self.request(peer, req).await) }
                    })
                    .buffer_unordered(width)
                    .collect()
                    .await;
                for (index, peer, answer) in answers {
                    let fragment = match answer {
                        Ok(Response::Fragment(bytes)) => Fragment::from_bytes(&bytes).ok(),
                        _ => None,
                    };
                    match fragment {
                        Some(f) if f.index == index && f.verify(&r.fragment_root).is_ok() => {
                            got.push(f)
                        }
                        _ => {
                            failed.insert((index, peer));
                        }
                    }
                }
                continue;
            }
            // Then, for each fragment not found yet, the next node near it. One
            // List tells everything a node holds of this packet. This goes on once
            // there are enough fragments, so that every node holding one is told
            // about the collection and deletes it.
            let mut ask: BTreeSet<PeerId> = BTreeSet::new();
            for (index, peers) in near.iter().enumerate() {
                let index = index as u16;
                let found = got.iter().any(|f| f.index == index)
                    || asked
                        .iter()
                        .any(|(p, held)| held.contains(&index) && !failed.contains(&(index, *p)));
                if !found {
                    ask.extend(peers.iter().find(|p| !asked.contains_key(p)));
                }
            }
            if ask.is_empty() {
                break;
            }
            let lists = ask
                .into_iter()
                .map(|peer| async move { (peer, self.list(peer, &r.packet_id).await) });
            asked.extend(futures::future::join_all(lists).await);
        }
        if got.len() < k {
            return Err(ClientError::NotEnoughFragments {
                got: got.len(),
                need: k,
            });
        }
        let envelope = reassemble(&got, &r.packet_id, &r.fragment_root)?;
        let holders = asked
            .into_iter()
            .filter(|(_, held)| !held.is_empty())
            .map(|(p, _)| p)
            .collect();
        Ok((envelope, holders))
    }

    /// The fragment indices `peer` holds for a packet (empty if it does not answer).
    async fn list(&self, peer: PeerId, packet_id: &Digest32) -> Vec<u16> {
        let req = Request::List {
            packet_id: *packet_id,
        };
        match self.request(peer, req).await {
            Ok(Response::Indices(v)) => v,
            _ => Vec::new(),
        }
    }

    fn known_directories(&self) -> MutexGuard<'_, Directories> {
        self.directories
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn earlier(&self) -> MutexGuard<'_, HashMap<PeerId, Instant>> {
        self.earlier.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn earlier_nodes(&self) -> HashSet<PeerId> {
        let mut nodes = self.earlier();
        nodes.retain(|_, at| at.elapsed() < EARLIER_FOR);
        nodes.keys().copied().collect()
    }

    /// Whether this answer to something sealed is that of a node which does not
    /// know it. Remembers it.
    fn is_earlier(&self, peer: PeerId, answer: &Response) -> bool {
        let code = ErrorCode::Invalid;
        let earlier = matches!(answer, Response::Error { code: c, .. } if *c == code);
        if earlier {
            self.earlier().insert(peer, Instant::now());
        }
        earlier
    }

    /// The nodes that keep `account`'s directory, nearest first.
    pub async fn directory_nodes(&self, account: &Address) -> Result<Vec<PeerId>, ClientError> {
        self.nodes_near(directory_key(account)).await
    }

    /// The [`DIRECTORY_REPLICAS`] nodes that keep what goes near `key`.
    async fn nodes_near(&self, key: Vec<u8>) -> Result<Vec<PeerId>, ClientError> {
        if let Some((at, nodes)) = self.known_directories().get(&key) {
            if at.elapsed() < DIRECTORY_FRESH {
                return Ok(nodes.clone());
            }
        }
        let mut nodes = self.closest(key.clone()).await?;
        nodes.truncate(DIRECTORY_REPLICAS);
        if nodes.is_empty() {
            return Err(ClientError::NoNodes);
        }
        let mut known = self.known_directories();
        known.retain(|_, (at, _)| at.elapsed() < DIRECTORY_FRESH);
        known.insert(key, (Instant::now(), nodes.clone()));
        Ok(nodes)
    }

    /// Publishes one-time keys of this device on `peer`.
    pub async fn publish_prekeys(
        &self,
        peer: PeerId,
        certificate: Option<&DeviceCertificate>,
        keys: &[SignedPrekey],
    ) -> Result<(), ClientError> {
        let req = Request::PublishPrekeys {
            certificate: certificate.map(|c| c.to_bytes()).unwrap_or_default(),
            prekeys: keys.iter().map(|k| k.to_bytes()).collect(),
        };
        match self.request(peer, req).await? {
            Response::Ok => Ok(()),
            other => Err(ClientError::Network(format!("{other:?}"))),
        }
    }

    /// Takes every key of `kind` that `device` published for `account` away from
    /// `peer`, because their secret parts were lost with the device that made
    /// them. The account's other devices lose as many, and publish more.
    pub async fn withdraw_prekeys(
        &self,
        peer: PeerId,
        account: &Address,
        device: &VerifyingKey,
        kind: PrekeyKind,
    ) -> Result<(), ClientError> {
        // More than a node keeps for one device.
        for _ in 0..1000 {
            let req = Request::TakePrekeys {
                account: *account.as_bytes(),
                kind: kind as u8,
            };
            let list = match self.request(peer, req).await? {
                Response::Prekeys(list) => list,
                Response::Error {
                    code: ErrorCode::NotFound,
                    ..
                } => return Ok(()),
                other => return Err(ClientError::Network(format!("{other:?}"))),
            };
            let ours = |bytes: &Vec<u8>| {
                // Not a last resort, which stays until a newer one takes its place.
                SignedPrekey::from_bytes(bytes)
                    .is_ok_and(|k| k.prekey.device_key == *device && k.prekey.kind == kind)
            };
            if !list.iter().any(|(_, key)| ours(key)) {
                return Ok(());
            }
        }
        Err(ClientError::Network("the node has no end of keys".into()))
    }

    /// Takes one key of `kind` for each device of `account`, from the first of
    /// its directory nodes that has them. If none has, some devices get their
    /// last-resort key, which others may be using too. Keys that do not verify, or whose
    /// device does not speak for the account, are dropped. Empty if the nodes
    /// answered that there are none; an error if no node answered.
    pub async fn take_prekeys(
        &self,
        account: &Address,
        kind: PrekeyKind,
        now: u64,
    ) -> Result<Vec<TakenKey>, ClientError> {
        let mut failed = None;
        let mut answered = false;
        // The best answer so far, and how many last-resort keys are in it.
        let mut best: Option<(usize, Vec<TakenKey>)> = None;
        for peer in self.directory_nodes(account).await? {
            let req = Request::TakePrekeys {
                account: *account.as_bytes(),
                kind: kind as u8,
            };
            let list = match self.request(peer, req).await {
                Ok(Response::Prekeys(list)) => list,
                Ok(_) => continue,
                Err(e) => {
                    failed = Some(e);
                    continue;
                }
            };
            answered = true;
            let mut out = Vec::new();
            for (cert, key) in list {
                let certificate = if cert.is_empty() {
                    None
                } else {
                    match DeviceCertificate::from_bytes(&cert) {
                        Ok(c) => Some(c),
                        Err(_) => continue,
                    }
                };
                let Ok(key) = SignedPrekey::from_bytes(&key) else {
                    continue;
                };
                let p = &key.prekey;
                if p.account != *account
                    || (p.kind != kind && Some(p.kind) != kind.last_resort())
                    || p.expires_at <= now
                    || !device_authorized(account, &p.device_key, certificate.as_ref())
                {
                    continue;
                }
                out.push(TakenKey { certificate, key });
            }
            if out.is_empty() {
                continue;
            }
            let reused = out.iter().filter(|t| t.key.prekey.kind != kind).count();
            if reused == 0 {
                return Ok(out);
            }
            if best.as_ref().is_none_or(|(least, _)| reused < *least) {
                best = Some((reused, out));
            }
        }
        if let Some((_, keys)) = best {
            return Ok(keys);
        }
        match failed {
            Some(e) if !answered => Err(e),
            _ => Ok(Vec::new()),
        }
    }

    /// Puts `receipt` in its recipient's inbox on the recipient's directory
    /// nodes. Returns how many accepted it.
    pub async fn notify(&self, receipt: &SignedReceipt) -> Result<usize, ClientError> {
        let nodes = self.directory_nodes(&receipt.receipt.recipient).await?;
        let req = Request::Notify {
            receipt: receipt.to_bytes(),
        };
        Ok(self.accepted(nodes, &req).await)
    }

    /// The nodes that keep a sealed inbox of a conversation.
    pub async fn inbox_nodes(&self, inbox: &Digest32) -> Result<Vec<PeerId>, ClientError> {
        self.nodes_near(inbox.to_vec()).await
    }

    /// Puts a sealed notice in its inbox: that of `account` for a first contact,
    /// or that of a conversation. Returns how many nodes accepted it.
    pub async fn notify_sealed(
        &self,
        notice: &SealedNotice,
        account: Option<&Address>,
    ) -> Result<usize, ClientError> {
        let nodes = match account {
            Some(a) => self.directory_nodes(a).await?,
            None => self.inbox_nodes(&notice.inbox).await?,
        };
        let asks = nodes.into_iter().map(|p| {
            let receipt = notice.to_bytes();
            async move { (p, self.request(p, Request::Notify { receipt }).await) }
        });
        let (mut accepted, mut earlier) = (0, false);
        for (peer, answer) in futures::future::join_all(asks).await {
            match answer {
                Ok(Response::Ok) => accepted += 1,
                Ok(other) => earlier |= self.is_earlier(peer, &other),
                Err(_) => {}
            }
        }
        if accepted == 0 && earlier {
            return Err(ClientError::EarlierNodes);
        }
        Ok(accepted)
    }

    /// Reads inboxes of conversations, from the start, on the nodes that keep
    /// each. Returns every notice once, oldest first, and the nodes that gave it.
    /// Nodes that do not answer, or do not know sealed inboxes, are skipped; an
    /// error if none answered.
    pub async fn sealed_inboxes(
        &self,
        inboxes: &[Digest32],
    ) -> Result<Vec<(SealedNotice, Vec<PeerId>)>, ClientError> {
        let near = inboxes.iter().map(|i| self.nodes_near(i.to_vec()));
        let near = futures::future::join_all(near).await;
        let mut by_node: HashMap<PeerId, Vec<Digest32>> = HashMap::new();
        for (inbox, nodes) in inboxes.iter().zip(near) {
            for node in nodes? {
                by_node.entry(node).or_default().push(*inbox);
            }
        }
        let asks = by_node.iter().flat_map(|(peer, inboxes)| {
            inboxes
                .chunks(MAX_QUERY_INBOXES)
                .map(move |some| async move { (*peer, self.read_sealed(*peer, some).await) })
        });
        let mut found: HashMap<Vec<u8>, (SealedNotice, Vec<PeerId>)> = HashMap::new();
        let (mut answered, mut failed) = (inboxes.is_empty(), None);
        for (peer, answer) in futures::future::join_all(asks).await {
            match answer {
                Ok(notices) => {
                    answered = true;
                    for n in notices {
                        let entry = found.entry(n.to_bytes()).or_insert((n, Vec::new()));
                        entry.1.push(peer);
                    }
                }
                Err(e) => failed = Some(e),
            }
        }
        match failed {
            Some(e) if !answered => return Err(e),
            _ => {}
        }
        let mut all: Vec<_> = found.into_values().collect();
        all.sort_by_key(|(n, _)| (n.receipt.info.created_at, n.receipt.info.packet_id));
        Ok(all)
    }

    /// Everything that one node has in these inboxes.
    async fn read_sealed(
        &self,
        peer: PeerId,
        inboxes: &[Digest32],
    ) -> Result<Vec<SealedNotice>, ClientError> {
        let mut query = SealedQuery {
            inboxes: inboxes.iter().map(|i| (*i, (0, [0; 32]))).collect(),
        };
        let mut out = Vec::new();
        for _ in 0..MAX_PAGES {
            let req = Request::Inbox {
                certificate: Vec::new(),
                query: query.to_bytes(),
            };
            let (page, more) = match self.request(peer, req).await? {
                Response::Inbox { receipts, more, .. } => (receipts, more),
                other => {
                    self.is_earlier(peer, &other);
                    return Ok(out);
                }
            };
            let before = out.len();
            for bytes in page {
                let Ok(n) = SealedNotice::from_bytes(&bytes) else {
                    continue;
                };
                let at = (n.receipt.info.created_at, n.receipt.info.packet_id);
                let asked = query.inboxes.iter_mut().find(|(i, _)| *i == n.inbox);
                match asked {
                    Some((_, after)) if n.kind == InboxKind::Conversation && at > *after => {
                        *after = at;
                        out.push(n);
                    }
                    _ => {}
                }
            }
            if !more || out.len() == before {
                break;
            }
        }
        Ok(out)
    }

    /// Tells `nodes` that a sealed packet was collected, so they delete it and
    /// its notice. Returns how many had it.
    pub async fn claim(&self, claim: &Claim, nodes: impl IntoIterator<Item = PeerId>) -> usize {
        let req = Request::Collected {
            attestation: claim.to_bytes(),
        };
        self.accepted(nodes, &req).await
    }

    /// Reads `account`'s inbox after `after` from every directory node, signing
    /// one query per node with `device` (and its certificate on a linked device).
    pub async fn inbox(
        &self,
        device: &IdentityKey,
        certificate: Option<&DeviceCertificate>,
        account: &Address,
        after: (u64, Digest32),
        now: u64,
    ) -> Result<InboxPage, ClientError> {
        let cert = certificate.map(|c| c.to_bytes()).unwrap_or_default();
        let mut page = InboxPage::default();
        let mut seen = BTreeSet::new();
        let mut answered = 0;
        let mut asks = Vec::new();
        for peer in self.directory_nodes(account).await? {
            let query = InboxQuery::sign(device, *account, after, now)?;
            let req = Request::Inbox {
                certificate: cert.clone(),
                query: query.to_bytes(),
            };
            asks.push(async move { (peer, self.request(peer, req).await) });
        }
        for (peer, answer) in futures::future::join_all(asks).await {
            let Ok(Response::Inbox {
                receipts,
                more,
                prekeys_left,
            }) = answer
            else {
                continue;
            };
            answered += 1;
            page.more |= more;
            page.prekeys_left.push((peer, prekeys_left));
            for bytes in receipts {
                let Ok(r) = InboxEntry::from_bytes(&bytes) else {
                    continue;
                };
                let pos = r.position();
                if r.is_for(account) && pos > after && seen.insert(pos) {
                    page.receipts.push(r);
                }
            }
        }
        if answered == 0 {
            return Err(ClientError::NoNodes);
        }
        page.receipts.sort_by_key(InboxEntry::position);
        Ok(page)
    }

    /// Sends a `collected` attestation to `nodes`, so they delete the packet.
    /// Returns how many nodes accepted it.
    pub async fn confirm(
        &self,
        attestation: &Attestation,
        nodes: impl IntoIterator<Item = PeerId>,
    ) -> usize {
        let req = Request::Collected {
            attestation: attestation.to_bytes(),
        };
        self.accepted(nodes, &req).await
    }

    /// Sends the same request to `nodes` at the same time. Returns how many accepted it.
    async fn accepted(&self, nodes: impl IntoIterator<Item = PeerId>, req: &Request) -> usize {
        let asks = nodes.into_iter().map(|p| self.request(p, req.clone()));
        futures::future::join_all(asks)
            .await
            .into_iter()
            .filter(|r| matches!(r, Ok(Response::Ok)))
            .count()
    }

    /// Challenges `peer` to prove it still holds fragment `index`. `Ok(true)` if the
    /// proof checks against the receipt.
    pub async fn challenge(
        &self,
        peer: PeerId,
        receipt: &SignedReceipt,
        index: u16,
        nonce: [u8; 32],
    ) -> Result<bool, ClientError> {
        let r = &receipt.receipt;
        let c = Challenge {
            packet_id: r.packet_id,
            fragment_index: index,
            nonce,
        };
        match self
            .request(
                peer,
                Request::Challenge {
                    challenge: c.to_bytes(),
                },
            )
            .await?
        {
            Response::Proof(p) => Ok(RetentionProof::from_bytes(&p)
                .and_then(|p| p.verify(&c, &r.fragment_root, r.params, r.envelope_len))
                .is_ok()),
            _ => Ok(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn params_tolerate_failures() {
        assert_eq!(params_for(1), FragmentParams::default());
        assert_eq!(params_for(20), FragmentParams::default());
        for nodes in 2..16usize {
            let p = params_for(nodes);
            p.validate().unwrap();
            let m = usize::from(p.n).div_ceil(nodes);
            let f = ((nodes - 1) / 2).max(1);
            assert!(
                usize::from(p.n) - m * f >= usize::from(p.k),
                "{nodes}: {p:?}"
            );
        }
        assert_eq!(params_for(5), FragmentParams { k: 12, n: 20 });
    }
}
