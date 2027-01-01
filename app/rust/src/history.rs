//! The message history file: `<account dir>/history.json`, written atomically.
//!
//! The MLS state (`conversations.klcs`) keeps keys, not messages, so the app
//! keeps what was said here. Like the contact book, it is stored in the app's
//! private storage, which Android excludes from backups.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;

use client_core::{Change, DEFAULT_TTL_SECS};
use serde::{Deserialize, Serialize};

use crate::api::chats::LineState;
use crate::api::contacts::CoreError;
use crate::files::StoredFile;

const FILE: &str = "history.json";
/// Messages kept per conversation; older ones are dropped.
pub(crate) const MAX_MESSAGES: usize = 5000;

/// What kind of line a history entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Kind {
    /// A message: text, or a photo, file or voice message ([`Entry::file`]).
    Text,
    /// The conversation started (someone added this account, or this account started it).
    Started,
    /// Members were added.
    Added,
    /// Members were removed.
    RemovedMembers,
    /// This account was removed.
    RemovedMe,
    /// A member's devices changed: the user should check it was them.
    DevicesChanged,
    /// The other person uses their account on a new device, recovered from a
    /// backup: the user should check it was them.
    Renewed,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Entry {
    /// Increasing number within the conversation.
    pub seq: u64,
    pub kind: Kind,
    /// The sender for a text; the member concerned for other kinds (may be empty).
    pub from: String,
    pub outgoing: bool,
    pub text: String,
    pub at: u64,
    /// The message id both sides know (hex); absent in messages from versions
    /// before acknowledgements.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Of a sent text, how far it got. Of a received one, the last
    /// acknowledgement sent for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<LineState>,
    /// While it waits to be sent: since when it is being tried.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queued: Option<u64>,
    /// While it waits to be sent: the encrypted frame (hex), once there is one.
    /// Every try sends the same one, so that nothing arrives twice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<String>,
    /// When it was put on the network.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent: Option<u64>,
    /// The photo, file or voice message, whose bytes are in `files/`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<StoredFile>,
    /// Once its author edited or deleted it: the message id (hex) that it had
    /// before. `id`, `frame` and `state` are then those of the last change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// How many times it was changed.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub revision: u32,
    /// Its author deleted it: only the line stays, without what it said.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deleted: bool,
    /// It changed after the user saw it, and they have not seen the change.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unseen: bool,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl Entry {
    /// The id (hex) that the other side knows the message by, if it may have it.
    pub fn first_id(&self) -> Option<&String> {
        self.target.as_ref().or(self.id.as_ref())
    }

    /// The user can delete it or, if it is a text, edit it: they wrote it, and there is a way to
    /// name it. Versions before acknowledgements stored no id.
    pub fn can_change(&self) -> bool {
        self.outgoing
            && self.kind == Kind::Text
            && !self.deleted
            && (self.unsent() || self.first_id().is_some())
    }

    /// Puts the new text, or removes what it said if there is none.
    pub fn rewrite(&mut self, text: Option<&str>) {
        match text {
            Some(text) => self.text = text.to_owned(),
            None => self.erase(),
        }
    }

    fn erase(&mut self) {
        self.deleted = true;
        self.text.clear();
        // Its bytes go with the next `files::sweep`.
        self.file = None;
    }

    /// A sent text that has not left this device.
    pub fn unsent(&self) -> bool {
        self.outgoing && self.state.is_some_and(|s| s < LineState::Sent)
    }

    /// A sent text that the other side never acknowledged, and that the network
    /// does not keep any more. It may have arrived: acknowledgements can get
    /// lost too, and people who do not know the user do not send them.
    pub fn expired(&self, now: u64) -> bool {
        self.outgoing
            && self.state == Some(LineState::Sent)
            && self.sent.unwrap_or(self.at) + DEFAULT_TTL_SECS <= now
    }

    /// Moves the state forward, never back; from [`LineState::Sent`] on there
    /// is nothing left to send.
    pub fn advance(&mut self, state: LineState) -> bool {
        if self.state >= Some(state) {
            return false;
        }
        self.state = Some(state);
        self.queued = None;
        self.frame = None;
        true
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Thread {
    pub members: Vec<String>,
    /// `address:fingerprint` of every device, to notice changes.
    #[serde(default)]
    pub devices: Vec<String>,
    pub entries: Vec<Entry>,
    /// Entries up to this `seq` were seen by the user.
    #[serde(default)]
    pub read_upto: u64,
    #[serde(default)]
    pub active: bool,
    /// The frame (hex) that adds the others to the chat, until it is sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub welcome: Option<String>,
    /// That frame after it was sent, until something comes back from the
    /// others. Without it they cannot read anything, so it goes out again with
    /// what is written once the network no longer keeps it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opening: Option<Opening>,
    /// The conversations (hex) that continued this chat after the one it is
    /// named for, because the other person started it again: the last one is in
    /// use, and messages of the others still belong here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<String>,
    /// This account was recovered: tell the other person, without waiting for
    /// the user to write.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub greet: bool,
}

/// A welcome that was sent.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Opening {
    /// The frame (hex).
    pub frame: String,
    pub sent: u64,
}

impl Thread {
    /// The welcome to send again before anything else, if the others may have
    /// missed it.
    pub fn opening_expired(&self, now: u64) -> Option<&str> {
        let o = self.opening.as_ref()?;
        (o.sent + DEFAULT_TTL_SECS <= now).then_some(&o.frame)
    }

    /// Adds the lines of a chat that had not started yet after those here.
    pub fn absorb(&mut self, other: Thread) {
        for mut e in other.entries {
            e.seq = self.next_seq();
            self.read_upto = self.read_upto.max(e.seq);
            self.entries.push(e);
        }
    }

    /// The conversation in use, for the chat named `id`.
    pub fn group<'a>(&'a self, id: &'a str) -> &'a str {
        self.groups.last().map_or(id, String::as_str)
    }

    /// Goes on in `group`, which `who` started. If they had already received
    /// something here, they lost their keys and recovered the account: what was
    /// sent since the last sign of them goes out again, because nobody can open
    /// it, and the user is told. Otherwise both wrote first at the same time.
    pub fn continue_in(&mut self, group: &str, who: &str, at: u64) {
        self.groups.push(group.to_owned());
        self.welcome = None;
        self.opening = None;
        self.devices.clear();
        let heard = self.entries.iter().rposition(|e| {
            e.kind == Kind::Text && (!e.outgoing || e.state >= Some(LineState::Delivered))
        });
        for (i, e) in self.entries.iter_mut().enumerate() {
            let lost = e.outgoing && e.state == Some(LineState::Sent) && !e.deleted;
            if heard.is_some_and(|h| i > h) && lost {
                e.state = Some(LineState::Queued);
                e.queued = Some(at);
            }
            if e.unsent() {
                // Encrypted for the conversation that ended.
                e.id = None;
                e.frame = None;
            }
        }
        if heard.is_some() {
            self.push(Kind::Renewed, who, false, "", at);
        }
    }

    pub fn next_seq(&self) -> u64 {
        self.entries.last().map(|e| e.seq + 1).unwrap_or(1)
    }

    pub fn push(
        &mut self,
        kind: Kind,
        from: &str,
        outgoing: bool,
        text: &str,
        at: u64,
    ) -> &mut Entry {
        let seq = self.next_seq();
        if outgoing && seq > self.read_upto {
            self.read_upto = seq;
        }
        self.entries.push(Entry {
            seq,
            kind,
            from: from.to_owned(),
            outgoing,
            text: text.to_owned(),
            at,
            id: None,
            state: None,
            queued: None,
            frame: None,
            sent: None,
            file: None,
            target: None,
            revision: 0,
            deleted: false,
            unseen: false,
        });
        if self.entries.len() > MAX_MESSAGES {
            let extra = self.entries.len() - MAX_MESSAGES;
            self.entries.drain(..extra);
        }
        self.entries.last_mut().expect("just pushed")
    }

    /// The user edits (`text`) or deletes the message `seq`. Returns false if
    /// it is not one that they can change.
    pub fn change_own(&mut self, seq: u64, text: Option<&str>, at: u64) -> bool {
        let Some(i) = self
            .entries
            .iter()
            .position(|e| e.seq == seq && e.can_change() && (text.is_none() || e.file.is_none()))
        else {
            return false;
        };
        let e = &mut self.entries[i];
        if text == Some(e.text.as_str()) {
            return true;
        }
        let Some(first) = e.first_id().cloned() else {
            // It never left this device: nobody has to know.
            if text.is_some() {
                e.rewrite(text);
            } else {
                self.entries.remove(i);
                // The next line may get its number, and is not read yet.
                self.read_upto = self.read_upto.min(self.next_seq() - 1);
            }
            return true;
        };
        e.rewrite(text);
        e.target = Some(first);
        e.revision += 1;
        e.id = None;
        e.frame = None;
        e.sent = None;
        e.state = Some(LineState::Queued);
        e.queued = Some(at);
        true
    }

    /// `from` edited or deleted a message of theirs. `id` is that of the
    /// change. Returns whether it shows as a new message: if this device does
    /// not have the original, which may be late or lost, the change takes its
    /// place.
    pub fn change_received(&mut self, from: &str, change: &Change, id: &str, at: u64) -> bool {
        let target = hex::encode(change.target);
        let read_upto = self.read_upto;
        let found = self
            .entries
            .iter_mut()
            .rev()
            .find(|e| e.first_id() == Some(&target));
        let (e, new) = match found {
            // Nobody changes what another person wrote.
            Some(e) if e.outgoing || e.from != from => return false,
            Some(e) if change.revision < e.revision => return false,
            Some(e) => (e, false),
            None => (self.push(Kind::Text, from, false, "", at), true),
        };
        if change.revision > e.revision && !e.deleted {
            e.rewrite(change.text.as_deref());
            e.revision = change.revision;
            e.unseen = e.seq <= read_upto;
        }
        // Acknowledged again even if it is the same one, sent twice.
        e.target = Some(target);
        e.id = Some(id.to_owned());
        e.state = None;
        new && !e.deleted
    }

    /// The message `id` (hex) of `from` is already here, as they changed it.
    pub fn superseded(&self, from: &str, id: &str) -> bool {
        self.entries
            .iter()
            .any(|e| !e.outgoing && e.from == from && e.target.as_deref() == Some(id))
    }

    pub fn unread(&self) -> u32 {
        self.entries
            .iter()
            .filter(|e| e.seq > self.read_upto && !e.outgoing && e.kind == Kind::Text && !e.deleted)
            .count() as u32
    }
}

/// Version 1 of the file. Keys are conversation ids in hex.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct History {
    pub version: u32,
    pub threads: BTreeMap<String, Thread>,
    /// The time given to the last frame sent (see [`Self::stamp`]).
    #[serde(default)]
    pub last_sent: u64,
    /// The packets (hex) of the last events stored here. The core brings them
    /// again if the app stopped before telling it that they were stored.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stored: Vec<String>,
}

fn storage(e: impl std::fmt::Display) -> CoreError {
    CoreError::storage(e)
}

/// How far ahead of the clock [`History::stamp`] may go. Nodes refuse more than
/// 300 seconds.
const MAX_AHEAD: u64 = 200;

impl History {
    /// The time to put on the next frame: inboxes order by it, in seconds, so
    /// two messages written in the same second need different ones to arrive in
    /// the order they were written.
    pub fn stamp(&mut self, now: u64) -> u64 {
        self.last_sent = (self.last_sent + 1).clamp(now, now + MAX_AHEAD);
        self.last_sent
    }

    /// The chat that the conversation `group` belongs to.
    pub fn chat_of(&self, group: &str) -> Option<&String> {
        self.threads
            .iter()
            .find(|(id, t)| *id == group || t.groups.iter().any(|g| g == group))
            .map(|(id, _)| id)
    }

    pub fn load(dir: &Path) -> Result<Self, CoreError> {
        match fs::read(dir.join(FILE)) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(storage),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self {
                version: 1,
                ..Self::default()
            }),
            Err(e) => Err(storage(e)),
        }
    }

    pub fn save(&self, dir: &Path) -> Result<(), CoreError> {
        let tmp = dir.join(format!("{FILE}.tmp"));
        let bytes = serde_json::to_vec(self).map_err(storage)?;
        let mut f = fs::File::create(&tmp).map_err(storage)?;
        f.write_all(&bytes).map_err(storage)?;
        f.sync_all().map_err(storage)?;
        fs::rename(&tmp, dir.join(FILE)).map_err(storage)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: [u8; 16] = [1; 16];

    fn change(revision: u32, text: Option<&str>) -> Change {
        Change {
            target: ID,
            revision,
            text: text.map(Into::into),
        }
    }

    fn received() -> Thread {
        let mut t = Thread::default();
        t.push(Kind::Text, "kem1a", false, "one", 1).id = Some(hex::encode(ID));
        t
    }

    #[test]
    fn a_late_change_does_not_undo_a_later_one() {
        let mut t = received();
        assert!(!t.change_received("kem1a", &change(2, Some("three")), "b2", 5));
        assert!(!t.change_received("kem1a", &change(1, Some("two")), "b1", 6));
        let e = &t.entries[0];
        assert_eq!((e.text.as_str(), e.id.as_deref()), ("three", Some("b2")));
        // The same one, sent again, is only acknowledged again.
        t.entries[0].state = Some(LineState::Read);
        t.change_received("kem1a", &change(2, Some("other")), "b3", 7);
        let e = &t.entries[0];
        assert_eq!((e.text.as_str(), e.state), ("three", None));
        assert_eq!(e.id.as_deref(), Some("b3"));

        t.change_received("kem1a", &change(3, None), "b4", 8);
        t.change_received("kem1a", &change(4, Some("back")), "b5", 9);
        assert!(t.entries[0].deleted && t.entries[0].text.is_empty());
        assert_eq!((t.entries.len(), t.unread()), (1, 0));
    }

    #[test]
    fn nobody_changes_what_another_person_wrote() {
        let mut t = received();
        assert!(!t.change_received("kem1b", &change(1, None), "b1", 5));
        let mine = t.push(Kind::Text, "kem1me", true, "mine", 2);
        mine.id = Some(hex::encode([2; 16]));
        let other = Change {
            target: [2; 16],
            ..change(1, None)
        };
        assert!(!t.change_received("kem1a", &other, "b2", 5));
        let texts: Vec<_> = t.entries.iter().map(|e| e.text.as_str()).collect();
        assert_eq!(texts, ["one", "mine"]);
    }

    #[test]
    fn a_change_can_come_before_its_message() {
        let mut t = Thread::default();
        assert!(t.change_received("kem1a", &change(1, Some("two")), "b1", 5));
        assert_eq!((t.entries[0].text.as_str(), t.unread()), ("two", 1));
        assert!(t.superseded("kem1a", &hex::encode(ID)));
        assert!(!t.superseded("kem1b", &hex::encode(ID)));
        assert!(!t.change_received("kem1a", &change(2, None), "b2", 6));
        assert_eq!((t.entries.len(), t.unread()), (1, 0));
    }

    #[test]
    fn what_never_left_changes_in_place() {
        let mut t = Thread::default();
        for text in ["one", "two"] {
            t.push(Kind::Text, "kem1me", true, text, 1).state = Some(LineState::Queued);
        }
        assert!(t.change_own(1, Some("uno"), 2));
        let e = &t.entries[0];
        assert_eq!((e.text.as_str(), e.revision), ("uno", 0));
        assert_eq!(e.target, None);
        assert!(t.change_own(2, None, 2));
        // The next one gets that number, and is new.
        t.push(Kind::Text, "kem1a", false, "hi", 3);
        assert_eq!((t.entries.len(), t.unread()), (2, 1));

        // One that may have arrived is changed for the other side too.
        t.entries[0].id = Some(hex::encode(ID));
        t.entries[0].frame = Some("00".into());
        assert!(t.change_own(1, None, 4));
        let e = &t.entries[0];
        assert_eq!((e.target.clone(), e.revision), (Some(hex::encode(ID)), 1));
        assert_eq!((&e.id, &e.frame), (&None, &None));
        assert!(!t.change_own(1, Some("x"), 5) && !t.change_own(2, None, 5));
    }
}
