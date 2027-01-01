//! What is left to do on the nodes after an account was recovered.
//!
//! The device that held the identity key before published one-time keys signed
//! with it, and their secret parts were lost with that device. A contact who
//! takes one of them writes a message that nobody can open, and nothing tells
//! them. So the recovered device takes those keys away from each of its
//! directory nodes, the first time that the node answers.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use mailbox_node::{Client, PeerId};
use packet::PrekeyKind;

use crate::account::{io_err, Account, Result};
use crate::delivery::PREKEY_TTL_SECS;

const FILE: &str = "recovered";

/// `<dir>/recovered`: a line with the time of the recovery, and one for each
/// node already cleaned. Deleted once every key of the earlier device expired.
pub(crate) struct Recovered {
    path: PathBuf,
    at: u64,
    clean: BTreeSet<String>,
}

/// Whether the account was recovered on this device, and keys of the earlier one
/// may still be in use.
pub(crate) fn pending(dir: &Path) -> bool {
    dir.join(FILE).exists()
}

impl Recovered {
    pub(crate) fn start(dir: &Path) -> Result<()> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        Self {
            path: dir.join(FILE),
            at: now.map_or(0, |d| d.as_secs()),
            clean: BTreeSet::new(),
        }
        .save()
    }

    fn load(dir: &Path, now: u64) -> Option<Self> {
        let path = dir.join(FILE);
        let text = fs::read_to_string(&path).ok()?;
        let mut lines = text.lines();
        let at: u64 = lines.next().and_then(|l| l.parse().ok()).unwrap_or(0);
        if at.saturating_add(PREKEY_TTL_SECS) < now {
            let _ = fs::remove_file(&path);
            return None;
        }
        let clean = lines.map(str::to_owned).collect();
        Some(Self { path, at, clean })
    }

    fn save(&self) -> Result<()> {
        let mut text = format!("{}\n", self.at);
        for peer in &self.clean {
            text.push_str(peer);
            text.push('\n');
        }
        let tmp = self.path.with_extension("tmp");
        fs::write(&tmp, text).map_err(io_err(&tmp))?;
        fs::rename(&tmp, &self.path).map_err(io_err(&self.path))
    }
}

impl Account {
    /// After a recovery, takes the keys of the earlier device away from those of
    /// `peers` where it was not done yet. Returns the nodes that are left
    /// without any key of this device.
    pub(crate) async fn clean_old_keys(
        &self,
        client: &Client,
        peers: &[PeerId],
        now: u64,
    ) -> Result<Vec<PeerId>> {
        let Some(mut state) = Recovered::load(self.dir(), now) else {
            return Ok(Vec::new());
        };
        let me = self.identity_key().verifying_key();
        let mut cleaned = Vec::new();
        for peer in peers {
            if state.clean.contains(&peer.to_string()) {
                continue;
            }
            let mut done = true;
            for kind in PrekeyKind::ONE_TIME {
                done &= client
                    .withdraw_prekeys(*peer, &self.address(), &me, kind)
                    .await
                    .is_ok();
            }
            if done {
                state.clean.insert(peer.to_string());
                state.save()?;
                cleaned.push(*peer);
            }
        }
        Ok(cleaned)
    }
}
