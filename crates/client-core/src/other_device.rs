//! When a device may publish keys without its user (ADR 0019).
//!
//! After an account was recovered elsewhere, the device that had it before still
//! holds the identity key. If it went on publishing one-time keys while nobody
//! uses it, contacts would take them, and their messages would not reach the
//! device in use. With the app open it is the user who uses that device, so this
//! only limits [`Account::receive`] in the background.

use std::fs;

use crate::account::{io_err, Account, Result};
use crate::recovered;

/// `<dir>/other-device`: a message came for keys that this device never had.
const SEEN: &str = "other-device";
/// `<dir>/keys-low`: when this device first saw its keys run low.
const LOW: &str = "keys-low";
/// A recovered device takes the earlier keys away and then publishes its own.
/// What is still low after this long is not that.
const LOW_FOR_SECS: u64 = 60;

impl Account {
    /// Notes that another device receives messages of this account. Not after a
    /// recovery: those messages are for the device that was lost.
    pub(crate) fn saw_other_device(&self) -> Result<()> {
        if recovered::pending(self.dir()) {
            return Ok(());
        }
        let path = self.dir().join(SEEN);
        fs::write(&path, b"").map_err(io_err(&path))
    }

    /// Whether to publish keys in the background, where `low` says that some
    /// node has few.
    pub(crate) fn may_top_up(&self, low: bool, now: u64) -> Result<bool> {
        if recovered::pending(self.dir()) {
            return Ok(true);
        }
        let path = self.dir().join(LOW);
        if !low {
            let _ = fs::remove_file(&path);
            return Ok(false);
        }
        if self.dir().join(SEEN).exists() {
            return Ok(false);
        }
        let since = fs::read_to_string(&path).ok().and_then(|t| t.parse().ok());
        match since {
            Some(since) if now >= LOW_FOR_SECS.saturating_add(since) => {
                let _ = fs::remove_file(&path);
                Ok(true)
            }
            Some(_) => Ok(false),
            None => {
                fs::write(&path, now.to_string()).map_err(io_err(&path))?;
                Ok(false)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pq_crypto::IdentityKey;

    #[test]
    fn keys_are_published_in_the_background_only_if_they_stay_low() {
        let dir = tempfile::tempdir().unwrap();
        let a = Account::create(dir.path()).unwrap();
        let may = |low, now| a.may_top_up(low, now).unwrap();
        assert!(!may(true, 1000));
        assert!(!may(true, 1059));
        assert!(may(true, 1060));
        assert!(!may(true, 1061), "it starts again");
        assert!(!may(false, 1100), "someone published more");
        assert!(!may(true, 1200));
        a.saw_other_device().unwrap();
        assert!(!may(true, 1300));
    }

    #[test]
    fn a_recovered_device_is_the_one_in_use() {
        let dir = tempfile::tempdir().unwrap();
        let key = IdentityKey::from_bytes(
            &Account::create(&dir.path().join("old"))
                .unwrap()
                .identity_key()
                .to_bytes(),
        )
        .unwrap();
        let a = Account::restore(&dir.path().join("new"), key).unwrap();
        a.saw_other_device().unwrap();
        assert!(a.may_top_up(true, 1000).unwrap());
    }
}
