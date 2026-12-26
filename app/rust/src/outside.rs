//! Chatting with people outside this Wi-Fi: which nodes in other homes this
//! device uses, and how they travel in contact links (ADR 0014).
//!
//! `outside.json` holds the *home nodes*: those this device used on its own
//! Wi-Fi and that can be reached from outside. Away from home the device goes
//! back to them, and its contact link names them, so that contacts leave their
//! messages where this account reads them.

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

static BRIDGES: RwLock<Option<Bridges>> = RwLock::new(None);

/// Uses other bridges than the public ones (tests, or an own server).
pub fn use_bridges(b: Bridges) {
    *BRIDGES.write().expect("nothing panics while writing") = Some(b);
}

pub(crate) fn bridges() -> Bridges {
    let set = BRIDGES.read().ok().and_then(|b| b.clone());
    set.unwrap_or_default()
}

/// Version 1 of the file: peer ids, the most recent first.
#[derive(Default, Serialize, Deserialize)]
struct Saved {
    version: u32,
    home: Vec<String>,
}

pub(crate) fn home_nodes(dir: &Path) -> Vec<String> {
    let saved: Saved = std::fs::read(dir.join(FILE))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    saved.home
}

/// Remembers the nodes of this Wi-Fi, before those of an earlier one.
pub(crate) fn remember_home(dir: &Path, found: &[String]) -> Result<(), CoreError> {
    let before = home_nodes(dir);
    let mut home = found.to_vec();
    home.extend(before.iter().filter(|n| !found.contains(n)).cloned());
    home.truncate(LINK_NODES);
    if home == before {
        return Ok(());
    }
    let bytes =
        serde_json::to_vec_pretty(&Saved { version: 1, home }).map_err(CoreError::storage)?;
    write_atomic(dir, FILE, &bytes)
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
    let mut contacts = Book::load(dir)?.contacts;
    contacts.sort_by_key(|c| std::cmp::Reverse(c.added_at));
    let mut nodes: Vec<String> = Vec::new();
    for n in contacts.into_iter().flat_map(|c| c.nodes) {
        if !nodes.contains(&n) {
            nodes.push(n);
        }
    }
    Ok(nodes)
}

/// The addresses of the nodes in other homes to connect to: this account's own
/// from its home, and those of its contacts.
pub(crate) fn addresses(dir: &Path) -> Result<Vec<Multiaddr>, CoreError> {
    let mut nodes = home_nodes(dir);
    nodes.extend(contact_nodes(dir)?.into_iter().take(CONTACT_NODES));
    nodes.dedup();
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
