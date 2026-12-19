//! The message history file: `<account dir>/history.json`, written atomically.
//!
//! The MLS state (`conversations.klcs`) keeps keys, not messages, so the app
//! keeps what was said here. Like the contact book, it is stored in the app's
//! private storage, which Android excludes from backups.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::api::contacts::CoreError;

const FILE: &str = "history.json";
/// Messages kept per conversation; older ones are dropped.
pub(crate) const MAX_MESSAGES: usize = 5000;

/// What kind of line a history entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Kind {
    /// A text message.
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
}

impl Thread {
    pub fn next_seq(&self) -> u64 {
        self.entries.last().map(|e| e.seq + 1).unwrap_or(1)
    }

    pub fn push(&mut self, kind: Kind, from: &str, outgoing: bool, text: &str, at: u64) -> &Entry {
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
        });
        if self.entries.len() > MAX_MESSAGES {
            let extra = self.entries.len() - MAX_MESSAGES;
            self.entries.drain(..extra);
        }
        self.entries.last().expect("just pushed")
    }

    pub fn unread(&self) -> u32 {
        self.entries
            .iter()
            .filter(|e| e.seq > self.read_upto && !e.outgoing && e.kind == Kind::Text)
            .count() as u32
    }
}

/// Version 1 of the file. Keys are conversation ids in hex.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct History {
    pub version: u32,
    pub threads: BTreeMap<String, Thread>,
}

fn storage(e: impl std::fmt::Display) -> CoreError {
    CoreError::storage(e)
}

impl History {
    pub fn load(dir: &Path) -> Result<Self, CoreError> {
        match fs::read(dir.join(FILE)) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(storage),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self {
                version: 1,
                threads: BTreeMap::new(),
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
