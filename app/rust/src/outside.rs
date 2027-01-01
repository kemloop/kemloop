//! Chatting over the global network (ADR 0016): which of its nodes this device
//! goes back to, and which ones travel in contact links (ADR 0014).
//!
//! `outside.json` holds the *home nodes*: those this device used on its own
//! Wi-Fi and that can be reached from outside. Away from home the device goes
//! back to them, and its contact link names them, so that contacts leave their
//! messages where this account reads them. It also holds the nodes of the network
//! seen the last time, to get in again even if nobody offers an entry.

use std::path::Path;
use std::sync::RwLock;

use mailbox_node::outside::{address, peer_of};
use mailbox_node::{Bridges, Multiaddr};
use serde::{Deserialize, Serialize};

use crate::api::contacts::CoreError;
use crate::contacts::{write_atomic, Book};

const FILE: &str = "outside.json";
/// How many nodes a contact link names, and how many are remembered as home.
pub(crate) const LINK_NODES: usize = 2;
/// How many nodes of contacts to connect to; the network they form knows the rest.
const CONTACT_NODES: usize = 16;
/// How many nodes of the network to remember.
const SEEN_NODES: usize = 16;

static BRIDGES: RwLock<Option<Bridges>> = RwLock::new(None);

/// Uses other bridges than the public ones (tests, or an own server).
pub fn use_bridges(b: Bridges) {
    *BRIDGES.write().expect("nothing panics while writing") = Some(b);
}

pub(crate) fn bridges() -> Bridges {
    let set = BRIDGES.read().ok().and_then(|b| b.clone());
    set.unwrap_or_else(Bridges::global)
}

/// Version 1 of the file: peer ids, the most recent first.
#[derive(Default, Serialize, Deserialize)]
struct Saved {
    version: u32,
    home: Vec<String>,
    #[serde(default)]
    seen: Vec<String>,
}

fn load(dir: &Path) -> Saved {
    std::fs::read(dir.join(FILE))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save(dir: &Path, home: Vec<String>, seen: Vec<String>) -> Result<(), CoreError> {
    let saved = Saved {
        version: 1,
        home,
        seen,
    };
    let bytes = serde_json::to_vec_pretty(&saved).map_err(CoreError::storage)?;
    write_atomic(dir, FILE, &bytes)
}

pub(crate) fn home_nodes(dir: &Path) -> Vec<String> {
    load(dir).home
}

/// Remembers nodes of the network that this device is connected to, before
/// those of earlier times.
pub(crate) fn remember_seen(dir: &Path, found: &[String]) -> Result<(), CoreError> {
    let before = load(dir);
    let mut seen = found.to_vec();
    seen.extend(before.seen.iter().filter(|n| !found.contains(n)).cloned());
    seen.truncate(SEEN_NODES);
    if seen == before.seen {
        return Ok(());
    }
    save(dir, before.home, seen)
}

/// Remembers the nodes of this Wi-Fi, before those of an earlier one.
pub(crate) fn remember_home(dir: &Path, found: &[String]) -> Result<(), CoreError> {
    let Saved {
        home: before, seen, ..
    } = load(dir);
    let mut home = found.to_vec();
    home.extend(before.iter().filter(|n| !found.contains(n)).cloned());
    home.truncate(LINK_NODES);
    if home == before {
        return Ok(());
    }
    save(dir, home, seen)
}

/// Peer ids in a contact link, without anything that is not one.
pub(crate) fn valid_nodes(list: &str) -> Vec<String> {
    list.split(',')
        .filter_map(|n| format!("/p2p/{n}").parse::<Multiaddr>().ok())
        .filter_map(|a| peer_of(&a))
        .map(|p| p.to_string())
        .take(LINK_NODES)
        .collect()
}

fn contact_nodes(dir: &Path) -> Result<Vec<String>, CoreError> {
    let mut book = Book::load(dir)?;
    // Their node would learn when this device is online.
    let blocked = std::mem::take(&mut book.blocked);
    let mut contacts = book.contacts;
    contacts.retain(|c| !blocked.contains(&c.address));
    contacts.sort_by_key(|c| std::cmp::Reverse(c.added_at));
    let mut nodes: Vec<String> = Vec::new();
    for n in contacts.into_iter().flat_map(|c| c.nodes) {
        if !nodes.contains(&n) {
            nodes.push(n);
        }
    }
    Ok(nodes)
}

/// The addresses of the nodes to connect to outside this network: this
/// account's own from its home, those of its contacts, and those seen before.
pub(crate) fn addresses(dir: &Path) -> Result<Vec<Multiaddr>, CoreError> {
    let Saved { home, seen, .. } = load(dir);
    let mut nodes = home;
    let contacts = contact_nodes(dir)?.into_iter().take(CONTACT_NODES);
    for n in contacts.chain(seen) {
        if !nodes.contains(&n) {
            nodes.push(n);
        }
    }
    Ok(nodes
        .iter()
        .filter_map(|n| n.parse().ok().map(address))
        .collect())
}

/// The nodes to name in this account's contact link: those of its home, or, if
/// it has none, those it uses of its contacts.
pub(crate) fn link_nodes(dir: &Path) -> Result<Vec<String>, CoreError> {
    let mut nodes = home_nodes(dir);
    if nodes.is_empty() {
        nodes = contact_nodes(dir)?;
    }
    nodes.truncate(LINK_NODES);
    Ok(nodes)
}
