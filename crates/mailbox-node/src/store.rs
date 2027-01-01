//! Persistent fragment store on `redb` (`spec/05-mailbox-protocol.md` §3).
//!
//! Tables:
//! * `receipts`:   `packet_id` → encoded receipt (`KLRC` or `KLSR`)
//! * `fragments`:  `packet_id ‖ index u16` → encoded fragment
//! * `expiry`:     `expires_at u64 ‖ packet_id` → `()`; an index for the sweeper
//! * `tombstones`: `packet_id` → `expires_at u64`; collected packets, refused if stored again
//! * `certificates`: `account ‖ device fingerprint` → `KLDC`; linked devices that published keys
//! * `prekeys`: `account ‖ device fingerprint ‖ kind ‖ id` → `expires_at u64 ‖ KLPR`
//! * `inbox`: `account ‖ created_at u64 ‖ packet_id` → `KLRC`; receipts for an account
//! * `inbox_expiry`: `expires_at u64 ‖ inbox key` → `()`; an index for the sweeper
//! * `sealed_inbox`: `kind u8 ‖ inbox(32) ‖ created_at u64 ‖ packet_id` → `KLSN` (spec/05 §12)
//! * `sealed_expiry`: `expires_at u64 ‖ sealed inbox key` → `()`; an index for the sweeper
//! * `sealed_packets`: `packet_id ‖ sealed inbox key` → `()`; the notices of a packet
//!
//! The store trusts its caller: validation happens in [`crate::mailbox`].

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use packet::sealed::InboxKind;
use packet::{AnyReceipt, Claim, Digest32, Fragment, PacketReceipt, SealedNotice, SignedReceipt};
use redb::{Database, ReadableDatabase, ReadableTable, ReadableTableMetadata, TableDefinition};

const RECEIPTS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("receipts");
const FRAGMENTS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("fragments");
const EXPIRY: TableDefinition<&[u8], ()> = TableDefinition::new("expiry");
const TOMBSTONES: TableDefinition<&[u8], u64> = TableDefinition::new("tombstones");
const CERTIFICATES: TableDefinition<&[u8], &[u8]> = TableDefinition::new("certificates");
const PREKEYS: TableDefinition<&[u8], &[u8]> = TableDefinition::new("prekeys");
const INBOX: TableDefinition<&[u8], &[u8]> = TableDefinition::new("inbox");
const INBOX_EXPIRY: TableDefinition<&[u8], ()> = TableDefinition::new("inbox_expiry");
const SEALED_INBOX: TableDefinition<&[u8], &[u8]> = TableDefinition::new("sealed_inbox");
const SEALED_EXPIRY: TableDefinition<&[u8], ()> = TableDefinition::new("sealed_expiry");
const SEALED_PACKETS: TableDefinition<&[u8], ()> = TableDefinition::new("sealed_packets");

/// Key of a sealed inbox entry: `kind ‖ inbox(32) ‖ created_at u64 ‖ packet_id(32)`.
fn sealed_key(kind: InboxKind, inbox: &Digest32, at: (u64, Digest32)) -> [u8; 73] {
    let mut k = [0u8; 73];
    k[0] = kind as u8;
    k[1..33].copy_from_slice(inbox);
    k[33..41].copy_from_slice(&at.0.to_be_bytes());
    k[41..].copy_from_slice(&at.1);
    k
}

/// Up to `limit` values between two keys, without the one at `from`, and whether
/// more follow.
fn page(
    t: &impl ReadableTable<&'static [u8], &'static [u8]>,
    from: &[u8],
    to: &[u8],
    limit: usize,
) -> Result<(Vec<Vec<u8>>, bool)> {
    let mut out = Vec::new();
    for item in t.range(from..=to)? {
        let (k, v) = item?;
        if k.value() == from {
            continue;
        }
        if out.len() == limit {
            return Ok((out, true));
        }
        out.push(v.value().to_vec());
    }
    Ok((out, false))
}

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

fn is_last_resort(kind: u8) -> bool {
    packet::PrekeyKind::from_u8(kind).is_ok_and(|k| k.last_resort().is_none())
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

/// A table, a key and its value.
pub type Item = (&'static str, Vec<u8>, Vec<u8>);

/// Space taken, kept in memory so that reading it does not walk the database.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// Fragments held.
    pub fragments: u64,
    /// Bytes of fragments.
    pub fragment_bytes: u64,
    /// Bytes of the directory: published keys, certificates and inbox entries.
    pub directory_bytes: u64,
}

/// What a transaction adds to and takes from [`Held`].
#[derive(Default)]
struct Change {
    fragments: i64,
    fragment_bytes: i64,
    directory_bytes: i64,
}

/// The fragment store.
pub struct Store {
    db: Database,
    held: Mutex<Held>,
}

/// Bytes of every value of a table.
fn table_bytes(tx: &redb::WriteTransaction, t: TableDefinition<&[u8], &[u8]>) -> Result<u64> {
    let mut bytes = 0;
    for item in tx.open_table(t)?.iter()? {
        bytes += item?.1.value().len() as u64;
    }
    Ok(bytes)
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
        tx.open_table(SEALED_INBOX)?;
        tx.open_table(SEALED_EXPIRY)?;
        tx.open_table(SEALED_PACKETS)?;
        let fragments = tx.open_table(FRAGMENTS)?.len()?;
        let held = Held {
            fragments,
            fragment_bytes: table_bytes(&tx, FRAGMENTS)?,
            directory_bytes: table_bytes(&tx, CERTIFICATES)?
                + table_bytes(&tx, PREKEYS)?
                + table_bytes(&tx, INBOX)?
                + table_bytes(&tx, SEALED_INBOX)?,
        };
        tx.commit()?;
        Ok(Self {
            db,
            held: Mutex::new(held),
        })
    }

    /// The space taken now.
    pub fn held(&self) -> Held {
        *self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ends a transaction and counts what it changed.
    fn commit(&self, tx: redb::WriteTransaction, change: Change) -> Result<()> {
        // Taken before the commit, so that changes are counted in order.
        let mut h = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        tx.commit()?;
        h.fragments = h.fragments.saturating_add_signed(change.fragments);
        h.fragment_bytes = h
            .fragment_bytes
            .saturating_add_signed(change.fragment_bytes);
        h.directory_bytes = h
            .directory_bytes
            .saturating_add_signed(change.directory_bytes);
        Ok(())
    }

    /// Stores a fragment and, the first time, its receipt.
    pub fn put(&self, receipt: &impl PacketReceipt, fragment: &Fragment) -> Result<()> {
        let info = receipt.info();
        let pid = info.packet_id;
        let tx = self.db.begin_write()?;
        let mut change = Change::default();
        {
            let mut receipts = tx.open_table(RECEIPTS)?;
            if receipts.get(pid.as_slice())?.is_none() {
                receipts.insert(pid.as_slice(), receipt.encode().as_slice())?;
                tx.open_table(EXPIRY)?
                    .insert(expiry_key(info.expires_at, &pid).as_slice(), ())?;
            }
            let bytes = fragment.to_bytes();
            change.fragments = 1;
            change.fragment_bytes = bytes.len() as i64;
            let key = fragment_key(&pid, fragment.index);
            let mut fragments = tx.open_table(FRAGMENTS)?;
            let old = fragments.insert(key.as_slice(), bytes.as_slice())?;
            if let Some(old) = old {
                change.fragments = 0;
                change.fragment_bytes -= old.value().len() as i64;
            }
        }
        self.commit(tx, change)
    }

    /// The receipt of a packet, if held.
    pub fn receipt(&self, packet_id: &Digest32) -> Result<Option<AnyReceipt>> {
        let tx = self.db.begin_read()?;
        let t = tx.open_table(RECEIPTS)?;
        let v = t.get(packet_id.as_slice())?;
        Ok(v.and_then(|v| AnyReceipt::from_bytes(v.value()).ok()))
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

    fn remove_packet(
        tx: &redb::WriteTransaction,
        packet_id: &Digest32,
        change: &mut Change,
    ) -> Result<u64> {
        let mut fragments = tx.open_table(FRAGMENTS)?;
        let lo = fragment_key(packet_id, 0);
        let hi = fragment_key(packet_id, u16::MAX);
        let mut removed = 0u64;
        fragments.retain_in(lo.as_slice()..=hi.as_slice(), |_, v| {
            removed += 1;
            change.fragment_bytes -= v.len() as i64;
            false
        })?;
        change.fragments -= removed as i64;
        let mut receipts = tx.open_table(RECEIPTS)?;
        if let Some(r) = receipts.remove(packet_id.as_slice())? {
            if let Ok(r) = AnyReceipt::from_bytes(r.value()) {
                tx.open_table(EXPIRY)?
                    .remove(expiry_key(r.info().expires_at, packet_id).as_slice())?;
            }
        }
        Ok(removed)
    }

    /// Deletes every fragment and the receipt of a collected packet, and keeps a
    /// tombstone until `expires_at`. Returns the number of fragments removed.
    pub fn collect(&self, packet_id: &Digest32, expires_at: u64) -> Result<u64> {
        let tx = self.db.begin_write()?;
        let mut change = Change::default();
        let removed = Self::remove_packet(&tx, packet_id, &mut change)?;
        tx.open_table(TOMBSTONES)?
            .insert(packet_id.as_slice(), expires_at)?;
        tx.open_table(EXPIRY)?
            .insert(expiry_key(expires_at, packet_id).as_slice(), ())?;
        self.commit(tx, change)?;
        Ok(removed)
    }

    /// Deletes every packet and tombstone whose `expires_at` is at or before `now`.
    /// Returns the number of packets swept.
    pub fn sweep(&self, now: u64) -> Result<u64> {
        let tx = self.db.begin_write()?;
        let mut change = Change::default();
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
            Self::remove_packet(&tx, pid, &mut change)?;
            tx.open_table(TOMBSTONES)?.remove(pid.as_slice())?;
            tx.open_table(EXPIRY)?.remove(key.as_slice())?;
        }
        Self::sweep_inbox(&tx, now, &mut change)?;
        Self::sweep_sealed(&tx, now, &mut change)?;
        self.commit(tx, change)?;
        Ok(due.len() as u64)
    }

    /// Deletes expired one-time keys, and the certificates of devices without
    /// keys: whoever stops using this node leaves nothing behind. It walks every
    /// key, so it is for once in a while.
    pub fn sweep_directory(&self, now: u64) -> Result<()> {
        let tx = self.db.begin_write()?;
        let mut change = Change::default();
        {
            let mut devices = HashSet::new();
            tx.open_table(PREKEYS)?.retain(|k, v| {
                let keep = u64::from_be_bytes(v[..8].try_into().expect("8 bytes")) > now;
                if keep {
                    devices.insert(k[..52].to_vec());
                } else {
                    change.directory_bytes -= v.len() as i64;
                }
                keep
            })?;
            tx.open_table(CERTIFICATES)?.retain(|k, v| {
                let keep = devices.contains(k);
                if !keep {
                    change.directory_bytes -= v.len() as i64;
                }
                keep
            })?;
        }
        self.commit(tx, change)
    }

    /// Stores one-time keys of a device, its certificate (if linked), and drops
    /// expired keys of that device. `keys` are `(kind, id, expires_at, KLPR)`.
    /// Keeps at most `max_per_kind` keys per kind, and of a last-resort kind only
    /// the one that expires last; returns how many were stored.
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
        let mut change = Change::default();
        {
            if let Some(c) = certificate {
                let mut t = tx.open_table(CERTIFICATES)?;
                let old = t.insert(device_prefix(account, device).as_slice(), c)?;
                change.directory_bytes += c.len() as i64;
                change.directory_bytes -= old.map_or(0, |o| o.value().len()) as i64;
            }
            let mut t = tx.open_table(PREKEYS)?;
            let lo = prekey_key(account, device, 0, &[0; 32]);
            let hi = prekey_key(account, device, 0xff, &[0xff; 32]);
            t.retain_in(lo.as_slice()..=hi.as_slice(), |_, v| {
                let keep = u64::from_be_bytes(v[..8].try_into().expect("8 bytes")) > now;
                if !keep {
                    change.directory_bytes -= v.len() as i64;
                }
                keep
            })?;
            for (kind, id, expires_at, bytes) in keys {
                let lo = prekey_key(account, device, *kind, &[0; 32]);
                let hi = prekey_key(account, device, *kind, &[0xff; 32]);
                if is_last_resort(*kind) {
                    let mut newer = false;
                    t.retain_in(lo.as_slice()..=hi.as_slice(), |_, v| {
                        let until = u64::from_be_bytes(v[..8].try_into().expect("8 bytes"));
                        let keep = until > *expires_at;
                        newer |= keep;
                        if !keep {
                            change.directory_bytes -= v.len() as i64;
                        }
                        keep
                    })?;
                    if newer {
                        continue;
                    }
                }
                let held = t.range(lo.as_slice()..=hi.as_slice())?.count();
                if held >= max_per_kind {
                    continue;
                }
                let mut v = expires_at.to_be_bytes().to_vec();
                v.extend_from_slice(bytes);
                let key = prekey_key(account, device, *kind, id);
                let old = t.insert(key.as_slice(), v.as_slice())?;
                change.directory_bytes += v.len() as i64;
                match old {
                    Some(old) => change.directory_bytes -= old.value().len() as i64,
                    None => stored += 1,
                }
            }
        }
        self.commit(tx, change)?;
        Ok(stored)
    }

    /// Removes and returns one unexpired key of `kind` from each device of `account`.
    /// For a device with none left, returns its key of kind `last`, which stays.
    /// `last` must be greater than `kind`.
    pub fn take_prekeys(
        &self,
        account: &[u8; 20],
        kind: u8,
        last: u8,
        now: u64,
    ) -> Result<Vec<Taken>> {
        let tx = self.db.begin_write()?;
        let mut out = Vec::new();
        let mut change = Change::default();
        {
            let mut t = tx.open_table(PREKEYS)?;
            let certs = tx.open_table(CERTIFICATES)?;
            let mut lo = [0u8; 85];
            lo[..20].copy_from_slice(account);
            let mut hi = [0xffu8; 85];
            hi[..20].copy_from_slice(account);
            // Walk the account's keys in order: device by device, kind by kind.
            // A device's last resort comes after its keys of `kind`.
            let mut chosen: Vec<(Vec<u8>, Vec<u8>, Digest32)> = Vec::new();
            let mut expired = Vec::new();
            let mut last_device: Option<Digest32> = None;
            for item in t.range(lo.as_slice()..=hi.as_slice())? {
                let (k, v) = item?;
                let (k, v) = (k.value(), v.value());
                let device: Digest32 = k[20..52].try_into().expect("32 bytes");
                if (k[52] != kind && k[52] != last) || last_device == Some(device) {
                    continue;
                }
                if u64::from_be_bytes(v[..8].try_into().expect("8 bytes")) <= now {
                    change.directory_bytes -= v.len() as i64;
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
                if k[52] == kind {
                    change.directory_bytes -= 8 + bytes.len() as i64;
                    t.remove(k.as_slice())?;
                }
                let cert = certs
                    .get(device_prefix(account, &device).as_slice())?
                    .map(|c| c.value().to_vec())
                    .unwrap_or_default();
                out.push((cert, bytes));
            }
        }
        self.commit(tx, change)?;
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
        let mut change = Change::default();
        {
            let mut t = tx.open_table(INBOX)?;
            if t.get(key.as_slice())?.is_none() {
                let lo = inbox_key(account, 0, &[0; 32]);
                let hi = inbox_key(account, u64::MAX, &[0xff; 32]);
                if t.range(lo.as_slice()..=hi.as_slice())?.count() >= max {
                    return Ok(false);
                }
                let bytes = receipt.to_bytes();
                t.insert(key.as_slice(), bytes.as_slice())?;
                change.directory_bytes = bytes.len() as i64;
                let mut e = r.expires_at.to_be_bytes().to_vec();
                e.extend_from_slice(&key);
                tx.open_table(INBOX_EXPIRY)?.insert(e.as_slice(), ())?;
            }
        }
        self.commit(tx, change)?;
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
        page(&t, &from, &hi, limit)
    }

    /// Deletes inbox entries whose receipts expired at or before `now`.
    fn sweep_inbox(tx: &redb::WriteTransaction, now: u64, change: &mut Change) -> Result<u64> {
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
            if let Some(v) = inbox.remove(&k[8..])? {
                change.directory_bytes -= v.value().len() as i64;
            }
            expiry.remove(k.as_slice())?;
        }
        Ok(due.len() as u64)
    }

    /// Puts a sealed notice in its inbox, unless the inbox holds `max` entries.
    /// Returns false when full.
    pub fn put_sealed(&self, notice: &SealedNotice, max: usize) -> Result<bool> {
        let info = notice.receipt.info;
        let (kind, inbox) = (notice.kind, &notice.inbox);
        let key = sealed_key(kind, inbox, (info.created_at, info.packet_id));
        let tx = self.db.begin_write()?;
        let mut change = Change::default();
        {
            let mut t = tx.open_table(SEALED_INBOX)?;
            if t.get(key.as_slice())?.is_none() {
                let lo = sealed_key(kind, inbox, (0, [0; 32]));
                let hi = sealed_key(kind, inbox, (u64::MAX, [0xff; 32]));
                if t.range(lo.as_slice()..=hi.as_slice())?.count() >= max {
                    return Ok(false);
                }
                let bytes = notice.to_bytes();
                t.insert(key.as_slice(), bytes.as_slice())?;
                change.directory_bytes = bytes.len() as i64;
                let expiry = [&info.expires_at.to_be_bytes()[..], &key].concat();
                tx.open_table(SEALED_EXPIRY)?
                    .insert(expiry.as_slice(), ())?;
                let by_packet = [&info.packet_id[..], &key].concat();
                tx.open_table(SEALED_PACKETS)?
                    .insert(by_packet.as_slice(), ())?;
            }
        }
        self.commit(tx, change)?;
        Ok(true)
    }

    /// As [`Self::inbox`], of a sealed inbox.
    pub fn sealed_inbox(
        &self,
        kind: InboxKind,
        inbox: &Digest32,
        after: (u64, Digest32),
        limit: usize,
    ) -> Result<(Vec<Vec<u8>>, bool)> {
        let tx = self.db.begin_read()?;
        let t = tx.open_table(SEALED_INBOX)?;
        let from = sealed_key(kind, inbox, after);
        let hi = sealed_key(kind, inbox, (u64::MAX, [0xff; 32]));
        page(&t, &from, &hi, limit)
    }

    /// Deletes the packet of `claim` and its notices, if the claim is theirs.
    /// Returns whether there was any.
    pub fn collect_sealed(&self, claim: &Claim) -> Result<bool> {
        let id = &claim.packet_id;
        let held = match self.receipt(id)? {
            Some(AnyReceipt::Sealed(r)) if claim.matches(&r) => {
                self.collect(id, r.info.expires_at)?;
                true
            }
            _ => false,
        };
        let tx = self.db.begin_write()?;
        let mut change = Change::default();
        let mut mine = Vec::new();
        {
            let mut inbox = tx.open_table(SEALED_INBOX)?;
            let lo = [&id[..], &[0; 73]].concat();
            let hi = [&id[..], &[0xff; 73]].concat();
            for item in tx
                .open_table(SEALED_PACKETS)?
                .range(lo.as_slice()..=hi.as_slice())?
            {
                let key = item?.0.value()[32..].to_vec();
                let notice = inbox.get(key.as_slice())?;
                let notice = notice.and_then(|v| SealedNotice::from_bytes(v.value()).ok());
                if let Some(n) = notice.filter(|n| claim.matches(&n.receipt)) {
                    mine.push((n.receipt.info.expires_at, key));
                }
            }
            for (expires_at, key) in &mine {
                Self::remove_notice(&tx, &mut inbox, *expires_at, key, &mut change)?;
            }
        }
        self.commit(tx, change)?;
        Ok(held || !mine.is_empty())
    }

    fn remove_notice(
        tx: &redb::WriteTransaction,
        inbox: &mut redb::Table<'_, &'static [u8], &'static [u8]>,
        expires_at: u64,
        key: &[u8],
        change: &mut Change,
    ) -> Result<()> {
        if let Some(v) = inbox.remove(key)? {
            change.directory_bytes -= v.value().len() as i64;
        }
        let expiry = [&expires_at.to_be_bytes()[..], key].concat();
        tx.open_table(SEALED_EXPIRY)?.remove(expiry.as_slice())?;
        let by_packet = [&key[41..], key].concat();
        tx.open_table(SEALED_PACKETS)?
            .remove(by_packet.as_slice())?;
        Ok(())
    }

    /// Deletes sealed notices that expired at or before `now`.
    fn sweep_sealed(tx: &redb::WriteTransaction, now: u64, change: &mut Change) -> Result<()> {
        let mut due = Vec::new();
        {
            let t = tx.open_table(SEALED_EXPIRY)?;
            let hi = [&now.to_be_bytes()[..], &[0xff; 73]].concat();
            for item in t.range(..=hi.as_slice())? {
                due.push(item?.0.value().to_vec());
            }
        }
        let mut inbox = tx.open_table(SEALED_INBOX)?;
        for k in &due {
            let at = u64::from_be_bytes(k[..8].try_into().expect("8 bytes"));
            Self::remove_notice(tx, &mut inbox, at, &k[8..], change)?;
        }
        Ok(())
    }

    /// Every stored value and its key, table by table, to check what this node
    /// could tell about the people who use it.
    pub fn dump(&self) -> Result<Vec<Item>> {
        let tx = self.db.begin_read()?;
        let mut out = Vec::new();
        for (name, table) in [
            ("receipts", RECEIPTS),
            ("fragments", FRAGMENTS),
            ("certificates", CERTIFICATES),
            ("prekeys", PREKEYS),
            ("inbox", INBOX),
            ("sealed_inbox", SEALED_INBOX),
        ] {
            for item in tx.open_table(table)?.iter()? {
                let (k, v) = item?;
                out.push((name, k.value().to_vec(), v.value().to_vec()));
            }
        }
        Ok(out)
    }

    /// Totals.
    pub fn stats(&self) -> Result<Stats> {
        let tx = self.db.begin_read()?;
        let held = self.held();
        Ok(Stats {
            packets: tx.open_table(RECEIPTS)?.len()?,
            fragments: held.fragments,
            bytes: held.fragment_bytes,
            tombstones: tx.open_table(TOMBSTONES)?.len()?,
        })
    }
}
