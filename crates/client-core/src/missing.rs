//! Packets announced in the inbox that could not be fetched yet (ADR 0025).
//!
//! The nodes that hold a packet may be off: they are home computers. Waiting for
//! it would hold back everything after it, so its receipt is kept here, the inbox
//! goes on, and the packet is looked for now and then until the nodes no longer
//! keep it.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use packet::Digest32;

use crate::account::{io_err, Result};
use crate::arrival::Arrival;

/// Receipts kept at most. Past it, the one that waited longest is dropped.
const MAX: usize = 500;
/// Packets looked for in one run, those tried longest ago first.
pub(crate) const PER_RUN: usize = 8;
/// Time between two tries: half of what it has been missing, within these.
const WAIT_SECS: (u64, u64) = (10, 900);

/// `<dir>/missing/<packet id>.klrc`:
/// `first try (u64) ‖ last try (u64) ‖ expiry (u64) ‖ receipt or notice`, big endian.
fn path(dir: &Path, id: &Digest32) -> PathBuf {
    dir.join("missing")
        .join(format!("{}.klrc", hex::encode(id)))
}

/// What a file says before the receipt. Runs are frequent: only the receipts of
/// packets to look for are read.
struct Entry {
    path: PathBuf,
    first: u64,
    last: u64,
    expires_at: u64,
}

impl Entry {
    fn read(path: PathBuf) -> Option<Self> {
        let mut b = [0; 24];
        File::open(&path).ok()?.read_exact(&mut b).ok()?;
        let at = |i: usize| u64::from_be_bytes(b[i..i + 8].try_into().expect("8 bytes"));
        Some(Self {
            path,
            first: at(0),
            last: at(8),
            expires_at: at(16),
        })
    }

    /// Whether it is time to look for it again.
    fn due(&self, now: u64) -> bool {
        let wait = (self.last.saturating_sub(self.first) / 2).clamp(WAIT_SECS.0, WAIT_SECS.1);
        // A clock that was set back does not leave it waiting.
        now.abs_diff(self.last) >= wait
    }
}

fn save(dir: &Path, receipt: &Arrival, first: u64, last: u64) -> Result<()> {
    let path = path(dir, &receipt.info().packet_id);
    let tmp = path.with_extension("tmp");
    let mut b = Vec::new();
    for n in [first, last, receipt.info().expires_at] {
        b.extend_from_slice(&n.to_be_bytes());
    }
    b.extend_from_slice(&receipt.encode());
    File::create(&tmp)
        .and_then(|mut f| {
            f.write_all(&b)?;
            f.sync_all()
        })
        .map_err(io_err(&tmp))?;
    fs::rename(&tmp, &path).map_err(io_err(&path))
}

/// A packet to look for again.
pub(crate) struct Missing {
    first: u64,
    pub receipt: Arrival,
}

impl Missing {
    /// Notes that it was looked for again, without success.
    pub(crate) fn tried(&self, dir: &Path, now: u64) -> Result<()> {
        save(dir, &self.receipt, self.first, now)
    }
}

/// Keeps the receipt of a packet that could not be fetched.
pub(crate) fn add(dir: &Path, receipt: &Arrival, now: u64) -> Result<()> {
    let folder = dir.join("missing");
    fs::create_dir_all(&folder).map_err(io_err(&folder))?;
    let mut all = list(dir, now)?;
    all.sort_by_key(|e| e.first);
    for old in all.iter().take((all.len() + 1).saturating_sub(MAX)) {
        delete(&old.path)?;
    }
    save(dir, receipt, now, now)
}

pub(crate) fn has(dir: &Path, id: &Digest32) -> bool {
    path(dir, id).exists()
}

pub(crate) fn remove(dir: &Path, id: &Digest32) -> Result<()> {
    delete(&path(dir, id))
}

fn delete(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(io_err(path)(e)),
        _ => Ok(()),
    }
}

/// Every missing packet. Deletes those that the nodes no longer keep.
fn list(dir: &Path, now: u64) -> Result<Vec<Entry>> {
    let folder = dir.join("missing");
    let entries = match fs::read_dir(&folder) {
        Ok(e) => e,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_err(&folder)(e)),
    };
    let mut out = Vec::new();
    for entry in entries {
        let path = entry.map_err(io_err(&folder))?.path();
        match Entry::read(path.clone()) {
            Some(e) if e.expires_at > now => out.push(e),
            _ => delete(&path)?,
        }
    }
    Ok(out)
}

/// How many are missing, and those to look for now.
pub(crate) fn due(dir: &Path, now: u64) -> Result<(usize, Vec<Missing>)> {
    let mut all = list(dir, now)?;
    let count = all.len();
    all.retain(|e| e.due(now));
    all.sort_by_key(|e| e.last);
    let mut out = Vec::new();
    for e in all.into_iter().take(PER_RUN) {
        let b = fs::read(&e.path).map_err(io_err(&e.path))?;
        match Arrival::decode(&b[24..]) {
            Some(receipt) => out.push(Missing {
                first: e.first,
                receipt,
            }),
            None => delete(&e.path)?,
        }
    }
    Ok((count, out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use packet::{fragment, FragmentParams, Receipt};
    use pq_crypto::IdentityKey;

    fn receipt(key: &IdentityKey, n: u8, now: u64) -> Arrival {
        let params = FragmentParams::default();
        let f = fragment(&[n; 300], params).unwrap();
        let me = key.verifying_key();
        let to = me.address();
        let receipt = Receipt::for_packet(me, to, [0; 32], &f, params, 300, now)
            .sign(key)
            .unwrap();
        Arrival::Signed(Box::new(receipt))
    }

    #[test]
    fn it_is_looked_for_less_and_less_until_it_expires() {
        let home = tempfile::tempdir().unwrap();
        let dir = home.path();
        let key = IdentityKey::generate().unwrap();
        let start = 1_000_000;
        add(dir, &receipt(&key, 0, start), start).unwrap();
        let (mut now, mut tries) = (start, Vec::new());
        loop {
            now += 10;
            let (count, missing) = due(dir, now).unwrap();
            if count == 0 {
                break;
            }
            for m in missing {
                m.tried(dir, now).unwrap();
                tries.push(now - start);
            }
        }
        assert_eq!(now, start + 72 * 3600);
        assert_eq!(tries[..4], [10, 20, 30, 50]);
        assert!((280..320).contains(&tries.len()), "{}", tries.len());
        assert_eq!(fs::read_dir(dir.join("missing")).unwrap().count(), 0);
    }

    #[test]
    fn sealed_packets_wait_with_what_opens_them() {
        use packet::sealed::{ConversationSecret, InboxKind};
        let home = tempfile::tempdir().unwrap();
        let key = IdentityKey::generate().unwrap();
        let info = receipt(&key, 0, 1000).info();
        let secret = ConversationSecret([4; 32]);
        let notice = secret.notice(info);
        add(
            home.path(),
            &Arrival::Conversation(secret.clone(), notice),
            1000,
        )
        .unwrap();
        let (_, found) = due(home.path(), 1010).unwrap();
        assert!(matches!(
            &found[0].receipt,
            Arrival::Conversation(s, n) if *s == secret && *n == notice
        ));
        let mut first = notice;
        first.kind = InboxKind::Account;
        add(home.path(), &Arrival::FirstContact(first), 1010).unwrap();
        let (_, found) = due(home.path(), 1020).unwrap();
        assert!(matches!(&found[0].receipt, Arrival::FirstContact(n) if *n == first));
    }

    #[test]
    fn they_are_limited_and_the_oldest_goes_first() {
        let home = tempfile::tempdir().unwrap();
        let dir = home.path();
        let key = IdentityKey::generate().unwrap();
        let first = receipt(&key, 0, 1000);
        add(dir, &first, 2000).unwrap();
        // Copies under other names: signing each would take long.
        for n in 1..MAX {
            let copy = dir.join("missing").join(format!("{n}.klrc"));
            fs::copy(path(dir, &first.info().packet_id), copy).unwrap();
        }
        save(dir, &first, 1000, 1000).unwrap();
        let last = receipt(&key, 1, 3000);
        add(dir, &last, 3000).unwrap();
        assert!(!has(dir, &first.info().packet_id));
        assert!(has(dir, &last.info().packet_id));
        let (count, now) = due(dir, 4000).unwrap();
        assert_eq!((count, now.len()), (MAX, PER_RUN));
    }
}
