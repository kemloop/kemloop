//! Chats: conversations with contacts over the mailbox network.
//!
//! The app connects once to the network ([`set_network`]), then calls
//! [`sync_chats`] when it opens and every few seconds while it is on screen.
//! Writing a message ([`queue_text`]) only stores it, so it shows at once;
//! [`send_next`] sends what is stored, and the acknowledgements owed for what
//! was received (ADR 0018).
//! Messages are kept in `history.json` (see `history.rs`); the keys and MLS
//! state are kept by the core in `conversations.klcs`.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use client_core::{
    message_id, Account, AccountError, AckStatus, Change, ChatEvent, FileError, MailboxClient,
    MessageId, Multiaddr, Received, SharedFile, MAX_ACKS,
};
use pq_crypto::Address;
use serde::{Deserialize, Serialize};

use crate::api::contacts::{CoreError, ErrorCode};
use crate::api::node::own_peer_id;
use crate::contacts::{now, Book, StoredContact};
use crate::files::{self, StoredFile};
use crate::history::{Entry, History, Kind, Opening, Thread};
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
/// One operation on the network or the keys at a time. It can take seconds.
static BUSY: Mutex<()> = Mutex::new(());
/// One [`send_next`] at a time. Taken before [`BUSY`], which it leaves free while
/// a message travels: a large file takes long, and others must keep arriving.
static SENDING: Mutex<()> = Mutex::new(());
/// Held while `history.json` is read, changed and saved, and never while waiting
/// for the network: the screen must be able to add a message at any time.
/// Taken after [`BUSY`] when both are needed.
static HISTORY: Mutex<()> = Mutex::new(());
/// Chats (account folder and id) whose acknowledgements could not be sent, and
/// until when to leave them.
static RESTING: Mutex<BTreeMap<(String, String), u64>> = Mutex::new(BTreeMap::new());
/// How long [`send_next`] keeps trying a message before showing it as not sent.
const GIVE_UP: u64 = 60;
/// The quality of the photos that are sent, of 100.
const PHOTO_QUALITY: u8 = 82;
/// How long the acknowledgements of a chat wait after failing.
const ACK_REST: u64 = 60;
/// How long until a contact without keys published is told again that this
/// account was recovered.
const GREET_REST: u64 = 600;
/// Start of the id of a chat that only exists on this device, because its first
/// message has not been sent; the contact's address follows.
const NOT_STARTED: &str = "to:";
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
    /// A message: text, or what [`ChatLine::file`] says.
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
    /// The other person uses their account on a new device (`from` is who):
    /// check it was them.
    Renewed,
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
            Kind::Renewed => Self::Renewed,
        }
    }
}

/// How far a sent message got.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineState {
    /// On this device, waiting to be sent or being sent.
    Queued,
    /// It could not be sent: the user can try again.
    Failed,
    /// It could not be sent because the contact has no keys published: they
    /// have not opened the app yet, or not for long.
    Unreachable,
    /// On the network, waiting for the contact.
    Sent,
    /// It was on the network for as long as nodes keep it, and the contact did
    /// not say that it arrived. Only shown: the history says [`Self::Sent`].
    Expired,
    /// On the contact's device.
    Delivered,
    /// Seen by the contact.
    Read,
}

/// What a [`send_next`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendStep {
    /// There was nothing to send.
    Idle,
    /// A message was sent. There may be more.
    Sent,
    /// A message is now shown as not sent. There may be others to send.
    Failed,
    /// Something was sent that changes nothing on screen. There may be more.
    Quiet,
    /// The network does not answer: try again later.
    Waiting,
}

/// What a [`ChatFile`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// A JPEG image.
    Photo,
    /// Any file.
    File,
    /// A voice message.
    Voice,
}

/// A photo, file or voice message, already on this device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatFile {
    /// What it is.
    pub kind: FileKind,
    /// The name of a file, safe to show; empty for the rest.
    pub name: String,
    /// Its bytes.
    pub size: u64,
    /// Where its bytes are. The name there is not the one to show.
    pub path: String,
    /// Of a photo, in pixels.
    pub width: u32,
    /// Of a photo, in pixels.
    pub height: u32,
    /// Of a voice message.
    pub duration_ms: u32,
    /// Of a voice message, how loud it is along its length.
    pub levels: Vec<u8>,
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
    /// The photo, file or voice message that it is, instead of a text.
    pub file: Option<ChatFile>,
    /// Unix seconds.
    pub at: u64,
    /// How far a sent text got; `None` for anything else. Of one that was edited
    /// or deleted, how far that change got.
    pub state: Option<LineState>,
    /// Its author changed the text after sending it.
    pub edited: bool,
    /// Its author deleted it; `text` is empty.
    pub deleted: bool,
    /// The user can delete it and, if it is a text, edit it.
    pub can_change: bool,
}

/// A chat in the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatSummary {
    /// The conversation id (hex), or a provisional one until the first message
    /// is sent.
    pub id: String,
    /// The other members' addresses.
    pub members: Vec<String>,
    /// The last line, if any.
    pub last: Option<ChatLine>,
    /// Lines not seen yet; none if it is blocked.
    pub unread: u32,
    /// Whether this account is still a member.
    pub active: bool,
    /// It is with someone the user blocked: the list does not show it.
    pub blocked: bool,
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

fn device_list(devices: Vec<(Address, [u8; 32])>) -> Vec<String> {
    let mut list: Vec<String> = devices
        .into_iter()
        .map(|(a, fp)| format!("{a}:{}", hex::encode(fp)))
        .collect();
    list.sort();
    list
}

/// Adds a notice for each member (other than this account) whose devices changed.
fn note_device_changes(
    devices: Vec<(Address, [u8; 32])>,
    me: &Address,
    thread: &mut Thread,
    at: u64,
) {
    let now_list = device_list(devices);
    if !thread.devices.is_empty() && thread.devices != now_list {
        let me = me.to_string();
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
}

/// Reads new messages from the network and stores them. Also publishes this
/// phone's keys when they run low, so contacts can keep reaching it.
pub fn sync_chats(dir: String) -> Result<SyncSummary, CoreError> {
    sync_as(&dir, false)
}

/// The same while the app is not in use (ADR 0019).
pub(crate) fn sync_in_background(dir: &str) -> Result<SyncSummary, CoreError> {
    sync_as(dir, true)
}

fn sync_as(dir: &str, background: bool) -> Result<SyncSummary, CoreError> {
    let result = sync(dir, background);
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

fn sync(dir: &str, background: bool) -> Result<SyncSummary, CoreError> {
    let _busy = BUSY.lock().map_err(CoreError::storage)?;
    let dir = Path::new(dir);
    let account = Account::open(dir).map_err(map)?;
    let c = client()?;
    let at = now();
    let mut run = RUNTIME
        .block_on(account.receive(&c, at, background))
        .map_err(map)?;
    let summary = store(dir, &account.address(), &mut run, at)?;
    // Only now that the messages are stored may the core forget them.
    RUNTIME
        .block_on(account.received(&c, run, at))
        .map_err(map)?;
    // The node may have been opened to the outside since this device connected.
    remember_home(dir)?;
    Ok(summary)
}

/// Stores in the history what arrived.
fn store(dir: &Path, me: &Address, run: &mut Received, at: u64) -> Result<SyncSummary, CoreError> {
    let me = *me;
    let _history = HISTORY.lock().map_err(CoreError::storage)?;
    let mut history = History::load(dir)?;
    let book = Book::load(dir)?;
    let mut summary = SyncSummary {
        new_messages: 0,
        changed: Vec::new(),
    };
    let mut sweep = false;
    let events = std::mem::take(&mut run.events);
    if events.is_empty() {
        return Ok(summary);
    }
    let packets: Vec<String> = events.iter().map(|(p, _)| hex::encode(p)).collect();
    for ((_, event), packet) in events.into_iter().zip(&packets) {
        if history.stored.contains(packet) {
            continue;
        }
        let id = match &event {
            ChatEvent::Joined { conversation, .. }
            | ChatEvent::Message { conversation, .. }
            | ChatEvent::File { conversation, .. }
            | ChatEvent::Acks { conversation, .. }
            | ChatEvent::Changed { conversation, .. }
            | ChatEvent::Membership { conversation, .. }
            | ChatEvent::Removed { conversation } => conversation.clone(),
        };
        let group = hex::encode(&id);
        // Who starts a chat again goes on in the one they had.
        let again = match &event {
            ChatEvent::Joined { members, .. } => match others(members, &me).as_slice() {
                [who] => chat_with(&history, who).filter(|c| !c.starts_with(NOT_STARTED)),
                _ => None,
            },
            _ => None,
        };
        let key = history.chat_of(&group).cloned().or(again.clone());
        let key = key.unwrap_or_else(|| group.clone());
        let thread = history.threads.entry(key.clone()).or_default();
        if thread.group(&key) != group && again.is_none() {
            // The conversation was replaced: only its messages still matter.
            if matches!(
                event,
                ChatEvent::Membership { .. } | ChatEvent::Removed { .. }
            ) {
                continue;
            }
        }
        match event {
            ChatEvent::Joined { .. } if again.is_some() => {
                let who = thread.members[0].clone();
                thread.continue_in(&group, &who, at);
            }
            ChatEvent::Joined { members, .. } => {
                thread.members = others(&members, &me);
                thread.active = true;
                thread.push(Kind::Started, "", false, "", at);
            }
            // Opened, because the keys of the chat move on, and discarded.
            ChatEvent::Message { from, .. }
            | ChatEvent::File { from, .. }
            | ChatEvent::Changed { from, .. }
                if book.blocks(&from.to_string()) => {}
            ChatEvent::Message { from, body, id, .. } => {
                thread.opening = None;
                let (from, id) = (from.to_string(), hex::encode(id));
                if thread.superseded(&from, &id) {
                    continue;
                }
                let text = String::from_utf8_lossy(&body);
                thread.push(Kind::Text, &from, false, &text, at).id = Some(id);
                summary.new_messages += 1;
            }
            ChatEvent::File { from, file, id, .. } => {
                thread.opening = None;
                let (from, id) = (from.to_string(), hex::encode(id));
                if thread.superseded(&from, &id) {
                    continue;
                }
                let stored = StoredFile::write(dir, &id, &file)?;
                let entry = thread.push(Kind::Text, &from, false, "", at);
                entry.id = Some(id);
                entry.file = Some(stored);
                summary.new_messages += 1;
                sweep = true;
            }
            ChatEvent::Changed {
                from, change, id, ..
            } => {
                thread.opening = None;
                if thread.change_received(&from.to_string(), &change, &hex::encode(id), at) {
                    summary.new_messages += 1;
                }
                sweep = true;
            }
            ChatEvent::Acks { from, acks, .. } => {
                // Only the other person can say that they have a message.
                if from == me {
                    continue;
                }
                thread.opening = None;
                if !apply_acks(thread, &acks) {
                    continue;
                }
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
        if thread.active && thread.group(&key) == group {
            // None if a later event of this run ended the conversation. It must
            // not fail: the same events would come back every time.
            if let Ok(devices) = run.conversation_devices(&id) {
                note_device_changes(devices, &me, thread, at);
            }
        }
        if !with_blocked(thread, &book) && !summary.changed.contains(&key) {
            summary.changed.push(key);
        }
    }
    history.stored = packets;
    history.save(dir)?;
    if sweep {
        files::sweep(dir, &history);
    }
    Ok(summary)
}

/// A chat with someone the user blocked.
fn with_blocked(thread: &Thread, book: &Book) -> bool {
    matches!(thread.members.as_slice(), [who] if book.blocks(who))
}

/// Marks the messages that `acks` name. Returns whether anything changed.
fn apply_acks(thread: &mut Thread, acks: &[(MessageId, AckStatus)]) -> bool {
    let mut changed = false;
    for (id, status) in acks {
        let id = hex::encode(id);
        let state = match status {
            AckStatus::Delivered => LineState::Delivered,
            AckStatus::Read => LineState::Read,
        };
        for e in thread.entries.iter_mut().rev() {
            if e.outgoing && e.id.as_ref() == Some(&id) {
                changed |= e.advance(state);
                break;
            }
        }
    }
    changed
}

fn conversation_id(id: &str) -> Result<Vec<u8>, CoreError> {
    hex::decode(id).map_err(|_| CoreError::from(ErrorCode::UnknownChat))
}

/// The active chat with only `address`, if there is one.
fn chat_with(history: &History, address: &str) -> Option<String> {
    let only = |t: &Thread| t.active && t.members.len() == 1 && t.members[0] == address;
    let mut found = history.threads.iter().filter(|(_, t)| only(t));
    // One that has started comes first.
    found
        .clone()
        .find(|(id, _)| !id.starts_with(NOT_STARTED))
        .or_else(|| found.next())
        .map(|(id, _)| id.clone())
}

/// Stores a text message for the contact with `address`, to be sent by
/// [`send_next`]. It goes to `conversation` if that chat is open, otherwise to
/// the chat with that contact, which starts when the message is sent. Returns
/// the id of the chat. Does not use the network.
pub fn queue_text(
    dir: String,
    address: String,
    conversation: Option<String>,
    text: String,
) -> Result<String, CoreError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(ErrorCode::EmptyMessage.into());
    }
    queue(&dir, &address, conversation, text, None)
}

/// Like [`queue_text`], for a photo: `pixels` are its `width` × `height` pixels,
/// in RGBA without transparency. Only the image leaves the device, in a new
/// JPEG file, so nothing that the camera noted in the original goes with it.
pub fn queue_photo(
    dir: String,
    address: String,
    conversation: Option<String>,
    pixels: Vec<u8>,
    width: u16,
    height: u16,
) -> Result<String, CoreError> {
    if pixels.len() != usize::from(width) * usize::from(height) * 4 {
        return Err(CoreError::storage("wrong number of pixels"));
    }
    let mut jpeg = Vec::new();
    jpeg_encoder::Encoder::new(&mut jpeg, PHOTO_QUALITY)
        .encode(&pixels, width, height, jpeg_encoder::ColorType::Rgba)
        .map_err(CoreError::storage)?;
    let photo = SharedFile::photo(jpeg).map_err(unusable)?;
    queue(&dir, &address, conversation, "", Some(&photo))
}

/// Like [`queue_text`], for a file, which is sent as it is.
pub fn queue_file(
    dir: String,
    address: String,
    conversation: Option<String>,
    name: String,
    data: Vec<u8>,
) -> Result<String, CoreError> {
    let file = SharedFile::file(&name, data).map_err(unusable)?;
    queue(&dir, &address, conversation, "", Some(&file))
}

/// Like [`queue_text`], for a voice message, with at most 64 `levels` to draw it.
pub fn queue_voice(
    dir: String,
    address: String,
    conversation: Option<String>,
    data: Vec<u8>,
    duration_ms: u32,
    levels: Vec<u8>,
) -> Result<String, CoreError> {
    let voice = SharedFile::voice(duration_ms, levels, data).map_err(unusable)?;
    queue(&dir, &address, conversation, "", Some(&voice))
}

fn unusable(e: FileError) -> CoreError {
    match e {
        FileError::Empty => ErrorCode::EmptyMessage.into(),
        FileError::TooLarge => ErrorCode::FileTooLarge.into(),
        other => CoreError::storage(other),
    }
}

fn queue(
    dir: &str,
    address: &str,
    conversation: Option<String>,
    text: &str,
    file: Option<&SharedFile>,
) -> Result<String, CoreError> {
    let contact: Address = address
        .parse()
        .map_err(|_| CoreError::from(ErrorCode::InvalidContact))?;
    let dir = Path::new(dir);
    let me = Account::open(dir).map_err(map)?.address();
    if contact == me {
        return Err(ErrorCode::OwnAddress.into());
    }
    let contact = contact.to_string();
    if Book::load(dir)?.blocks(&contact) {
        return Err(ErrorCode::Blocked.into());
    }
    let _history = HISTORY.lock().map_err(CoreError::storage)?;
    let mut history = History::load(dir)?;
    let file = match file {
        Some(f) => {
            let mut name = [0u8; 16];
            getrandom::fill(&mut name).map_err(CoreError::storage)?;
            Some(StoredFile::write(dir, &hex::encode(name), f)?)
        }
        None => None,
    };
    let id = conversation
        .filter(|id| history.threads.get(id).is_some_and(|t| t.active))
        .or_else(|| chat_with(&history, &contact))
        .unwrap_or_else(|| format!("{NOT_STARTED}{contact}"));
    let thread = history.threads.entry(id.clone()).or_insert_with(|| Thread {
        members: vec![contact],
        active: true,
        ..Thread::default()
    });
    let at = now();
    // Messages leave in the order they were written: those that failed before
    // this one are tried again with it.
    requeue(thread, at);
    let entry = thread.push(Kind::Text, &me.to_string(), true, text, at);
    entry.state = Some(LineState::Queued);
    entry.queued = Some(at);
    entry.file = file;
    history.save(dir)?;
    Ok(id)
}

/// Changes the text of a message that the user sent, also for the other person.
/// [`send_next`] tells them. Does not use the network.
pub fn edit_message(
    dir: String,
    conversation: String,
    seq: u64,
    text: String,
) -> Result<(), CoreError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(ErrorCode::EmptyMessage.into());
    }
    change_message(Path::new(&dir), &conversation, seq, Some(text))
}

/// Deletes a message that the user sent, also for the other person, as
/// [`edit_message`] does. One that never left this device just goes away.
pub fn delete_message(dir: String, conversation: String, seq: u64) -> Result<(), CoreError> {
    change_message(Path::new(&dir), &conversation, seq, None)
}

fn change_message(dir: &Path, chat: &str, seq: u64, text: Option<&str>) -> Result<(), CoreError> {
    change(dir, |history| {
        let thread = thread_mut(history, chat)?;
        let at = now();
        if !thread.active || !thread.change_own(seq, text, at) {
            return Err(ErrorCode::UnknownChat.into());
        }
        if text.is_some() {
            // As when writing: what failed before goes out with it, in order.
            requeue(thread, at);
        }
        if thread.entries.is_empty() && chat.starts_with(NOT_STARTED) && !thread.greet {
            history.threads.remove(chat);
        }
        files::sweep(dir, history);
        Ok(())
    })
}

fn requeue(thread: &mut Thread, at: u64) {
    for e in thread.entries.iter_mut().filter(|e| e.unsent()) {
        if e.state != Some(LineState::Queued) {
            e.state = Some(LineState::Queued);
            e.queued = Some(at);
        }
    }
}

/// Queues again the messages that were not sent, of one chat or of all.
pub fn retry_unsent(dir: String, conversation: Option<String>) -> Result<(), CoreError> {
    let dir = Path::new(&dir);
    let _history = HISTORY.lock().map_err(CoreError::storage)?;
    let mut history = History::load(dir)?;
    let at = now();
    for (id, thread) in &mut history.threads {
        if thread.active && conversation.as_ref().is_none_or(|c| c == id) {
            requeue(thread, at);
        }
    }
    history.save(dir)
}

/// Queues again the messages of a chat that the network no longer keeps and
/// that the contact did not say they received. If they did, they get them twice.
pub fn send_again(dir: String, conversation: String) -> Result<(), CoreError> {
    change(Path::new(&dir), |history| {
        let thread = thread_mut(history, &conversation)?;
        if !thread.active {
            return Err(ErrorCode::UnknownChat.into());
        }
        let at = now();
        for e in thread.entries.iter_mut().filter(|e| e.expired(at)) {
            e.state = Some(LineState::Queued);
            e.queued = Some(at);
            e.sent = None;
        }
        Ok(())
    })
}

/// One thing to send.
enum Job {
    /// Create the chat with a contact, whose messages wait under a provisional id.
    Start { waiting: String, contact: Address },
    /// Tell the contact that the chat exists.
    Welcome {
        chat: String,
        group: String,
        frame: Vec<u8>,
    },
    /// Send the message `seq`, already encrypted if there is a frame.
    Text {
        chat: String,
        group: String,
        seq: u64,
        text: String,
        /// What goes instead of the text.
        file: Option<StoredFile>,
        /// How many times it was changed, and what to send if it was.
        revision: u32,
        change: Option<Change>,
        frame: Option<Vec<u8>>,
    },
    /// Tell the contact what arrived and what was read.
    Acks {
        chat: String,
        group: String,
        acks: Vec<(MessageId, AckStatus)>,
    },
}

impl Job {
    fn chat(&self) -> &str {
        match self {
            Self::Start { waiting, .. } => waiting,
            Self::Welcome { chat, .. } | Self::Text { chat, .. } | Self::Acks { chat, .. } => chat,
        }
    }
}

/// What tells the others how `entry`, which they know as `target`, is now.
fn change_of(entry: &Entry, target: &str) -> Result<Change, CoreError> {
    Ok(Change {
        target: unhex(target)?
            .try_into()
            .map_err(|_| CoreError::storage("a message id of another length"))?,
        revision: entry.revision,
        text: (!entry.deleted).then(|| entry.text.clone()),
    })
}

fn unhex(text: &str) -> Result<Vec<u8>, CoreError> {
    hex::decode(text).map_err(CoreError::storage)
}

/// The user wrote in this chat, or added the other person.
fn known(thread: &Thread, contacts: &[StoredContact]) -> bool {
    let wrote = |e: &Entry| e.outgoing && e.kind == Kind::Text;
    thread.entries.iter().any(wrote) || contacts.iter().any(|c| thread.members.contains(&c.address))
}

fn start(waiting: &str, contact: &str) -> Result<Job, CoreError> {
    Ok(Job::Start {
        waiting: waiting.to_owned(),
        contact: contact
            .parse()
            .map_err(|_| CoreError::from(ErrorCode::InvalidContact))?,
    })
}

fn welcome(chat: &str, thread: &Thread, frame: &str) -> Result<Job, CoreError> {
    Ok(Job::Welcome {
        chat: chat.to_owned(),
        group: thread.group(chat).to_owned(),
        frame: unhex(frame)?,
    })
}

/// The oldest message waiting or, if there is none, a chat to start again after
/// a recovery, or acknowledgements.
fn next_job(dir: &Path, history: &History) -> Result<Option<Job>, CoreError> {
    let book = Book::load(dir)?;
    let open = |t: &Thread| t.active && !with_blocked(t, &book);
    let waiting = history
        .threads
        .iter()
        .filter(|(_, t)| open(t))
        .filter_map(|(id, t)| {
            let e = t
                .entries
                .iter()
                .find(|e| e.outgoing && e.state == Some(LineState::Queued))?;
            Some((id, t, e))
        })
        .min_by_key(|(_, _, e)| e.at);
    if let Some((id, thread, entry)) = waiting {
        if let Some(address) = id.strip_prefix(NOT_STARTED) {
            return start(id, address).map(Some);
        }
        if let Some(frame) = &thread.welcome {
            return welcome(id, thread, frame).map(Some);
        }
        if let Some(frame) = thread.opening_expired(now()) {
            return welcome(id, thread, frame).map(Some);
        }
        return Ok(Some(Job::Text {
            chat: id.clone(),
            group: thread.group(id).to_owned(),
            seq: entry.seq,
            text: entry.text.clone(),
            file: entry.file.clone(),
            revision: entry.revision,
            change: entry
                .target
                .as_deref()
                .map(|t| change_of(entry, t))
                .transpose()?,
            // That of a file is next to it. Without an id, it is of a
            // conversation that ended.
            frame: match &entry.file {
                Some(f) => entry.id.as_ref().and_then(|_| f.frame(dir)),
                None => entry.frame.as_deref().map(unhex).transpose()?,
            },
        }));
    }
    let resting = RESTING.lock().map_err(CoreError::storage)?;
    let rests = |id: &str| {
        let key = (dir.to_string_lossy().into_owned(), id.to_owned());
        resting.get(&key).is_some_and(|until| now() < *until)
    };
    for (id, thread) in &history.threads {
        if !open(thread) || !thread.greet || rests(id) {
            continue;
        }
        if let Some(address) = id.strip_prefix(NOT_STARTED) {
            return start(id, address).map(Some);
        }
        if let Some(frame) = &thread.welcome {
            return welcome(id, thread, frame).map(Some);
        }
    }
    for (id, thread) in &history.threads {
        // A stranger learns nothing, not even that this account is in use,
        // until the user writes back or adds them. And a message that could not
        // be sent goes first: MLS drops one that comes long after later ones.
        if !open(thread)
            || !known(thread, &book.contacts)
            || thread.entries.iter().any(|e| e.unsent())
            || rests(id)
        {
            continue;
        }
        let acks = owed(thread);
        if !acks.is_empty() {
            return Ok(Some(Job::Acks {
                chat: id.clone(),
                group: thread.group(id).to_owned(),
                acks,
            }));
        }
    }
    Ok(None)
}

/// The acknowledgements not sent yet for what this chat received.
fn owed(thread: &Thread) -> Vec<(MessageId, AckStatus)> {
    thread
        .entries
        .iter()
        .filter(|e| !e.outgoing)
        .filter_map(|e| {
            let (state, status) = if e.seq <= thread.read_upto && !e.unseen {
                (LineState::Read, AckStatus::Read)
            } else {
                (LineState::Delivered, AckStatus::Delivered)
            };
            let id = hex::decode(e.id.as_ref()?).ok()?.try_into().ok()?;
            (e.state < Some(state)).then_some((id, status))
        })
        .take(MAX_ACKS)
        .collect()
}

/// Reads the history, changes it and saves it.
fn change<T>(
    dir: &Path,
    f: impl FnOnce(&mut History) -> Result<T, CoreError>,
) -> Result<T, CoreError> {
    let _history = HISTORY.lock().map_err(CoreError::storage)?;
    let mut history = History::load(dir)?;
    let out = f(&mut history)?;
    history.save(dir)?;
    Ok(out)
}

fn thread_mut<'a>(history: &'a mut History, chat: &str) -> Result<&'a mut Thread, CoreError> {
    history
        .threads
        .get_mut(chat)
        .ok_or_else(|| ErrorCode::UnknownChat.into())
}

/// Sends the next thing that waits: a message, or acknowledgements. Call it
/// again until it returns [`SendStep::Idle`] or [`SendStep::Waiting`].
///
/// A message that fails is tried again by later calls, during a minute; then,
/// or at once if trying again cannot help, it is marked as not sent.
pub fn send_next(dir: String) -> Result<SendStep, CoreError> {
    let _sending = SENDING.lock().map_err(CoreError::storage)?;
    let busy = BUSY.lock().map_err(CoreError::storage)?;
    let path = Path::new(&dir);
    let job = {
        let _history = HISTORY.lock().map_err(CoreError::storage)?;
        next_job(path, &History::load(path)?)?
    };
    let Some(job) = job else {
        return Ok(SendStep::Idle);
    };
    let result = run(path, &job, busy);
    match &result {
        // Being offline is not a failure of its own: the connection logs it.
        Err(e) if e.code == ErrorCode::NoNetwork => {}
        _ => log(&result, ActivityKind::SendFailed),
    }
    match (result, &job) {
        (Ok(()), Job::Text { .. }) => {
            journal::record(ActivityKind::MessageSent, "");
            Ok(SendStep::Sent)
        }
        (Ok(()), _) => Ok(SendStep::Quiet),
        (Err(e), Job::Acks { chat, .. }) => rest(&dir, chat, ACK_REST, &e),
        (Err(e), job) => {
            let chat = job.chat();
            let waits = change(path, |h| {
                let entries = &thread_mut(h, chat)?.entries;
                Ok(entries.iter().any(|e| e.state == Some(LineState::Queued)))
            })?;
            if waits {
                give_up(path, chat, &e)
            } else {
                // Nothing that the user wrote: it is tried again later.
                rest(&dir, chat, GREET_REST, &e)
            }
        }
    }
}

/// Leaves a chat alone for some seconds, after failing to send something that
/// the user does not see.
fn rest(dir: &str, chat: &str, seconds: u64, e: &CoreError) -> Result<SendStep, CoreError> {
    let key = (dir.to_owned(), chat.to_owned());
    let mut resting = RESTING.lock().map_err(CoreError::storage)?;
    let offline = matches!(e.code, ErrorCode::Network | ErrorCode::NoNetwork);
    resting.insert(key, now() + if offline { ACK_REST } else { seconds });
    Ok(if offline {
        SendStep::Waiting
    } else {
        SendStep::Quiet
    })
}

/// After a failure: keeps the messages of `chat` waiting, or marks them all as
/// not sent, so that a later one never goes before an earlier one.
fn give_up(dir: &Path, chat: &str, e: &CoreError) -> Result<SendStep, CoreError> {
    let at = now();
    change(dir, |history| {
        let thread = thread_mut(history, chat)?;
        let state = match e.code {
            ErrorCode::Unreachable => LineState::Unreachable,
            _ => LineState::Failed,
        };
        let mut waiting = thread
            .entries
            .iter_mut()
            .filter(|e| e.state == Some(LineState::Queued))
            .peekable();
        let since = waiting.peek().and_then(|e| e.queued).unwrap_or(0);
        let may_recover = matches!(e.code, ErrorCode::Network | ErrorCode::NoNetwork);
        if may_recover && at.saturating_sub(since) < GIVE_UP {
            return Ok(SendStep::Waiting);
        }
        for e in waiting {
            e.state = Some(state);
        }
        Ok(SendStep::Failed)
    })
}

/// Does `job`. `busy` is the lock of [`BUSY`].
fn run(dir: &Path, job: &Job, busy: MutexGuard<'_, ()>) -> Result<(), CoreError> {
    let c = client()?;
    let account = Account::open(dir).map_err(map)?;
    let send = |chat: &str, frame: &[u8], at: u64| {
        let id = conversation_id(chat)?;
        RUNTIME
            .block_on(account.send_frame(&c, &id, frame, at))
            .map_err(map)
    };
    match job {
        Job::Start { waiting, contact } => {
            // The contact may have started a chat meanwhile.
            let started = change(dir, |history| {
                let found = chat_with(history, &contact.to_string());
                let Some(id) = found.filter(|id| id != waiting) else {
                    return Ok(false);
                };
                if let Some(old) = history.threads.remove(waiting) {
                    thread_mut(history, &id)?.absorb(old);
                }
                Ok(true)
            })?;
            if started {
                return Ok(());
            }
            let at = now();
            let (id, welcome) = RUNTIME
                .block_on(account.create_conversation(&c, &[*contact], at))
                .map_err(map)?;
            let mut thread = Thread {
                members: vec![contact.to_string()],
                devices: device_list(account.conversation_devices(&id).map_err(map)?),
                active: true,
                welcome: Some(hex::encode(welcome)),
                ..Thread::default()
            };
            thread.push(Kind::Started, "", true, "", at);
            change(dir, |history| {
                if let Some(old) = history.threads.remove(waiting) {
                    thread.greet = old.greet;
                    thread.absorb(old);
                }
                history.threads.insert(hex::encode(&id), thread);
                Ok(())
            })
        }
        Job::Welcome { chat, group, frame } => {
            let at = change(dir, |h| Ok(h.stamp(now())))?;
            send(group, frame, at)?;
            change(dir, |h| {
                let thread = thread_mut(h, chat)?;
                thread.welcome = None;
                thread.opening = Some(Opening {
                    frame: hex::encode(frame),
                    sent: at,
                });
                thread.greet = false;
                Ok(())
            })
        }
        Job::Text {
            chat,
            group,
            seq,
            text,
            file,
            revision,
            change: changed,
            frame,
        } => {
            let id = conversation_id(group)?;
            let current = match frame {
                Some(f) => account.frame_is_current(&id, f).map_err(map)?,
                None => false,
            };
            let frame = match frame {
                Some(f) if current => f.clone(),
                _ => match (changed, file) {
                    (Some(c), _) => account.encrypt_change(&id, c).map_err(map)?,
                    (None, Some(f)) => {
                        let frame = account.encrypt_file(&id, &f.read(dir)?).map_err(map)?;
                        f.keep_frame(dir, &frame)?;
                        frame
                    }
                    (None, None) => account.encrypt_message(&id, text.as_bytes()).map_err(map)?,
                },
            };
            let sent_id = hex::encode(message_id(&frame));
            // Saved before sending: the next try, even after closing the app,
            // sends this same frame.
            let at = change(dir, |h| {
                let entries = &mut thread_mut(h, chat)?.entries;
                let Some(e) = entries.iter_mut().find(|e| {
                    e.seq == *seq && e.unsent() && e.revision == *revision && e.text == *text
                }) else {
                    // The user changed or deleted it meanwhile.
                    return Ok(None);
                };
                e.id = Some(sent_id.clone());
                e.frame = file.is_none().then(|| hex::encode(&frame));
                Ok(Some(h.stamp(now())))
            })?;
            let Some(at) = at else { return Ok(()) };
            // From here on only the network is used: others can go ahead.
            drop(busy);
            send(group, &frame, at)?;
            change(dir, |h| {
                let entries = &mut thread_mut(h, chat)?.entries;
                // Another id if it changed while it was being sent, or if the
                // other person started the chat again and cannot open this one:
                // that goes next.
                let this = |e: &&mut Entry| e.seq == *seq && e.id.as_ref() == Some(&sent_id);
                if let Some(e) = entries.iter_mut().find(this) {
                    if e.advance(LineState::Sent) {
                        e.sent = Some(at);
                    }
                }
                if file.is_some() {
                    files::sweep(dir, h);
                }
                Ok(())
            })
        }
        Job::Acks { chat, group, acks } => {
            let id = conversation_id(group)?;
            let frame = account.encrypt_acks(&id, acks).map_err(map)?;
            let at = change(dir, |h| Ok(h.stamp(now())))?;
            send(group, &frame, at)?;
            change(dir, |h| {
                let thread = thread_mut(h, chat)?;
                for (id, status) in acks {
                    let id = hex::encode(id);
                    let state = match status {
                        AckStatus::Delivered => LineState::Delivered,
                        AckStatus::Read => LineState::Read,
                    };
                    for e in thread.entries.iter_mut() {
                        if !e.outgoing && e.id.as_ref() == Some(&id) {
                            e.advance(state);
                        }
                    }
                }
                Ok(())
            })
        }
    }
}

fn line(dir: &Path, e: &Entry) -> ChatLine {
    ChatLine {
        seq: e.seq,
        kind: e.kind.into(),
        from: e.from.clone(),
        outgoing: e.outgoing,
        text: e.text.clone(),
        file: e.file.as_ref().map(|f| f.shown(dir)),
        at: e.at,
        // Messages from versions without states were sent before being stored.
        state: (e.outgoing && e.kind == Kind::Text).then(|| match e.state {
            _ if e.expired(now()) => LineState::Expired,
            state => state.unwrap_or(LineState::Sent),
        }),
        edited: e.target.is_some() && !e.deleted,
        deleted: e.deleted,
        can_change: e.can_change(),
    }
}

/// The chats, the most recent first.
pub fn list_chats(dir: String) -> Result<Vec<ChatSummary>, CoreError> {
    let _history = HISTORY.lock().map_err(CoreError::storage)?;
    let dir = Path::new(&dir);
    let history = History::load(dir)?;
    let book = Book::load(dir)?;
    let mut list: Vec<ChatSummary> = history
        .threads
        .iter()
        .map(|(id, t)| {
            let blocked = with_blocked(t, &book);
            ChatSummary {
                id: id.clone(),
                members: t.members.clone(),
                last: t.entries.last().map(|e| line(dir, e)),
                unread: if blocked { 0 } else { t.unread() },
                active: t.active,
                blocked,
            }
        })
        .collect();
    list.sort_by_key(|s| std::cmp::Reverse(s.last.as_ref().map(|l| l.at).unwrap_or(0)));
    Ok(list)
}

/// The people with an open chat, for a backup: those the user wrote to or added,
/// and did not block. A stranger is not told that the account is on a new device.
pub(crate) fn people(dir: &Path) -> Result<Vec<String>, CoreError> {
    let book = Book::load(dir)?;
    let _history = HISTORY.lock().map_err(CoreError::storage)?;
    let history = History::load(dir)?;
    let mut people: Vec<String> = history
        .threads
        .iter()
        .filter(|(id, t)| t.active && t.members.len() == 1 && !id.starts_with(NOT_STARTED))
        .filter(|(_, t)| known(t, &book.contacts) && !with_blocked(t, &book))
        .map(|(_, t)| t.members[0].clone())
        .collect();
    people.sort();
    people.dedup();
    Ok(people)
}

/// After a recovery: a chat with each of `people`, who will be told.
pub(crate) fn start_again(dir: &Path, people: &[String]) -> Result<(), CoreError> {
    change(dir, |history| {
        for who in people {
            let chat = Thread {
                members: vec![who.clone()],
                active: true,
                greet: true,
                ..Thread::default()
            };
            history.threads.insert(format!("{NOT_STARTED}{who}"), chat);
        }
        Ok(())
    })
}

/// The lines of one chat, oldest first.
pub fn chat_lines(dir: String, conversation: String) -> Result<Vec<ChatLine>, CoreError> {
    let _history = HISTORY.lock().map_err(CoreError::storage)?;
    let dir = Path::new(&dir);
    let history = History::load(dir)?;
    let thread = history
        .threads
        .get(&conversation)
        .ok_or(CoreError::from(ErrorCode::UnknownChat))?;
    Ok(thread.entries.iter().map(|e| line(dir, e)).collect())
}

/// Marks every line of a chat as seen. The next [`send_next`] tells the contact.
pub fn mark_read(dir: String, conversation: String) -> Result<(), CoreError> {
    let _history = HISTORY.lock().map_err(CoreError::storage)?;
    let dir = Path::new(&dir);
    let mut history = History::load(dir)?;
    if let Some(t) = history.threads.get_mut(&conversation) {
        let last = t.entries.last().map(|e| e.seq).unwrap_or(0);
        let changes = t.entries.iter_mut().filter(|e| e.unseen);
        let changes = changes.map(|e| e.unseen = false).count();
        if t.read_upto != last || changes > 0 {
            t.read_upto = last;
            history.save(dir)?;
        }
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
        let me = create_account(d.clone()).unwrap();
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
        let queue = |to: &str, text: &str| queue_text(d.clone(), to.into(), None, text.into());
        assert_eq!(
            queue("kem1nope", "  ").unwrap_err().code,
            ErrorCode::EmptyMessage
        );
        assert_eq!(
            queue("kem1nope", "hi").unwrap_err().code,
            ErrorCode::InvalidContact
        );
        assert_eq!(
            queue(&me.address, "hi").unwrap_err().code,
            ErrorCode::OwnAddress
        );
        assert_eq!(send_next(d.clone()).unwrap(), SendStep::Idle);
    }

    fn states(dir: &str, chat: &str) -> Vec<Option<LineState>> {
        let lines = chat_lines(dir.into(), chat.into()).unwrap();
        lines.into_iter().map(|l| l.state).collect()
    }

    #[test]
    fn a_message_written_offline_waits_then_fails_and_can_be_retried() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().to_string_lossy().into_owned();
        create_account(d.clone()).unwrap();
        let other = tempfile::tempdir().unwrap();
        let bob = create_account(other.path().to_string_lossy().into_owned())
            .unwrap()
            .address;
        let queue = |text: &str| queue_text(d.clone(), bob.clone(), None, text.into()).unwrap();
        let chat = queue("one");
        assert_eq!(queue("two"), chat, "both wait in the same chat");
        assert_eq!(list_chats(d.clone()).unwrap()[0].members, vec![bob.clone()]);
        assert_eq!(send_next(d.clone()).unwrap(), SendStep::Waiting);
        let queued = Some(LineState::Queued);
        let failed = Some(LineState::Failed);
        assert_eq!(states(&d, &chat), vec![queued, queued]);

        // A minute later both are shown as not sent.
        change(dir.path(), |h| {
            for e in &mut thread_mut(h, &chat)?.entries {
                e.queued = e.queued.map(|q| q - GIVE_UP);
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(send_next(d.clone()).unwrap(), SendStep::Failed);
        assert_eq!(states(&d, &chat), vec![failed, failed]);
        assert_eq!(send_next(d.clone()).unwrap(), SendStep::Idle);

        retry_unsent(d.clone(), Some("another".into())).unwrap();
        assert_eq!(states(&d, &chat), vec![failed, failed]);
        retry_unsent(d.clone(), Some(chat.clone())).unwrap();
        assert_eq!(states(&d, &chat), vec![queued, queued]);
        assert_eq!(send_next(d.clone()).unwrap(), SendStep::Waiting);
    }

    #[test]
    fn acknowledgements_only_move_forward() {
        let mut t = Thread::default();
        let e = t.push(Kind::Text, "kem1me", true, "hi", 1);
        e.id = Some(hex::encode([1; 16]));
        e.state = Some(LineState::Sent);
        assert!(!apply_acks(&mut t, &[([2; 16], AckStatus::Read)]));
        assert!(apply_acks(&mut t, &[([1; 16], AckStatus::Read)]));
        assert!(!apply_acks(&mut t, &[([1; 16], AckStatus::Delivered)]));
        assert_eq!(t.entries[0].state, Some(LineState::Read));

        // Received: first that it arrived, then that it was read, each once.
        t.push(Kind::Text, "kem1a", false, "hello", 2).id = Some(hex::encode([3; 16]));
        assert_eq!(owed(&t), vec![([3; 16], AckStatus::Delivered)]);
        t.entries[1].advance(LineState::Delivered);
        assert_eq!(owed(&t), vec![]);
        t.read_upto = 2;
        assert_eq!(owed(&t), vec![([3; 16], AckStatus::Read)]);
        t.entries[1].advance(LineState::Read);
        assert_eq!(owed(&t), vec![]);
    }

    #[test]
    fn frames_sent_in_the_same_second_keep_their_order() {
        let mut h = History::default();
        assert_eq!((h.stamp(100), h.stamp(100), h.stamp(100)), (100, 101, 102));
        assert_eq!(h.stamp(500), 500);
        assert_eq!(h.stamp(100), 300, "the clock went back");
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
