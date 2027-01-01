//! The contact book file: `<account dir>/contacts.json`, written atomically.

use std::fs;
use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::api::contacts::CoreError;

const FILE: &str = "contacts.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct StoredContact {
    pub name: String,
    pub address: String,
    pub added_at: u64,
    /// Peer ids of the nodes where they read their messages, from their link.
    #[serde(default)]
    pub nodes: Vec<String>,
}

/// Version 1 of the file. New fields get defaults, so older files keep loading.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Book {
    pub version: u32,
    pub contacts: Vec<StoredContact>,
    /// Addresses of the people the user blocked, in the contacts or not.
    #[serde(default)]
    pub blocked: Vec<String>,
}

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn storage(e: impl std::fmt::Display) -> CoreError {
    CoreError::storage(e)
}

impl Book {
    pub fn blocks(&self, address: &str) -> bool {
        self.blocked.iter().any(|b| b == address)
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
        let bytes = serde_json::to_vec_pretty(&Book {
            version: 1,
            contacts: self.contacts.clone(),
            blocked: self.blocked.clone(),
        })
        .map_err(storage)?;
        write_atomic(dir, FILE, &bytes)
    }
}

/// Replaces `dir/name` at once, so that a crash never leaves half a file.
pub(crate) fn write_atomic(dir: &Path, name: &str, bytes: &[u8]) -> Result<(), CoreError> {
    let tmp = dir.join(format!("{name}.tmp"));
    let mut f = fs::File::create(&tmp).map_err(storage)?;
    f.write_all(bytes).map_err(storage)?;
    f.sync_all().map_err(storage)?;
    fs::rename(&tmp, dir.join(name)).map_err(storage)
}
