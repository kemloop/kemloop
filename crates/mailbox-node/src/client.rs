//! The client side of the mailbox protocol: how a sender places fragments and how a
//! recipient fetches them and confirms collection (`spec/05-mailbox-protocol.md` §2).

use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use std::time::Duration;

use futures::StreamExt;
use libp2p::kad::{self, QueryId, QueryResult};
use libp2p::request_response::{self, Message, OutboundRequestId};
use libp2p::swarm::{DialError, SwarmEvent};
use libp2p::{identify, identity, Multiaddr, PeerId};
use packet::{
    device_authorized, reassemble, Attestation, Challenge, Digest32, Fragment, FragmentParams,
    InboxQuery, PrekeyKind, RetentionProof, SignedPrekey, SignedReceipt,
};
use pq_crypto::{Address, DeviceCertificate, IdentityKey};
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

/// How many points of the network [`Client::survey`] asks about.
const SURVEY_POINTS: usize = 4;

/// The key a fragment is placed near: `SHA3-256(packet_id ‖ index u16)` (spec/05 §2).
pub fn placement_key(packet_id: &Digest32, index: u16) -> Vec<u8> {
    let mut h = Sha3_256::new();
    h.update(packet_id);
    h.update(index.to_be_bytes());
    h.finalize().to_vec()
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
    /// Receipts, oldest first, each once.
    pub receipts: Vec<SignedReceipt>,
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

/// A connection to the mailbox network. Cheap to clone.
#[derive(Clone)]
pub struct Client {
    peer_id: PeerId,
    cmd: mpsc::Sender<Cmd>,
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
        Ok(Self { peer_id, cmd: tx })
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
        self.call(|tx| Cmd::Request(peer, req, tx))
            .await?
            .map_err(ClientError::Network)
    }

    /// Stores every fragment on the closest node that is not yet over its share
    /// (`ceil(n / nodes)` fragments), trying the next node on failure. When the nodes
    /// with room are gone, the others take more than their share: a message with less
    /// redundancy is better than one that is not sent.
    pub async fn send(
        &self,
        receipt: &SignedReceipt,
        fragments: &[Fragment],
    ) -> Result<Placement, ClientError> {
        let nodes = self.nodes().await?.len();
        if nodes == 0 {
            return Err(ClientError::NoNodes);
        }
        let n = fragments.len();
        let cap = n.div_ceil(nodes.min(n).max(1));
        let mut load: HashMap<PeerId, usize> = HashMap::new();
        let mut placement = Placement::default();
        let rbytes = receipt.to_bytes();
        // Nodes that did not answer: a home computer may be off, and waiting for
        // it again for every fragment would take minutes.
        let mut gone: HashSet<PeerId> = HashSet::new();
        for f in fragments {
            let candidates = self.closest(placement_key(&f.packet_id, f.index)).await?;
            let mut last = "no candidate node".to_string();
            let mut done = false;
            let full = |p: &PeerId| load.get(p).copied().unwrap_or(0) >= cap;
            let (over, room): (Vec<_>, Vec<_>) = candidates.into_iter().partition(full);
            for peer in room.into_iter().chain(over) {
                if gone.contains(&peer) {
                    continue;
                }
                let req = Request::Store {
                    receipt: rbytes.clone(),
                    fragment: f.to_bytes(),
                };
                match self.request(peer, req).await {
                    Ok(Response::Ok) => {
                        *load.entry(peer).or_default() += 1;
                        placement.holders.push((f.index, peer));
                        done = true;
                        break;
                    }
                    Ok(other) => last = format!("{other:?}"),
                    Err(e) => {
                        gone.insert(peer);
                        last = e.to_string();
                    }
                }
            }
            if !done {
                return Err(ClientError::Placement(f.index, last));
            }
        }
        Ok(placement)
    }

    /// Fetches any `k` fragments of the packet described by `receipt`, rebuilds the
    /// envelope and checks it against `packet_id`. Also returns every reachable node
    /// that holds fragments of the packet, including nodes it did not need to fetch
    /// from, to confirm collection to all of them afterwards.
    pub async fn fetch(
        &self,
        receipt: &SignedReceipt,
    ) -> Result<(Vec<u8>, BTreeSet<PeerId>), ClientError> {
        let r = &receipt.receipt;
        let k = usize::from(r.params.k);
        let mut got: Vec<Fragment> = Vec::new();
        let mut seen = BTreeSet::new();
        let mut asked: HashMap<PeerId, Vec<u16>> = HashMap::new();
        for index in 0..u16::from(r.params.n) {
            if got.len() >= k {
                break;
            }
            // Nodes already known to hold this index come first; a DHT lookup is only
            // needed when none of the nodes asked so far has it.
            let mut candidates: Vec<PeerId> = asked
                .iter()
                .filter(|(_, held)| held.contains(&index))
                .map(|(p, _)| *p)
                .collect();
            if candidates.is_empty() {
                candidates = self.closest(placement_key(&r.packet_id, index)).await?;
            }
            for peer in candidates {
                // One List per node tells us everything it holds for this packet.
                if let Entry::Vacant(slot) = asked.entry(peer) {
                    let held = self.list(peer, &r.packet_id).await;
                    if !held.is_empty() {
                        seen.insert(peer);
                    }
                    slot.insert(held);
                }
                if !asked[&peer].contains(&index) {
                    continue;
                }
                let req = Request::Fetch {
                    packet_id: r.packet_id,
                    index,
                };
                if let Ok(Response::Fragment(bytes)) = self.request(peer, req).await {
                    if let Ok(f) = Fragment::from_bytes(&bytes) {
                        if f.index == index && f.verify(&r.fragment_root).is_ok() {
                            got.push(f);
                            break;
                        }
                    }
                }
            }
        }
        if got.len() < k {
            return Err(ClientError::NotEnoughFragments {
                got: got.len(),
                need: k,
            });
        }
        let envelope = reassemble(&got, &r.packet_id, &r.fragment_root)?;

        // The k fragments may have come from fewer nodes than hold the packet. Look up
        // the holders of every index not seen yet, so that every node holding a
        // fragment is told about the collection and deletes it.
        for index in 0..u16::from(r.params.n) {
            if asked.values().any(|held| held.contains(&index)) {
                continue;
            }
            for peer in self
                .closest(placement_key(&r.packet_id, index))
                .await
                .unwrap_or_default()
            {
                if let Entry::Vacant(slot) = asked.entry(peer) {
                    let held = self.list(peer, &r.packet_id).await;
                    if !held.is_empty() {
                        seen.insert(peer);
                    }
                    slot.insert(held);
                }
            }
        }
        Ok((envelope, seen))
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

    /// The nodes that keep `account`'s directory, nearest first.
    pub async fn directory_nodes(&self, account: &Address) -> Result<Vec<PeerId>, ClientError> {
        let mut nodes = self.closest(directory_key(account)).await?;
        nodes.truncate(DIRECTORY_REPLICAS);
        if nodes.is_empty() {
            return Err(ClientError::NoNodes);
        }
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

    /// Takes one key of `kind` for each device of `account`, from the first of
    /// its directory nodes that has any. Keys that do not verify, or whose
    /// device does not speak for the account, are dropped.
    pub async fn take_prekeys(
        &self,
        account: &Address,
        kind: PrekeyKind,
        now: u64,
    ) -> Result<Vec<TakenKey>, ClientError> {
        for peer in self.directory_nodes(account).await? {
            let req = Request::TakePrekeys {
                account: *account.as_bytes(),
                kind: kind as u8,
            };
            let Ok(Response::Prekeys(list)) = self.request(peer, req).await else {
                continue;
            };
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
                    || p.kind != kind
                    || p.expires_at <= now
                    || !device_authorized(account, &p.device_key, certificate.as_ref())
                {
                    continue;
                }
                out.push(TakenKey { certificate, key });
            }
            if !out.is_empty() {
                return Ok(out);
            }
        }
        Ok(Vec::new())
    }

    /// Puts `receipt` in its recipient's inbox on the recipient's directory
    /// nodes. Returns how many accepted it.
    pub async fn notify(&self, receipt: &SignedReceipt) -> Result<usize, ClientError> {
        let bytes = receipt.to_bytes();
        let mut ok = 0;
        for peer in self.directory_nodes(&receipt.receipt.recipient).await? {
            let req = Request::Notify {
                receipt: bytes.clone(),
            };
            if matches!(self.request(peer, req).await, Ok(Response::Ok)) {
                ok += 1;
            }
        }
        Ok(ok)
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
        for peer in self.directory_nodes(account).await? {
            let query = InboxQuery::sign(device, *account, after, now)?;
            let req = Request::Inbox {
                certificate: cert.clone(),
                query: query.to_bytes(),
            };
            let Ok(Response::Inbox {
                receipts,
                more,
                prekeys_left,
            }) = self.request(peer, req).await
            else {
                continue;
            };
            answered += 1;
            page.more |= more;
            page.prekeys_left.push((peer, prekeys_left));
            for bytes in receipts {
                let Ok(r) = SignedReceipt::from_bytes(&bytes) else {
                    continue;
                };
                let pos = (r.receipt.created_at, r.receipt.packet_id);
                if r.receipt.recipient == *account && pos > after && seen.insert(pos) {
                    page.receipts.push(r);
                }
            }
        }
        if answered == 0 {
            return Err(ClientError::NoNodes);
        }
        page.receipts
            .sort_by_key(|r| (r.receipt.created_at, r.receipt.packet_id));
        Ok(page)
    }

    /// Sends a `collected` attestation to `nodes`, so they delete the packet.
    /// Returns how many nodes accepted it.
    pub async fn confirm(
        &self,
        attestation: &Attestation,
        nodes: impl IntoIterator<Item = PeerId>,
    ) -> usize {
        let bytes = attestation.to_bytes();
        let mut ok = 0;
        for peer in nodes {
            let req = Request::Collected {
                attestation: bytes.clone(),
            };
            if matches!(self.request(peer, req).await, Ok(Response::Ok)) {
                ok += 1;
            }
        }
        ok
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
