//! Persistent fragment store on `redb` (`spec/05-mailbox-protocol.md` §3).
//!
//! Tables:
//! * `receipts`:   `packet_id` → encoded receipt
//! * `fragments`:  `packet_id ‖ index u16` → encoded fragment
//! * `expiry`:     `expires_at u64 ‖ packet_id` → `()`; an index for the sweeper
//! * `tombstones`: `packet_id` → `expires_at u64`; collected packets, refused if stored again
//! * `certificates`: `account ‖ device fingerprint` → `KLDC`; linked devices that published keys
//! * `prekeys`: `account ‖ device fingerprint ‖ kind ‖ id` → `expires_at u64 ‖ KLPR`
//! * `inbox`: `account ‖ created_at u64 ‖ packet_id` → `KLRC`; receipts for an account
//! * `inbox_expiry`: `expires_at u64 ‖ inbox key` → `()`; an index for the sweeper
//!
//! The store trusts its caller: validation happens in [`crate::mailbox`].

use std::path::Path;

use packet::{Digest32, Fragment, SignedReceipt};
use redb::{Database, ReadableDatabase, ReadableTable, ReadableTableMetadata, TableDefinition};

const RECEIPTS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("receipts");
const FRAGMENTS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("fragments");
const EXPIRY: TableDefinition<&[u8], ()> = TableDefinition::new("expiry");
const TOMBSTONES: TableDefinition<&[u8], u64> = TableDefinition::new("tombstones");
const CERTIFICATES: TableDefinition<&[u8], &[u8]> = TableDefinition::new("certificates");
const PREKEYS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("prekeys");
const INBOX: TableDefinition<&[u8], &[u8]> = TableDefinition::new("inbox");
const INBOX_EXPIRY: TableDefinition<&[u8], ()> = TableDefinition::new("inbox_expiry");

/// Key of an inbox entry: `account(20) ‖ created_at u64 ‖ packet_id(32)`.
pub type InboxKey = [u8; 60];

/// The inbox key of a receipt.
pub fn inbox_key(account: &[u8; 20], created_at: u64, packet_id: &Digest32) -> InboxKey {
    let mut k = [0u8; 60];
    k[..20].copy_from_slice(account);
    k[20..28].copy_from_slice(&created_at.to_be_bytes());
    k[28..].copy_from_slice(packet_id);
    k
}

fn device_prefix(account: &[u8; 20], device: &Digest32) -> [u8; 52] {
    let mut k = [0u8; 52];
    k[..20].copy_from_slice(account);
    k[20..].copy_from_slice(device);
    k
}

fn prekey_key(account: &[u8; 20], device: &Digest32, kind: u8, id: &Digest32) -> [u8; 85] {
    let mut k = [0u8; 85];
    k[..52].copy_from_slice(&device_prefix(account, device));
    k[52] = kind;
    k[53..].copy_from_slice(id);
    k
}

/// One key taken from a device, with the device's certificate (empty for the identity key).
pub type Taken = (Vec<u8>, Vec<u8>);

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
        tx.open_table(CERTIFICATES)?;
        tx.open_table(PREKEYS)?;
        tx.open_table(INBOX)?;
        tx.open_table(INBOX_EXPIRY)?;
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
        Self::sweep_inbox(&tx, now)?;
        tx.commit()?;
        Ok(due.len() as u64)
    }

    /// Stores one-time keys of a device, its certificate (if linked), and drops
    /// expired keys of that device. `keys` are `(kind, id, expires_at, KLPR)`.
    /// Keeps at most `max_per_kind` keys per kind; returns how many were stored.
    pub fn put_prekeys(
        &self,
        account: &[u8; 20],
        device: &Digest32,
        certificate: Option<&[u8]>,
        keys: &[(u8, Digest32, u64, Vec<u8>)],
        now: u64,
        max_per_kind: usize,
    ) -> Result<usize> {
        let tx = self.db.begin_write()?;
        let mut stored = 0;
        {
            if let Some(c) = certificate {
                tx.open_table(CERTIFICATES)?
                    .insert(device_prefix(account, device).as_slice(), c)?;
            }
            let mut t = tx.open_table(PREKEYS)?;
            let lo = prekey_key(account, device, 0, &[0; 32]);
            let hi = prekey_key(account, device, 0xff, &[0xff; 32]);
            t.retain_in(lo.as_slice()..=hi.as_slice(), |_, v| {
                u64::from_be_bytes(v[..8].try_into().expect("8 bytes")) > now
            })?;
            for (kind, id, expires_at, bytes) in keys {
                let lo = prekey_key(account, device, *kind, &[0; 32]);
                let hi = prekey_key(account, device, *kind, &[0xff; 32]);
                let held = t.range(lo.as_slice()..=hi.as_slice())?.count();
                if held >= max_per_kind {
                    continue;
                }
                let mut v = expires_at.to_be_bytes().to_vec();
                v.extend_from_slice(bytes);
                if t.insert(
                    prekey_key(account, device, *kind, id).as_slice(),
                    v.as_slice(),
                )?
                .is_none()
                {
                    stored += 1;
                }
            }
        }
        tx.commit()?;
        Ok(stored)
    }

    /// Removes and returns one unexpired key of `kind` from each device of `account`.
    pub fn take_prekeys(&self, account: &[u8; 20], kind: u8, now: u64) -> Result<Vec<Taken>> {
        let tx = self.db.begin_write()?;
        let mut out = Vec::new();
        {
            let mut t = tx.open_table(PREKEYS)?;
            let certs = tx.open_table(CERTIFICATES)?;
            let mut lo = [0u8; 85];
            lo[..20].copy_from_slice(account);
            let mut hi = [0xffu8; 85];
            hi[..20].copy_from_slice(account);
            // Walk the account's keys in order: device by device, kind by kind.
            let mut chosen: Vec<(Vec<u8>, Vec<u8>, Digest32)> = Vec::new();
            let mut expired = Vec::new();
            let mut last_device: Option<Digest32> = None;
            for item in t.range(lo.as_slice()..=hi.as_slice())? {
                let (k, v) = item?;
                let (k, v) = (k.value(), v.value());
                let device: Digest32 = k[20..52].try_into().expect("32 bytes");
                if k[52] != kind || last_device == Some(device) {
                    continue;
                }
                if u64::from_be_bytes(v[..8].try_into().expect("8 bytes")) <= now {
                    expired.push(k.to_vec());
                    continue;
                }
                last_device = Some(device);
                chosen.push((k.to_vec(), v[8..].to_vec(), device));
            }
            for k in expired {
                t.remove(k.as_slice())?;
            }
            for (k, bytes, device) in chosen {
                t.remove(k.as_slice())?;
                let cert = certs
                    .get(device_prefix(account, &device).as_slice())?
                    .map(|c| c.value().to_vec())
                    .unwrap_or_default();
                out.push((cert, bytes));
            }
        }
        tx.commit()?;
        Ok(out)
    }

    /// How many unexpired keys of each kind in `kinds` a device has here.
    pub fn prekey_counts(
        &self,
        account: &[u8; 20],
        device: &Digest32,
        kinds: &[u8],
        now: u64,
    ) -> Result<Vec<u16>> {
        let tx = self.db.begin_read()?;
        let t = tx.open_table(PREKEYS)?;
        kinds
            .iter()
            .map(|kind| {
                let lo = prekey_key(account, device, *kind, &[0; 32]);
                let hi = prekey_key(account, device, *kind, &[0xff; 32]);
                let mut n = 0u16;
                for item in t.range(lo.as_slice()..=hi.as_slice())? {
                    let (_, v) = item?;
                    if u64::from_be_bytes(v.value()[..8].try_into().expect("8 bytes")) > now {
                        n = n.saturating_add(1);
                    }
                }
                Ok(n)
            })
            .collect()
    }

    /// Puts a receipt in its recipient's inbox, unless the inbox holds `max` entries.
    /// Returns false when full.
    pub fn put_inbox(&self, receipt: &SignedReceipt, max: usize) -> Result<bool> {
        let r = &receipt.receipt;
        let account = r.recipient.as_bytes();
        let key = inbox_key(account, r.created_at, &r.packet_id);
        let tx = self.db.begin_write()?;
        {
            let mut t = tx.open_table(INBOX)?;
            if t.get(key.as_slice())?.is_none() {
                let lo = inbox_key(account, 0, &[0; 32]);
                let hi = inbox_key(account, u64::MAX, &[0xff; 32]);
                if t.range(lo.as_slice()..=hi.as_slice())?.count() >= max {
                    return Ok(false);
                }
                t.insert(key.as_slice(), receipt.to_bytes().as_slice())?;
                let mut e = r.expires_at.to_be_bytes().to_vec();
                e.extend_from_slice(&key);
                tx.open_table(INBOX_EXPIRY)?.insert(e.as_slice(), ())?;
            }
        }
        tx.commit()?;
        Ok(true)
    }

    /// Up to `limit` receipts of `account` after the position `after`, oldest
    /// first, and whether more follow.
    pub fn inbox(
        &self,
        account: &[u8; 20],
        after: (u64, Digest32),
        limit: usize,
    ) -> Result<(Vec<Vec<u8>>, bool)> {
        let tx = self.db.begin_read()?;
        let t = tx.open_table(INBOX)?;
        let from = inbox_key(account, after.0, &after.1);
        let hi = inbox_key(account, u64::MAX, &[0xff; 32]);
        let mut out = Vec::new();
        let mut more = false;
        for item in t.range(from.as_slice()..=hi.as_slice())? {
            let (k, v) = item?;
            if k.value() == from.as_slice() {
                continue;
            }
            if out.len() == limit {
                more = true;
                break;
            }
            out.push(v.value().to_vec());
        }
        Ok((out, more))
    }

    /// Deletes inbox entries whose receipts expired at or before `now`.
    fn sweep_inbox(tx: &redb::WriteTransaction, now: u64) -> Result<u64> {
        let mut due = Vec::new();
        {
            let t = tx.open_table(INBOX_EXPIRY)?;
            let mut hi = now.to_be_bytes().to_vec();
            hi.extend_from_slice(&[0xff; 60]);
            for item in t.range(..=hi.as_slice())? {
                let (k, _) = item?;
                due.push(k.value().to_vec());
            }
        }
        let mut inbox = tx.open_table(INBOX)?;
        let mut expiry = tx.open_table(INBOX_EXPIRY)?;
        for k in &due {
            inbox.remove(&k[8..])?;
            expiry.remove(k.as_slice())?;
        }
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
