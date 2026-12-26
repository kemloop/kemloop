//! This computer's own mailbox node, and finding nodes on the local network.
//!
//! The node runs inside the app, so there is nothing else to download. It keeps
//! encrypted messages until the devices they are for collect them.

use std::net::Ipv4Addr;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use mailbox_node::{lan, load_or_create_key, Multiaddr, Node, NodeConfig, NodeEvent};

use crate::api::contacts::{CoreError, ErrorCode};
use crate::api::test_chain;
use crate::contacts::now;
use crate::firewall;
use crate::journal::{self, ActivityKind};
use crate::outside::bridges;
use crate::runtime::RUNTIME;

/// The UDP port the node prefers; any free one if it is taken.
const NODE_PORT: u16 = 4100;

struct Running {
    node: Node,
    since: u64,
    /// `/udp/…/quic-v1/p2p/…`, the part of its address after the IP address.
    rest: String,
}

static NODE: Mutex<Option<Running>> = Mutex::new(None);

/// What this computer's node is doing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeStatus {
    /// Other devices connected to the node now.
    pub devices: u32,
    /// Other nodes it is connected to now.
    pub nodes: u32,
    /// Encrypted packets waiting to be collected.
    pub waiting: u32,
    /// Bytes they take.
    pub stored_bytes: u64,
    /// Packets collected by their recipients since the node started.
    pub delivered: u32,
    /// When it started (Unix seconds).
    pub since: u64,
    /// Whether devices on this network find it by themselves.
    pub discoverable: bool,
    /// Whether it can be reached from outside this network now. Nothing if the
    /// user has not allowed it; false while no bridge answers.
    pub outside: Option<bool>,
    /// Its addresses on the computer's networks, to type in by hand elsewhere.
    /// Empty when the computer is on no network.
    pub addresses: Vec<String>,
}

fn node_error(e: impl std::fmt::Display) -> CoreError {
    CoreError {
        code: ErrorCode::Node,
        detail: e.to_string(),
    }
}

fn running() -> Result<MutexGuard<'static, Option<Running>>, CoreError> {
    NODE.lock().map_err(node_error)
}

fn log_event(e: NodeEvent) {
    use ActivityKind as K;
    match e {
        NodeEvent::DeviceConnected => journal::record(K::DeviceConnected, ""),
        NodeEvent::DeviceLeft => journal::record(K::DeviceLeft, ""),
        NodeEvent::NodeConnected => journal::record(K::OtherNodeConnected, ""),
        NodeEvent::NodeLeft => journal::record(K::OtherNodeLeft, ""),
        NodeEvent::PacketStored => journal::record(K::MessageStored, ""),
        NodeEvent::PacketDelivered => journal::record(K::MessageDelivered, ""),
        NodeEvent::PacketsExpired(n) => journal::record(K::MessagesExpired, n),
        NodeEvent::Refused { request, reason } => {
            journal::record(K::RequestRefused, format!("{request}: {reason}"));
        }
    }
}

/// Starts this computer's node, which keeps its data in `dir`. Does nothing if
/// it is already running. With `outside`, it joins the global network: anyone can
/// find it and leave encrypted messages on it, through a public bridge, which is
/// the only one that sees its IP address.
pub fn start_node(dir: String, outside: bool) -> Result<(), CoreError> {
    start(&dir, outside).inspect_err(|e| journal::record(ActivityKind::NodeFailed, &e.detail))
}

fn start(dir: &str, outside: bool) -> Result<(), CoreError> {
    let mut slot = running()?;
    if slot.is_some() {
        return Ok(());
    }
    let dir = Path::new(dir);
    let listen_on = |port: u16| {
        let listen: Multiaddr = format!("/ip4/0.0.0.0/udp/{port}/quic-v1")
            .parse()
            .map_err(node_error)?;
        let mut cfg = NodeConfig::new(dir.to_path_buf(), vec![listen], Vec::new());
        cfg.keypair = load_or_create_key(dir).map_err(node_error)?;
        cfg.lan = Some(lan::LAN_PORT);
        cfg.outside = outside.then(bridges);
        cfg.events = Some(Arc::new(log_event));
        cfg.chain = Some(Arc::new(|question| {
            Box::pin(async move { Some(test_chain::keeper()?.answer(&question).await) })
        }));
        RUNTIME.block_on(Node::start(cfg)).map_err(node_error)
    };
    // The system frees the port a moment after a node stops. Without the wait, a
    // node that restarts would change its address.
    let mut free = false;
    for _ in 0..10 {
        free = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, NODE_PORT)).is_ok();
        if free {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let node = if free {
        listen_on(NODE_PORT).or_else(|_| listen_on(0))?
    } else {
        listen_on(0)?
    };
    let address = node.addresses().first().map(ToString::to_string);
    let rest = address
        .as_deref()
        .and_then(|a| a.find("/udp/").map(|i| a[i..].to_owned()))
        .ok_or_else(|| node_error("the node has no address"))?;
    *slot = Some(Running {
        node,
        since: now(),
        rest,
    });
    journal::record(ActivityKind::NodeStarted, "");
    Ok(())
}

/// The peer id of this computer's node, if it is on.
pub(crate) fn own_peer_id() -> Result<Option<String>, CoreError> {
    Ok(running()?.as_ref().map(|r| r.node.peer_id().to_string()))
}

/// Stops this computer's node. What it keeps stays on disk for the next start.
pub fn stop_node() -> Result<(), CoreError> {
    if let Some(r) = running()?.take() {
        RUNTIME.block_on(r.node.stop());
        journal::record(ActivityKind::NodeStopped, "");
    }
    Ok(())
}

/// What this computer's node is doing, or nothing if it is off.
pub fn node_status() -> Result<Option<NodeStatus>, CoreError> {
    let slot = running()?;
    let Some(r) = slot.as_ref() else {
        return Ok(None);
    };
    let live = r.node.activity();
    let stored = r.node.mailbox().store().stats().map_err(node_error)?;
    Ok(Some(NodeStatus {
        devices: live.devices as u32,
        nodes: live.nodes as u32,
        waiting: stored.packets as u32,
        stored_bytes: stored.bytes,
        delivered: live.delivered as u32,
        since: r.since,
        discoverable: r.node.discoverable(),
        outside: r.node.outside(),
        addresses: lan::local_addresses()
            .into_iter()
            .map(|ip| format!("/ip4/{ip}{}", r.rest))
            .collect(),
    }))
}

/// Looks for nodes on this computer and its local networks (at most 1.5
/// seconds). Returns their addresses, for [`crate::api::chats::set_network`].
pub fn find_nodes() -> Vec<String> {
    let mut found = RUNTIME.block_on(lan::find(lan::LAN_PORT, lan::FIND_WAIT));
    // The own node, also when another program holds the port that answers.
    if let Ok(slot) = running() {
        if let Some(r) = slot.as_ref() {
            if let Ok(a) = format!("/ip4/127.0.0.1{}", r.rest).parse::<Multiaddr>() {
                if !found.contains(&a) {
                    found.insert(0, a);
                }
            }
        }
    }
    if found.is_empty() {
        journal::record(ActivityKind::NoNodeFound, "");
    }
    found.iter().map(ToString::to_string).collect()
}

/// Whether the computer's firewall lets devices of the local network reach the node.
pub fn firewall_open() -> bool {
    firewall::is_open()
}

/// Asks Windows to let devices of the local network reach the node; Windows asks
/// the user. Returns whether they are let in now.
pub fn open_firewall() -> bool {
    firewall::open()
}
