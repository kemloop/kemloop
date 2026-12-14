//! Persistent fragment store on `redb` (`spec/05-mailbox-protocol.md` §3).
//!
//! Tables:
//! * `receipts`:   `packet_id` → encoded receipt
//! * `fragments`:  `packet_id ‖ index u16` → encoded fragment
//! * `expiry`:     `expires_at u64 ‖ packet_id` → `()`; an index for the sweeper
//! * `tombstones`: `packet_id` → `expires_at u64`; collected packets, refused if stored again
//!
//! The store trusts its caller: validation happens in [`crate::mailbox`].

use std::path::Path;

use packet::{Digest32, Fragment, SignedReceipt};
use redb::{Database, ReadableDatabase, ReadableTable, ReadableTableMetadata, TableDefinition};

const RECEIPTS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("receipts");
const FRAGMENTS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("fragments");
const EXPIRY: TableDefinition<&[u8], ()> = TableDefinition::new("expiry");
const TOMBSTONES: TableDefinition<&[u8], u64> = TableDefinition::new("tombstones");

/// Storage errors.
#[derive(Debug, thiserror::Error)]
#[error("storage error: {0}")]
pub struct StoreError(#[from] redb::Error);

macro_rules! from_redb {
    ($($t:ty),*) => {$(
        impl From<$t> for StoreError {
            fn from(e: $t) -> Self {
                Self(e.into())
            }
        }
    )*};
}
from_redb!(
    redb::DatabaseError,
    redb::TransactionError,
    redb::TableError,
    redb::StorageError,
    redb::CommitError
);

type Result<T> = std::result::Result<T, StoreError>;

fn fragment_key(packet_id: &Digest32, index: u16) -> [u8; 34] {
    let mut k = [0u8; 34];
    k[..32].copy_from_slice(packet_id);
    k[32..].copy_from_slice(&index.to_be_bytes());
    k
}

fn expiry_key(expires_at: u64, packet_id: &Digest32) -> [u8; 40] {
    let mut k = [0u8; 40];
    k[..8].copy_from_slice(&expires_at.to_be_bytes());
    k[8..].copy_from_slice(packet_id);
    k
}

/// Totals, for metrics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Packets with at least one fragment.
    pub packets: u64,
    /// Fragments held.
    pub fragments: u64,
    /// Bytes of fragment data held.
    pub bytes: u64,
    /// Collected packets remembered until their expiry, so they cannot be stored again.
    pub tombstones: u64,
}

/// The fragment store.
pub struct Store {
    db: Database,
}

impl Store {
    /// Opens (or creates) the store at `path`.
    pub fn open(path: &Path) -> Result<Self> {
        let db = Database::create(path)?;
        let tx = db.begin_write()?;
        tx.open_table(RECEIPTS)?;
        tx.open_table(FRAGMENTS)?;
        tx.open_table(EXPIRY)?;
        tx.open_table(TOMBSTONES)?;
        tx.commit()?;
        Ok(Self { db })
    }

    /// Stores a fragment and, the first time, its receipt.
    pub fn put(&self, receipt: &SignedReceipt, fragment: &Fragment) -> Result<()> {
        let pid = receipt.receipt.packet_id;
        let tx = self.db.begin_write()?;
        {
            let mut receipts = tx.open_table(RECEIPTS)?;
            if receipts.get(pid.as_slice())?.is_none() {
                receipts.insert(pid.as_slice(), receipt.to_bytes().as_slice())?;
                tx.open_table(EXPIRY)?
                    .insert(expiry_key(receipt.receipt.expires_at, &pid).as_slice(), ())?;
            }
            tx.open_table(FRAGMENTS)?.insert(
                fragment_key(&pid, fragment.index).as_slice(),
                fragment.to_bytes().as_slice(),
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The receipt of a packet, if held.
    pub fn receipt(&self, packet_id: &Digest32) -> Result<Option<SignedReceipt>> {
        let tx = self.db.begin_read()?;
        let t = tx.open_table(RECEIPTS)?;
        let v = t.get(packet_id.as_slice())?;
        Ok(v.and_then(|v| SignedReceipt::from_bytes(v.value()).ok()))
    }

    /// One fragment, if held.
    pub fn fragment(&self, packet_id: &Digest32, index: u16) -> Result<Option<Fragment>> {
        let tx = self.db.begin_read()?;
        let t = tx.open_table(FRAGMENTS)?;
        let v = t.get(fragment_key(packet_id, index).as_slice())?;
        Ok(v.and_then(|v| Fragment::from_bytes(v.value()).ok()))
    }

    /// Indices of the fragments held for a packet.
    pub fn indices(&self, packet_id: &Digest32) -> Result<Vec<u16>> {
        let tx = self.db.begin_read()?;
        let t = tx.open_table(FRAGMENTS)?;
        let lo = fragment_key(packet_id, 0);
        let hi = fragment_key(packet_id, u16::MAX);
        let mut out = Vec::new();
        for item in t.range(lo.as_slice()..=hi.as_slice())? {
            let (k, _) = item?;
            out.push(u16::from_be_bytes(
                k.value()[32..34].try_into().expect("2 bytes"),
            ));
        }
        Ok(out)
    }

    /// Whether the packet was collected (and must not be stored again).
    pub fn is_tombstoned(&self, packet_id: &Digest32) -> Result<bool> {
        let tx = self.db.begin_read()?;
        Ok(tx
            .open_table(TOMBSTONES)?
            .get(packet_id.as_slice())?
            .is_some())
    }

    fn remove_packet(tx: &redb::WriteTransaction, packet_id: &Digest32) -> Result<u64> {
        let mut fragments = tx.open_table(FRAGMENTS)?;
        let lo = fragment_key(packet_id, 0);
        let hi = fragment_key(packet_id, u16::MAX);
        let mut removed = 0u64;
        fragments.retain_in(lo.as_slice()..=hi.as_slice(), |_, _| {
            removed += 1;
            false
        })?;
        let mut receipts = tx.open_table(RECEIPTS)?;
        if let Some(r) = receipts.remove(packet_id.as_slice())? {
            if let Ok(r) = SignedReceipt::from_bytes(r.value()) {
                tx.open_table(EXPIRY)?
                    .remove(expiry_key(r.receipt.expires_at, packet_id).as_slice())?;
            }
        }
        Ok(removed)
    }

    /// Deletes every fragment and the receipt of a collected packet, and keeps a
    /// tombstone until `expires_at`. Returns the number of fragments removed.
    pub fn collect(&self, packet_id: &Digest32, expires_at: u64) -> Result<u64> {
        let tx = self.db.begin_write()?;
        let removed = Self::remove_packet(&tx, packet_id)?;
        tx.open_table(TOMBSTONES)?
            .insert(packet_id.as_slice(), expires_at)?;
        tx.open_table(EXPIRY)?
            .insert(expiry_key(expires_at, packet_id).as_slice(), ())?;
        tx.commit()?;
        Ok(removed)
    }

    /// Deletes every packet and tombstone whose `expires_at` is at or before `now`.
    /// Returns the number of packets swept.
    pub fn sweep(&self, now: u64) -> Result<u64> {
        let tx = self.db.begin_write()?;
        let mut due = Vec::new();
        {
            let t = tx.open_table(EXPIRY)?;
            let hi = expiry_key(now, &[0xff; 32]);
            for item in t.range(..=hi.as_slice())? {
                let (k, _) = item?;
                let k = k.value();
                due.push((k.to_vec(), Digest32::try_from(&k[8..40]).expect("32 bytes")));
            }
        }
        for (key, pid) in &due {
            Self::remove_packet(&tx, pid)?;
            tx.open_table(TOMBSTONES)?.remove(pid.as_slice())?;
            tx.open_table(EXPIRY)?.remove(key.as_slice())?;
        }
        tx.commit()?;
        Ok(due.len() as u64)
    }

    /// Totals.
    pub fn stats(&self) -> Result<Stats> {
        let tx = self.db.begin_read()?;
        let mut s = Stats {
            packets: tx.open_table(RECEIPTS)?.len()?,
            tombstones: tx.open_table(TOMBSTONES)?.len()?,
            ..Stats::default()
        };
        for item in tx.open_table(FRAGMENTS)?.iter()? {
            let (_, v) = item?;
            s.fragments += 1;
            s.bytes += v.value().len() as u64;
        }
        Ok(s)
    }
}
