//! The activity log, for the app to show: what the app and this computer's node
//! did, and what failed. No messages, contacts, accounts or packet ids.

use std::path::PathBuf;

pub use crate::journal::ActivityKind;

use crate::journal;

/// One event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityEntry {
    /// When it happened, the last time if it repeated (Unix seconds).
    pub at: u64,
    /// What happened.
    pub kind: ActivityKind,
    /// Technical detail in English, or a number of messages; may be empty.
    pub detail: String,
    /// How many times in a row.
    pub count: u32,
    /// Whether it is something that went wrong.
    pub problem: bool,
}

/// Keeps the log in `file`, after what it already holds. Until then it is only in memory.
pub fn open_activity(file: String) {
    journal::open(PathBuf::from(file));
}

/// The events, the newest first.
pub fn list_activity() -> Vec<ActivityEntry> {
    journal::entries()
        .into_iter()
        .map(|e| ActivityEntry {
            at: e.at,
            problem: e.kind.is_problem(),
            kind: e.kind,
            detail: e.detail,
            count: e.count,
        })
        .collect()
}

/// Deletes the log.
pub fn clear_activity() {
    journal::clear();
}

/// Adds a failure of the app itself. `detail` must not hold anything the user wrote.
pub fn record_app_error(detail: String) {
    journal::record(ActivityKind::AppError, detail);
}
