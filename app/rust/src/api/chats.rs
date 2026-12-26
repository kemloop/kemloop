//! Chats: conversations with contacts over the mailbox network.
//!
//! The app connects once to the network ([`set_network`]), then calls
//! [`sync_chats`] when it opens and every few seconds while it is on screen.
//! Messages are kept in `history.json` (see `history.rs`); the keys and MLS
//! state are kept by the core in `conversations.klcs`.

use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use client_core::{Account, AccountError, ChatEvent, MailboxClient, Multiaddr};
use pq_crypto::Address;

use crate::api::contacts::{CoreError, ErrorCode};
use crate::api::node::own_peer_id;
use crate::contacts::now;
use crate::history::{History, Kind, Thread};
use crate::journal::{self, ActivityKind};
use crate::outside;
use crate::runtime::RUNTIME;

struct Network {
    client: MailboxClient,
    /// The peer ids of the nodes found on this Wi-Fi.
    near: Vec<String>,
}

/// The connection to the network, once [`set_network`] succeeded.
static NETWORK: Mutex<Option<Network>> = Mutex::new(None);
/// One chat operation at a time: they all rewrite the same files.
static BUSY: Mutex<()> = Mutex::new(());
/// How long [`set_network`] waits to see the mailbox nodes.
const CONNECT_WAIT: Duration = Duration::from_secs(10);
/// The same away from any node of the local network, where it takes longer.
const CONNECT_WAIT_AWAY: Duration = Duration::from_secs(20);
/// It stops earlier when no more nodes have appeared for this long: a home
/// network often has a single one.
const NO_MORE_NODES: Duration = Duration::from_secs(2);

/// What a history line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// A text message.
    Text,
    /// The chat started.
    Started,
    /// People were added (`from` is who).
    Added,
    /// People were removed (`from` is who).
    Removed,
    /// You were removed from this chat; it is read-only now.
    RemovedMe,
    /// A member linked or unlinked a device (`from` is who): check it was them.
    DevicesChanged,
}

impl From<Kind> for LineKind {
    fn from(k: Kind) -> Self {
        match k {
            Kind::Text => Self::Text,
            Kind::Started => Self::Started,
            Kind::Added => Self::Added,
            Kind::RemovedMembers => Self::Removed,
            Kind::RemovedMe => Self::RemovedMe,
            Kind::DevicesChanged => Self::DevicesChanged,
        }
    }
}

/// One line of a chat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatLine {
    /// Increasing number within the chat.
    pub seq: u64,
    /// What the line is.
    pub kind: LineKind,
    /// The sender of a text, or the member a notice is about (may be empty).
    pub from: String,
    /// Whether this phone sent it.
    pub outgoing: bool,
    /// The text of a message.
    pub text: String,
    /// Unix seconds.
    pub at: u64,
}

/// A chat in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatSummary {
    /// The conversation id (hex).
    pub id: String,
    /// The other members' addresses.
    pub members: Vec<String>,
    /// The last line, if any.
    pub last: Option<ChatLine>,
    /// Lines not seen yet.
    pub unread: u32,
    /// Whether this account is still a member.
    pub active: bool,
}

/// What a [`sync_chats`] brought.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncSummary {
    /// New text messages.
    pub new_messages: u32,
    /// Chats that changed (ids).
    pub changed: Vec<String>,
}

fn network_error(e: impl std::fmt::Display) -> CoreError {
    CoreError {
        code: ErrorCode::Network,
        detail: e.to_string(),
    }
}

fn map(e: AccountError) -> CoreError {
    match e {
        AccountError::Unreachable(_) => ErrorCode::Unreachable.into(),
        AccountError::Network(n) => network_error(n),
        other => other.into(),
    }
}

/// Puts how an operation ended in the activity log. What the user can correct
/// (an empty message, a wrong address) is not a problem of the app.
fn log<T>(result: &Result<T, CoreError>, failed: ActivityKind) {
    if let Err(e) = result {
        match e.code {
            ErrorCode::Network | ErrorCode::NoNetwork | ErrorCode::Storage => {
                journal::record(failed, format!("{:?}: {}", e.code, e.detail));
            }
            ErrorCode::Unreachable => journal::record(failed, "the contact has no keys published"),
            _ => {}
        }
    }
}

pub(crate) fn client() -> Result<MailboxClient, CoreError> {
    NETWORK
        .lock()
        .map_err(CoreError::storage)?
        .as_ref()
        .map(|n| n.client.clone())
        .ok_or_else(|| ErrorCode::NoNetwork.into())
}

/// Remembers which nodes of this Wi-Fi can be reached when away from it. Also
/// before the user allows going outside, so that allowing it away from home is
/// enough to find them; until then nothing leaves this device.
fn remember_home(dir: &Path) -> Result<(), CoreError> {
    let (client, near) = match NETWORK.lock().map_err(CoreError::storage)?.as_ref() {
        Some(n) if !n.near.is_empty() => (n.client.clone(), n.near.clone()),
        _ => return Ok(()),
    };
    let far = RUNTIME
        .block_on(client.outside_nodes())
        .map_err(network_error)?;
    let home: Vec<String> = far
        .iter()
        .map(ToString::to_string)
        .filter(|p| near.contains(p))
        .collect();
    outside::remember_home(dir, &home)
}

/// Connects to the mailbox network through `nodes` (multiaddresses ending in
/// `/p2p/<peer id>`). With `outside`, also to the global network, for which
/// `nodes` may be empty. Returns how many nodes it found.
/// Replaces any earlier connection.
pub fn set_network(dir: String, nodes: Vec<String>, outside: bool) -> Result<u32, CoreError> {
    let result = connect(Path::new(&dir), &nodes, outside);
    if let Ok(found) = result {
        journal::record(ActivityKind::Connected, found);
    }
    log(&result, ActivityKind::ConnectionFailed);
    result
}

fn connect(dir: &Path, nodes: &[String], outside: bool) -> Result<u32, CoreError> {
    let mut addrs = nodes
        .iter()
        .map(|n| n.trim())
        .filter(|n| !n.is_empty())
        .map(|n| n.parse::<Multiaddr>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| CoreError {
            code: ErrorCode::InvalidNode,
            detail: e.to_string(),
        })?;
    let near: Vec<String> = addrs.iter().filter_map(peer_id).collect();
    if outside {
        addrs.extend(outside::addresses(dir)?);
    }
    if addrs.is_empty() && !outside {
        *NETWORK.lock().map_err(CoreError::storage)? = None;
        return Err(ErrorCode::NoNetwork.into());
    }
    let wait = if near.is_empty() {
        CONNECT_WAIT_AWAY
    } else {
        CONNECT_WAIT
    };
    let (client, found) = RUNTIME.block_on(async {
        let c = if outside {
            MailboxClient::connect_outside(&addrs, &outside::bridges()).await
        } else {
            MailboxClient::connect(&addrs).await
        }
        .map_err(network_error)?;
        let deadline = tokio::time::Instant::now() + wait;
        let mut found = 0;
        let mut grew = tokio::time::Instant::now();
        while tokio::time::Instant::now() < deadline {
            let answering = c.connected_nodes().await.map_err(network_error)?;
            if answering > found {
                found = answering;
                grew = tokio::time::Instant::now();
            }
            if found >= 3 || (found > 0 && grew.elapsed() >= NO_MORE_NODES) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        Ok::<_, CoreError>((c, found))
    })?;
    if found == 0 {
        return Err(network_error("no mailbox node answered"));
    }
    if outside {
        let seen = RUNTIME
            .block_on(client.outside_nodes())
            .map_err(network_error)?;
        let seen: Vec<String> = seen.iter().map(ToString::to_string).collect();
        outside::remember_seen(dir, &seen)?;
        let c = client.clone();
        RUNTIME.spawn(async move { c.introduce().await });
    }
    *NETWORK.lock().map_err(CoreError::storage)? = Some(Network { client, near });
    remember_home(dir)?;
    Ok(found as u32)
}

/// A node of the network, for the map the app draws. It carries no address: the
/// app does not know where a node is, only that it answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NetworkNode {
    /// The end of its peer id, to tell it from others.
    pub name: String,
    /// This device is connected to it now.
    pub connected: bool,
    /// It runs on this computer.
    pub mine: bool,
    /// It is on this device's local network.
    pub near: bool,
}

/// The nodes that answer now. A small network is seen whole; of a large one,
/// some dozens.
pub fn network_nodes() -> Result<Vec<NetworkNode>, CoreError> {
    let (client, near) = match NETWORK.lock().map_err(CoreError::storage)?.as_ref() {
        Some(n) => (n.client.clone(), n.near.clone()),
        None => return Err(ErrorCode::NoNetwork.into()),
    };
    let own = own_peer_id()?;
    let seen = RUNTIME.block_on(client.survey()).map_err(network_error)?;
    let mut nodes: Vec<NetworkNode> = seen
        .into_iter()
        .map(|n| {
            let id = n.peer.to_string();
            NetworkNode {
                name: id[id.len().saturating_sub(4)..].to_uppercase(),
                connected: n.connected,
                mine: own.as_ref() == Some(&id),
                near: near.contains(&id),
            }
        })
        .collect();
    nodes.sort_by_key(|n| (!n.mine, !n.near, !n.connected, n.name.clone()));
    Ok(nodes)
}

/// Whether the app is connected to the network.
#[flutter_rust_bridge::frb(sync)]
pub fn network_ready() -> bool {
    NETWORK.lock().map(|n| n.is_some()).unwrap_or(false)
}

/// The peer id at the end of a node's address.
fn peer_id(addr: &Multiaddr) -> Option<String> {
    let text = addr.to_string();
    text.rsplit_once("/p2p/").map(|(_, id)| id.to_owned())
}

fn others(members: &[Address], me: &Address) -> Vec<String> {
    members
        .iter()
        .filter(|m| *m != me)
        .map(|m| m.to_string())
        .collect()
}

fn device_list(account: &Account, id: &[u8]) -> Result<Vec<String>, CoreError> {
    let mut list: Vec<String> = account
        .conversation_devices(id)
        .map_err(map)?
        .into_iter()
        .map(|(a, fp)| format!("{a}:{}", hex::encode(fp)))
        .collect();
    list.sort();
    Ok(list)
}

/// Adds a notice for each member (other than this account) whose devices changed.
fn note_device_changes(
    account: &Account,
    id: &[u8],
    thread: &mut Thread,
    at: u64,
) -> Result<(), CoreError> {
    let now_list = device_list(account, id)?;
    if !thread.devices.is_empty() && thread.devices != now_list {
        let me = account.address().to_string();
        let owner = |d: &String| d.split(':').next().unwrap_or_default().to_owned();
        let mut changed: Vec<String> = thread
            .devices
            .iter()
            .filter(|d| !now_list.contains(d))
            .chain(now_list.iter().filter(|d| !thread.devices.contains(d)))
            .map(owner)
            .filter(|a| *a != me)
            .collect();
        changed.sort();
        changed.dedup();
        for who in changed {
            // Only members still in the chat; removals have their own notice.
            if thread.members.contains(&who) {
                thread.push(Kind::DevicesChanged, &who, false, "", at);
            }
        }
    }
    thread.devices = now_list;
    Ok(())
}

/// Reads new messages from the network and stores them. Also publishes this
/// phone's keys when they run low, so contacts can keep reaching it.
pub fn sync_chats(dir: String) -> Result<SyncSummary, CoreError> {
    let result = sync(&dir);
    if let Ok(SyncSummary {
        new_messages: n @ 1..,
        ..
    }) = result
    {
        journal::record(ActivityKind::MessagesReceived, n);
    }
    log(&result, ActivityKind::ReceiveFailed);
    result
}

fn sync(dir: &str) -> Result<SyncSummary, CoreError> {
    let _busy = BUSY.lock().map_err(CoreError::storage)?;
    let dir = Path::new(dir);
    let account = Account::open(dir).map_err(map)?;
    let c = client()?;
    let at = now();
    let run = RUNTIME.block_on(account.sync(&c, at)).map_err(map)?;
    // The node may have been opened to the outside since this device connected.
    remember_home(dir)?;
    let me = account.address();
    let mut history = History::load(dir)?;
    let mut summary = SyncSummary {
        new_messages: 0,
        changed: Vec::new(),
    };
    for event in run.events {
        let id = match &event {
            ChatEvent::Joined { conversation, .. }
            | ChatEvent::Message { conversation, .. }
            | ChatEvent::Membership { conversation, .. }
            | ChatEvent::Removed { conversation } => conversation.clone(),
        };
        let key = hex::encode(&id);
        let thread = history.threads.entry(key.clone()).or_default();
        match event {
            ChatEvent::Joined { members, .. } => {
                thread.members = others(&members, &me);
                thread.active = true;
                thread.push(Kind::Started, "", false, "", at);
            }
            ChatEvent::Message { from, body, .. } => {
                let text = String::from_utf8_lossy(&body);
                thread.push(Kind::Text, &from.to_string(), false, &text, at);
                summary.new_messages += 1;
            }
            ChatEvent::Membership { added, removed, .. } => {
                for a in added.iter().filter(|a| **a != me) {
                    thread.members.push(a.to_string());
                    thread.push(Kind::Added, &a.to_string(), false, "", at);
                }
                for r in removed.iter().filter(|r| **r != me) {
                    thread.members.retain(|m| *m != r.to_string());
                    thread.push(Kind::RemovedMembers, &r.to_string(), false, "", at);
                }
            }
            ChatEvent::Removed { .. } => {
                thread.active = false;
                thread.push(Kind::RemovedMe, "", false, "", at);
            }
        }
        if thread.active {
            note_device_changes(&account, &id, thread, at)?;
        }
        if !summary.changed.contains(&key) {
            summary.changed.push(key);
        }
    }
    history.save(dir)?;
    Ok(summary)
}

/// Opens the chat with one contact: the existing one if there is an active
/// chat with only them, otherwise a new one. Returns its id.
pub fn start_chat(dir: String, address: String) -> Result<String, CoreError> {
    let result = open_chat(&dir, &address);
    log(&result, ActivityKind::SendFailed);
    result
}

fn open_chat(dir: &str, address: &str) -> Result<String, CoreError> {
    let contact: Address = address
        .parse()
        .map_err(|_| CoreError::from(ErrorCode::InvalidContact))?;
    let _busy = BUSY.lock().map_err(CoreError::storage)?;
    let dir = Path::new(dir);
    let mut history = History::load(dir)?;
    let target = vec![contact.to_string()];
    if let Some((id, _)) = history
        .threads
        .iter()
        .find(|(_, t)| t.active && t.members == target)
    {
        return Ok(id.clone());
    }
    let account = Account::open(dir).map_err(map)?;
    if contact == account.address() {
        return Err(ErrorCode::OwnAddress.into());
    }
    let c = client()?;
    let at = now();
    let id = RUNTIME
        .block_on(account.start_conversation(&c, &[contact], at))
        .map_err(map)?;
    let key = hex::encode(&id);
    let thread = history.threads.entry(key.clone()).or_default();
    thread.members = target;
    thread.active = true;
    thread.push(Kind::Started, "", true, "", at);
    thread.devices = device_list(&account, &id)?;
    history.save(dir)?;
    Ok(key)
}

fn conversation_id(id: &str) -> Result<Vec<u8>, CoreError> {
    hex::decode(id).map_err(|_| CoreError::from(ErrorCode::UnknownChat))
}

/// Sends a text message. Returns the line as stored.
pub fn send_text(dir: String, conversation: String, text: String) -> Result<ChatLine, CoreError> {
    let result = send(&dir, &conversation, &text);
    if result.is_ok() {
        journal::record(ActivityKind::MessageSent, "");
    }
    log(&result, ActivityKind::SendFailed);
    result
}

fn send(dir: &str, conversation: &str, text: &str) -> Result<ChatLine, CoreError> {
    let text = text.trim().to_owned();
    if text.is_empty() {
        return Err(ErrorCode::EmptyMessage.into());
    }
    let _busy = BUSY.lock().map_err(CoreError::storage)?;
    let dir = Path::new(dir);
    let mut history = History::load(dir)?;
    let thread = history
        .threads
        .get_mut(conversation)
        .filter(|t| t.active)
        .ok_or(CoreError::from(ErrorCode::UnknownChat))?;
    let account = Account::open(dir).map_err(map)?;
    let c = client()?;
    let at = now();
    RUNTIME
        .block_on(account.send_message(&c, &conversation_id(conversation)?, text.as_bytes(), at))
        .map_err(map)?;
    let me = account.address().to_string();
    let line = line(thread.push(Kind::Text, &me, true, &text, at));
    history.save(dir)?;
    Ok(line)
}

fn line(e: &crate::history::Entry) -> ChatLine {
    ChatLine {
        seq: e.seq,
        kind: e.kind.into(),
        from: e.from.clone(),
        outgoing: e.outgoing,
        text: e.text.clone(),
        at: e.at,
    }
}

/// The chats, the most recent first.
pub fn list_chats(dir: String) -> Result<Vec<ChatSummary>, CoreError> {
    let history = History::load(Path::new(&dir))?;
    let mut list: Vec<ChatSummary> = history
        .threads
        .iter()
        .map(|(id, t)| ChatSummary {
            id: id.clone(),
            members: t.members.clone(),
            last: t.entries.last().map(line),
            unread: t.unread(),
            active: t.active,
        })
        .collect();
    list.sort_by_key(|s| std::cmp::Reverse(s.last.as_ref().map(|l| l.at).unwrap_or(0)));
    Ok(list)
}

/// The lines of one chat, oldest first.
pub fn chat_lines(dir: String, conversation: String) -> Result<Vec<ChatLine>, CoreError> {
    let history = History::load(Path::new(&dir))?;
    let thread = history
        .threads
        .get(&conversation)
        .ok_or(CoreError::from(ErrorCode::UnknownChat))?;
    Ok(thread.entries.iter().map(line).collect())
}

/// Marks every line of a chat as seen.
pub fn mark_read(dir: String, conversation: String) -> Result<(), CoreError> {
    let _busy = BUSY.lock().map_err(CoreError::storage)?;
    let dir = Path::new(&dir);
    let mut history = History::load(dir)?;
    if let Some(t) = history.threads.get_mut(&conversation) {
        t.read_upto = t.entries.last().map(|e| e.seq).unwrap_or(0);
        history.save(dir)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::account::create_account;

    #[test]
    fn offline_errors_and_empty_history() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().to_string_lossy().into_owned();
        create_account(d.clone()).unwrap();
        assert_eq!(list_chats(d.clone()).unwrap(), vec![]);
        assert_eq!(
            chat_lines(d.clone(), "00".into()).unwrap_err().code,
            ErrorCode::UnknownChat
        );
        assert_eq!(
            set_network(d.clone(), vec!["not an address".into()], false)
                .unwrap_err()
                .code,
            ErrorCode::InvalidNode
        );
        assert_eq!(
            set_network(d.clone(), vec![], false).unwrap_err().code,
            ErrorCode::NoNetwork
        );
        assert!(!network_ready());
        assert_eq!(
            sync_chats(d.clone()).unwrap_err().code,
            ErrorCode::NoNetwork
        );
        assert_eq!(
            send_text(d.clone(), "00".into(), "  ".into())
                .unwrap_err()
                .code,
            ErrorCode::EmptyMessage
        );
        assert_eq!(
            start_chat(d, "kem1nope".into()).unwrap_err().code,
            ErrorCode::InvalidContact
        );
    }

    #[test]
    fn unread_counts_and_trimming() {
        let mut t = Thread::default();
        t.push(Kind::Started, "", true, "", 1);
        t.push(Kind::Text, "kem1a", false, "hi", 2);
        t.push(Kind::Text, "kem1a", false, "there", 3);
        assert_eq!(t.unread(), 2);
        t.push(Kind::Text, "kem1me", true, "hello", 4);
        assert_eq!(t.unread(), 0, "replying marks earlier lines as seen");
        for i in 0..crate::history::MAX_MESSAGES {
            t.push(Kind::Text, "kem1a", false, "x", 10 + i as u64);
        }
        assert_eq!(t.entries.len(), crate::history::MAX_MESSAGES);
        assert_eq!(t.next_seq(), 5 + crate::history::MAX_MESSAGES as u64);
    }
}
