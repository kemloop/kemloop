//! The activity log: what this app and its node did, and what failed, so that
//! the user can see it and send it when something goes wrong.
//!
//! It never holds messages, contacts, accounts or packet ids. It stays on this
//! device, in one line of JSON per event, and keeps the last [`MAX_ENTRIES`].

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

use crate::contacts::now;

/// Events kept.
pub(crate) const MAX_ENTRIES: usize = 500;
/// The file is written again without the old lines when it reaches this many.
const MAX_LINES: usize = 1500;
const MAX_DETAIL: usize = 200;

/// What happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivityKind {
    /// This computer's node started.
    NodeStarted,
    /// This computer's node stopped.
    NodeStopped,
    /// This computer's node could not start.
    NodeFailed,
    /// Another device connected to the node.
    DeviceConnected,
    /// Another device left.
    DeviceLeft,
    /// Another node connected.
    OtherNodeConnected,
    /// Another node left.
    OtherNodeLeft,
    /// The node received an encrypted message for someone.
    MessageStored,
    /// Someone collected a message from the node.
    MessageDelivered,
    /// Messages nobody collected in time were deleted.
    MessagesExpired,
    /// The node refused a request.
    RequestRefused,
    /// The app connected to the network.
    Connected,
    /// The app could not connect, or lost the connection.
    ConnectionFailed,
    /// There is no node on this network.
    NoNodeFound,
    /// This device sent a message.
    MessageSent,
    /// This device received messages.
    MessagesReceived,
    /// A message could not be sent.
    SendFailed,
    /// New messages could not be read.
    ReceiveFailed,
    /// This computer's test chain started.
    ChainStarted,
    /// This computer's test chain stopped.
    ChainStopped,
    /// This computer's test chain could not start.
    ChainFailed,
    /// A payment was sent.
    PaymentSent,
    /// A payment could not be sent, or test coins could not be received.
    PaymentFailed,
    /// The node could not report to collect its reward.
    RewardFailed,
    /// The app itself failed.
    AppError,
}

impl ActivityKind {
    /// Whether it is something that went wrong.
    pub(crate) fn is_problem(self) -> bool {
        matches!(
            self,
            Self::NodeFailed
                | Self::RequestRefused
                | Self::ConnectionFailed
                | Self::NoNodeFound
                | Self::SendFailed
                | Self::ReceiveFailed
                | Self::ChainFailed
                | Self::PaymentFailed
                | Self::RewardFailed
                | Self::AppError
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Entry {
    pub at: u64,
    pub kind: ActivityKind,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub detail: String,
    /// How many times in a row; `at` is the last one.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub count: u32,
}

fn one() -> u32 {
    1
}

fn is_one(n: &u32) -> bool {
    *n == 1
}

#[derive(Default)]
struct Journal {
    entries: Vec<Entry>,
    file: Option<PathBuf>,
    lines: usize,
}

static JOURNAL: Mutex<Journal> = Mutex::new(Journal {
    entries: Vec::new(),
    file: None,
    lines: 0,
});

fn journal() -> MutexGuard<'static, Journal> {
    JOURNAL.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Takes out of an error text what could identify someone (addresses, ids,
/// keys: anything long without spaces) and cuts it to a readable length.
fn clean(detail: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if word.len() >= 24 || word.starts_with("kem1") {
            out.push('…');
        } else {
            out.push_str(word);
        }
        word.clear();
    };
    for c in detail.chars() {
        if c.is_ascii_alphanumeric() {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(if c.is_control() { ' ' } else { c });
        }
    }
    flush(&mut word, &mut out);
    out.trim().chars().take(MAX_DETAIL).collect()
}

impl Journal {
    fn add(&mut self, e: Entry) {
        match self.entries.last_mut() {
            // A problem that repeats is one line, or it would push out the rest.
            Some(last) if e.kind.is_problem() && last.kind == e.kind && last.detail == e.detail => {
                last.at = e.at;
                last.count = last.count.saturating_add(e.count);
            }
            _ => self.entries.push(e),
        }
        if self.entries.len() > MAX_ENTRIES {
            let extra = self.entries.len() - MAX_ENTRIES;
            self.entries.drain(..extra);
        }
    }

    /// Writes the file again with only the events that are kept.
    fn rewrite(&mut self) {
        let Some(file) = &self.file else { return };
        let text: String = self
            .entries
            .iter()
            .filter_map(|e| serde_json::to_string(e).ok())
            .map(|l| l + "\n")
            .collect();
        let temporary = file.with_extension("tmp");
        if fs::write(&temporary, text).is_ok() && fs::rename(&temporary, file).is_ok() {
            self.lines = self.entries.len();
        }
    }

    fn record(&mut self, e: Entry) {
        // The log is a help, not a need: if the disk is full the app goes on.
        if let (Some(file), Ok(line)) = (&self.file, serde_json::to_string(&e)) {
            if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(file) {
                let _ = writeln!(f, "{line}");
                self.lines += 1;
            }
        }
        self.add(e);
        if self.lines >= MAX_LINES {
            self.rewrite();
        }
    }

    fn open(&mut self, file: PathBuf) {
        // What happened before the file was known goes after what it holds.
        let early = std::mem::take(&mut self.entries);
        let text = fs::read(&file).unwrap_or_default();
        for line in String::from_utf8_lossy(&text).lines() {
            self.lines += 1;
            // A line cut by a sudden stop is skipped.
            if let Ok(e) = serde_json::from_str(line) {
                self.add(e);
            }
        }
        self.file = Some(file);
        for e in early {
            self.record(e);
        }
    }
}

/// Keeps the log in `file` from now on, after what it already holds.
pub(crate) fn open(file: PathBuf) {
    let mut j = journal();
    if j.file.as_ref() != Some(&file) {
        j.lines = 0;
        j.open(file);
    }
}

/// Adds an event to the log.
pub(crate) fn record(kind: ActivityKind, detail: impl std::fmt::Display) {
    journal().record(Entry {
        at: now(),
        kind,
        detail: clean(&detail.to_string()),
        count: 1,
    });
}

/// The events, the newest first.
pub(crate) fn entries() -> Vec<Entry> {
    journal().entries.iter().rev().cloned().collect()
}

/// Deletes the log.
pub(crate) fn clear() {
    let mut j = journal();
    j.entries.clear();
    j.rewrite();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(at: u64, kind: ActivityKind, detail: &str) -> Entry {
        Entry {
            at,
            kind,
            detail: detail.into(),
            count: 1,
        }
    }

    #[test]
    fn details_identify_nobody() {
        let id = "12D3KooWGzxzKZYveHXtpG6AsrUJBcWxHBFS2HsEoGTxrMLvKXtf";
        assert_eq!(
            clean(&format!("dial /ip4/10.0.0.2/p2p/{id} failed:\ntimeout")),
            "dial /ip4/10.0.0.2/p2p/… failed: timeout"
        );
        assert_eq!(
            clean("kem156vcqqqqqqqqqqqqqqqqqqqqqq has no keys"),
            "… has no keys"
        );
        assert_eq!(clean(&"ab ".repeat(500)).chars().count(), MAX_DETAIL);
    }

    #[test]
    fn survives_a_restart_and_stays_small() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("activity.log");
        let mut j = Journal::default();
        j.record(entry(1, ActivityKind::NodeStarted, ""));
        j.open(file.clone());
        // A computer left for a day without a network.
        for at in 2..6000 {
            j.record(entry(at, ActivityKind::NoNodeFound, ""));
        }
        assert_eq!(j.entries.len(), 2);
        assert_eq!((j.entries[1].at, j.entries[1].count), (5999, 5998));
        j.record(entry(6000, ActivityKind::MessageDelivered, ""));
        j.record(entry(6000, ActivityKind::MessageDelivered, ""));
        assert_eq!(j.entries.len(), 4, "messages are never joined");

        fs::OpenOptions::new()
            .append(true)
            .open(&file)
            .unwrap()
            .write_all(b"{\"at\":60")
            .unwrap();
        let mut again = Journal::default();
        again.open(file.clone());
        assert_eq!(again.entries, j.entries);
        let lines = fs::read_to_string(&file).unwrap().lines().count();
        assert!(lines <= MAX_LINES, "{lines}");

        for at in 0..2 * MAX_ENTRIES as u64 {
            again.record(entry(7000 + at, ActivityKind::MessageStored, ""));
        }
        assert_eq!(again.entries.len(), MAX_ENTRIES);
        again.entries.clear();
        again.rewrite();
        assert_eq!(fs::read_to_string(&file).unwrap(), "");
    }
}
