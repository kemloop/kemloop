//! Last-resort keys (spec/05 §7.2, ADR 0022): how a device that is off for days
//! stays reachable once its one-time keys are used up.
//!
//! A device has one receive key and one key package of this sort, the same on
//! all its directory nodes, and makes new ones every [`LAST_KEYS_FOR_SECS`]. It
//! keeps the secrets of earlier ones while a message to them may still arrive.
//!
//! ```text
//! <dir>/last/<created_at>.klsk    receive secret key
//! <dir>/last/<created_at>.klcm    key package (its secrets are in the MLS state)
//! <dir>/last/<created_at>.nodes   the nodes that have both, one peer id per line
//! ```

use std::fs;
use std::path::PathBuf;

use mailbox_node::{Client, PeerId};
use packet::PrekeyKind;
use pq_crypto::SecretKey;

use crate::account::{io_err, write_secret, Account, Result};
use crate::delivery::PREKEY_TTL_SECS;

/// How long a device publishes the same last-resort keys.
pub const LAST_KEYS_FOR_SECS: u64 = 7 * 86400;
/// How long their secrets are kept: until nodes stop giving the keys out, and
/// then while a message sent at that moment waits (72 hours, and a day to spare).
const KEEP_SECS: u64 = PREKEY_TTL_SECS + 4 * 86400;

impl Account {
    fn last_path(&self, created_at: u64, extension: &str) -> PathBuf {
        self.dir()
            .join("last")
            .join(format!("{created_at}.{extension}"))
    }

    /// When each pair of keys was made, the newest first.
    fn last_keys(&self) -> Vec<u64> {
        let entries = fs::read_dir(self.dir().join("last"));
        let mut all: Vec<u64> = entries
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.strip_suffix(".klsk")?.parse().ok())
            .collect();
        all.sort_unstable_by(|a, b| b.cmp(a));
        all
    }

    fn current_last_keys(&self, now: u64) -> Option<u64> {
        let newest = self.last_keys().into_iter().next()?;
        // Not one from the future either, if the clock was corrected.
        (newest <= now && now - newest < LAST_KEYS_FOR_SECS).then_some(newest)
    }

    /// The secret part of the last-resort receive key `fingerprint`, if it is held.
    pub(crate) fn last_receive_key(&self, fingerprint: &[u8; 32]) -> Option<SecretKey> {
        self.last_keys().into_iter().find_map(|at| {
            let bytes = fs::read(self.last_path(at, "klsk")).ok()?;
            let key = SecretKey::from_bytes(&bytes).ok()?;
            (key.public_key().fingerprint() == *fingerprint).then_some(key)
        })
    }

    /// Those of `nodes` that need this device's last-resort keys. `left` is what
    /// each one says it has of every kind; nodes of earlier versions count only
    /// the first two kinds and accept no others.
    pub(crate) fn without_last_keys(&self, nodes: &[(PeerId, Vec<u16>)], now: u64) -> Vec<PeerId> {
        let have: Vec<String> = self
            .current_last_keys(now)
            .and_then(|at| fs::read_to_string(self.last_path(at, "nodes")).ok())
            .map(|t| t.lines().map(str::to_owned).collect())
            .unwrap_or_default();
        nodes
            .iter()
            .filter(|(peer, left)| match left.get(2..4) {
                Some(left) => left.contains(&0) || !have.contains(&peer.to_string()),
                None => false,
            })
            .map(|(peer, _)| *peer)
            .collect()
    }

    /// Publishes the last-resort keys on `nodes`, made now if the current ones
    /// are old, and deletes those that no message can come for.
    pub(crate) async fn publish_last_keys(
        &self,
        client: &Client,
        nodes: &[PeerId],
        now: u64,
    ) -> Result<()> {
        if nodes.is_empty() {
            return Ok(());
        }
        let at = match self.current_last_keys(now) {
            Some(at) => at,
            None => self.make_last_keys(now)?,
        };
        let path = self.last_path(at, "klsk");
        let secret = SecretKey::from_bytes(&fs::read(&path).map_err(io_err(&path))?)?;
        let path = self.last_path(at, "klcm");
        let package = fs::read(&path).map_err(io_err(&path))?;
        let mut keys = self.sign_prekeys(
            PrekeyKind::LastReceiveKey,
            vec![secret.public_key().to_bytes()],
            at,
        )?;
        keys.extend(self.sign_prekeys(PrekeyKind::LastKeyPackage, vec![package], at)?);

        let path = self.last_path(at, "nodes");
        let mut have = fs::read_to_string(&path).unwrap_or_default();
        for peer in nodes {
            let sent = client
                .publish_prekeys(*peer, self.device_certificate(), &keys)
                .await;
            let peer = peer.to_string();
            if sent.is_ok() && !have.lines().any(|l| l == peer) {
                have.push_str(&peer);
                have.push('\n');
            }
        }
        fs::write(&path, have).map_err(io_err(&path))
    }

    fn make_last_keys(&self, now: u64) -> Result<u64> {
        let dir = self.dir().join("last");
        fs::create_dir_all(&dir).map_err(io_err(&dir))?;
        let me = self.participant()?;
        for old in self.last_keys() {
            if old.saturating_add(KEEP_SECS) < now || old > now {
                if let Ok(package) = fs::read(self.last_path(old, "klcm")) {
                    let _ = me.forget_key_package(&package);
                }
                for extension in ["klcm", "nodes", "klsk"] {
                    let _ = fs::remove_file(self.last_path(old, extension));
                }
            }
        }
        let package = me.last_key_package()?;
        // Its secrets are in the state: save it before anyone can use it.
        self.save_participant(&me)?;
        // The receive key goes last: without it, the rest does not count.
        for extension in ["klcm", "nodes"] {
            let _ = fs::remove_file(self.last_path(now, extension));
        }
        write_secret(&self.last_path(now, "klcm"), &package)?;
        write_secret(
            &self.last_path(now, "klsk"),
            &SecretKey::generate()?.to_bytes(),
        )?;
        Ok(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_renewed_and_old_secrets_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let a = Account::create(dir.path()).unwrap();
        let node = PeerId::random();
        let needs = |left: &[u16], now| {
            !a.without_last_keys(&[(node, left.to_vec())], now)
                .is_empty()
        };
        let week = LAST_KEYS_FOR_SECS;
        assert!(needs(&[9, 3, 0, 0], 1000));
        assert!(!needs(&[9, 3], 1000), "a node of an earlier version");

        let first = a.make_last_keys(1000).unwrap();
        // After a recovery, the node still has those of the earlier device.
        assert!(needs(&[9, 3, 1, 1], 1000));
        fs::write(a.last_path(first, "nodes"), format!("{node}\n")).unwrap();
        assert!(!needs(&[9, 3, 1, 1], 1000 + week - 1));
        assert!(needs(&[9, 3, 1, 0], 1000), "the node lost one");
        assert!(needs(&[9, 3, 1, 1], 1000 + week));

        let secret = |at| fs::read(a.last_path(at, "klsk")).unwrap();
        let old = SecretKey::from_bytes(&secret(first)).unwrap();
        let old = old.public_key().fingerprint();
        let second = a.make_last_keys(1000 + week).unwrap();
        assert!(
            a.last_receive_key(&old).is_some(),
            "messages may be waiting"
        );
        let size = || a.participant().unwrap().state().unwrap().len();
        let both = size();
        a.make_last_keys(second + KEEP_SECS).unwrap();
        assert!(a.last_receive_key(&old).is_none());
        assert_eq!(a.last_keys(), vec![second + KEEP_SECS, second]);
        // One key package came and one went; its numbers are written in decimal,
        // so the size is not exactly the same.
        assert!(size().abs_diff(both) < 2000, "{} {both}", size());
    }
}
