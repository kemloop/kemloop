//! Automatic delivery (spec/05 §7, ADR 0011): publishing one-time keys, sending
//! to every device of an account, and reading the inbox.
//!
//! Each device keeps a few one-time receive keys on each of its account's
//! directory nodes. A sender takes one key per device of the recipient, sends
//! one packet per device, and puts each receipt in the recipient's inbox. A
//! device reads the inbox after the position it saved (`inbox.pos`), collects
//! the packets encrypted to its own keys, and tops its keys up.

use std::fs;

use mailbox_node::client::{ClientError, TakenKey};
use mailbox_node::{Client, PeerId};
use packet::{Digest32, Prekey, PrekeyKind, Receipt, SignedPrekey};
use pq_crypto::{Address, PublicKey};

use crate::account::{io_err, Account, AccountError, Collected, Result, Sent};
use crate::incoming;
use crate::messenger::KEY_PACKAGES_LOW;
use crate::missing;

/// How long a published key stays usable.
pub const PREKEY_TTL_SECS: u64 = 30 * 86400;
/// Receive keys a device keeps on each directory node.
pub const RECEIVE_KEYS_PER_NODE: u16 = 10;
/// Below this many on a node, a device publishes more.
pub const RECEIVE_KEYS_LOW: u16 = 4;

const INBOX_POSITION: &str = "inbox.pos";
/// How far before the saved position a device reads its inbox again. Entries
/// are ordered by the sender's `created_at`, so one created a little earlier
/// than the last one handled (another sender's clock, the same second) can
/// arrive later; nodes refuse to notify receipts older than 15 minutes
/// (spec/05 §7.3), so re-reading 30 minutes finds every one.
pub const INBOX_LOOKBACK_SECS: u64 = 30 * 60;

/// One packet sent to one device of the recipient.
#[derive(Debug)]
pub struct Delivered {
    /// The packet and its receipt.
    pub sent: Sent,
    /// How many of the recipient's directory nodes accepted the receipt.
    pub notified: usize,
}

/// What a check of the inbox did.
#[derive(Debug, Default)]
pub struct InboxRun {
    /// Packets collected: new ones, oldest first, and then those that were missing.
    pub collected: Vec<Collected>,
    /// Receipts for other devices of the account, skipped.
    pub skipped: usize,
    /// Receive keys published to top up the directory nodes.
    pub published: usize,
    /// Receipts left for the next run because the network failed (at least this many).
    pub pending: usize,
    /// Packets announced that no node has now. They are looked for again until
    /// they expire, and do not hold back the others.
    pub missing: usize,
    /// The fewest MLS key packages this device has left on any directory node.
    pub key_packages_left: u16,
    /// Whether this run may publish keys (see [`Account::receive`] in the background).
    pub(crate) may_publish: bool,
    /// The directory nodes that need this device's last-resort keys.
    pub(crate) without_last_keys: Vec<PeerId>,
}

/// Too few nodes answered with a piece of the packet.
fn not_found(e: &AccountError) -> bool {
    use ClientError::NotEnoughFragments;
    matches!(e, AccountError::Network(NotEnoughFragments { .. }))
}

/// The network failed. A packet that was fetched and does not match its receipt
/// is not that: it never will.
fn network(e: &AccountError) -> bool {
    matches!(e, AccountError::Network(n) if !matches!(n, ClientError::Packet(_)))
}

async fn online(client: &Client) -> bool {
    client.connected_nodes().await.is_ok_and(|n| n > 0)
}

impl Account {
    /// Signs `payloads` of `kind` as published keys of this device.
    pub fn sign_prekeys(
        &self,
        kind: PrekeyKind,
        payloads: Vec<Vec<u8>>,
        now: u64,
    ) -> Result<Vec<SignedPrekey>> {
        payloads
            .into_iter()
            .map(|payload| {
                Ok(Prekey {
                    kind,
                    account: self.address(),
                    device_key: self.identity_key().verifying_key(),
                    created_at: now,
                    expires_at: now + PREKEY_TTL_SECS,
                    payload,
                }
                .sign(self.identity_key())?)
            })
            .collect()
    }

    /// Creates `n` one-time receive keys (kept on disk) and signs their public parts.
    fn new_receive_prekeys(&self, n: u16, now: u64) -> Result<Vec<SignedPrekey>> {
        let mut payloads = Vec::with_capacity(n as usize);
        for _ in 0..n {
            payloads.push(self.new_receive_key()?.to_bytes());
        }
        self.sign_prekeys(PrekeyKind::ReceiveKey, payloads, now)
    }

    /// Publishes [`RECEIVE_KEYS_PER_NODE`] new receive keys on each directory
    /// node of this account. Returns how many were published.
    pub async fn publish_receive_keys(&self, client: &Client, now: u64) -> Result<usize> {
        let mut published = 0;
        for peer in client.directory_nodes(&self.address()).await? {
            let keys = self.new_receive_prekeys(RECEIVE_KEYS_PER_NODE, now)?;
            client
                .publish_prekeys(peer, self.device_certificate(), &keys)
                .await?;
            published += keys.len();
        }
        Ok(published)
    }

    /// Publishes other one-time keys (for example MLS key packages) on the
    /// directory nodes, spread so that each node holds different ones. Nodes that
    /// do not answer are skipped; it fails only if no node took any.
    pub async fn publish_prekeys(&self, client: &Client, keys: &[SignedPrekey]) -> Result<()> {
        let nodes = client.directory_nodes(&self.address()).await?;
        let mut failed = None;
        let mut published = false;
        for (i, peer) in nodes.iter().enumerate() {
            let share: Vec<SignedPrekey> =
                keys.iter().skip(i).step_by(nodes.len()).cloned().collect();
            if share.is_empty() {
                continue;
            }
            match client
                .publish_prekeys(*peer, self.device_certificate(), &share)
                .await
            {
                Ok(()) => published = true,
                Err(e) => failed = Some(e),
            }
        }
        match failed {
            Some(e) if !published => Err(e.into()),
            _ => Ok(()),
        }
    }

    /// Sends `data` to every device of `recipient` that has a receive key
    /// published, and puts each receipt in the recipient's inbox. An empty
    /// result means the recipient has no keys available right now.
    pub async fn send_to(
        &self,
        client: &Client,
        recipient: Address,
        data: &[u8],
        now: u64,
    ) -> Result<Vec<Delivered>> {
        let keys = client
            .take_prekeys(&recipient, PrekeyKind::ReceiveKey, now)
            .await?;
        let mut out = Vec::with_capacity(keys.len());
        for TakenKey { key, .. } in keys {
            let pk = PublicKey::from_bytes(&key.prekey.payload)?;
            let sent = self.send(client, recipient, &pk, data, now).await?;
            let notified = client.notify(&sent.receipt).await?;
            if notified == 0 {
                // Without a receipt in the inbox nobody would ever collect it.
                return Err(ClientError::Network("no inbox took the receipt".into()).into());
            }
            out.push(Delivered { sent, notified });
        }
        Ok(out)
    }

    /// The saved inbox position: the last receipt handled.
    fn inbox_position(&self) -> (u64, Digest32) {
        match fs::read(self.dir().join(INBOX_POSITION)) {
            Ok(b) if b.len() == 40 => (
                u64::from_be_bytes(b[..8].try_into().expect("8 bytes")),
                b[8..].try_into().expect("32 bytes"),
            ),
            _ => (0, [0; 32]),
        }
    }

    fn save_inbox_position(&self, pos: (u64, Digest32)) -> Result<()> {
        let path = self.dir().join(INBOX_POSITION);
        let tmp = self.dir().join(format!("{INBOX_POSITION}.tmp"));
        let mut b = pos.0.to_be_bytes().to_vec();
        b.extend_from_slice(&pos.1);
        fs::write(&tmp, b).map_err(io_err(&tmp))?;
        fs::rename(&tmp, &path).map_err(io_err(&path))
    }

    /// Reads the inbox from [`INBOX_LOOKBACK_SECS`] before the saved position,
    /// collects every packet encrypted to this device's keys that it still
    /// holds (a collected packet's key is deleted, so nothing is collected
    /// twice), skips those for other devices, and tops up the receive keys on
    /// nodes that run low. The position only moves past a packet once it is
    /// collected, known not to be for this device, or set aside because no node
    /// has it now ([`InboxRun::missing`]).
    pub async fn check_inbox(&self, client: &Client, now: u64) -> Result<InboxRun> {
        self.read_inbox(client, now, false, false).await
    }

    /// [`Account::check_inbox`], also without the user (`background`). With
    /// `keep`, every packet stays in `incoming/` until it is forgotten there.
    pub(crate) async fn read_inbox(
        &self,
        client: &Client,
        now: u64,
        background: bool,
        keep: bool,
    ) -> Result<InboxRun> {
        let mut run = InboxRun::default();
        let saved = self.inbox_position();
        let mut pos = (saved.0.saturating_sub(INBOX_LOOKBACK_SECS), [0; 32]);
        let mut newest = saved;
        let mut low_nodes = Vec::new();
        let mut first_page = true;
        let save = |r: &Receipt, data: &[u8]| match keep {
            true => incoming::keep(self.dir(), r.created_at, &r.packet_id, data),
            false => Ok(()),
        };
        'pages: loop {
            let page = client
                .inbox(
                    self.identity_key(),
                    self.device_certificate(),
                    &self.address(),
                    pos,
                    now,
                )
                .await?;
            if first_page {
                first_page = false;
                run.key_packages_left = page
                    .prekeys_left
                    .iter()
                    .map(|(_, left)| left.get(1).copied().unwrap_or(0))
                    .min()
                    .unwrap_or(0);
                low_nodes = page
                    .prekeys_left
                    .iter()
                    .filter(|(_, left)| left.first().copied().unwrap_or(0) < RECEIVE_KEYS_LOW)
                    .map(|(peer, _)| *peer)
                    .collect();
                let peers: Vec<_> = page.prekeys_left.iter().map(|(peer, _)| *peer).collect();
                run.without_last_keys = self.without_last_keys(&page.prekeys_left, now);
                let cleaned = self.clean_old_keys(client, &peers, now).await?;
                if !cleaned.is_empty() {
                    run.key_packages_left = 0;
                    low_nodes.extend(cleaned);
                    low_nodes.sort();
                    low_nodes.dedup();
                }
            }
            for (i, receipt) in page.receipts.iter().enumerate() {
                let r = &receipt.receipt;
                let at = (r.created_at, r.packet_id);
                if self.has_collected(&r.packet_id) || missing::has(self.dir(), &r.packet_id) {
                    // Read again from the look-back window.
                } else if !self.holds_receive_key(&r.receive_key) {
                    // Entries re-read from the look-back window were counted before.
                    if at > saved {
                        run.skipped += 1;
                        self.saw_other_device()?;
                    }
                } else {
                    match self
                        .collect_and(client, receipt, now, |data| save(r, data))
                        .await
                    {
                        Ok(c) => run.collected.push(c),
                        // Nothing was deleted: it is tried again.
                        Err(e @ AccountError::Io(..)) => return Err(e),
                        Err(e) if not_found(&e) && online(client).await => {
                            missing::add(self.dir(), receipt, now)?;
                        }
                        Err(e) if network(&e) => {
                            run.pending = page.receipts.len() - i;
                            break 'pages;
                        }
                        // A packet that cannot be opened will never open: move on.
                        Err(_) => run.skipped += 1,
                    }
                }
                pos = at;
                if at > newest {
                    newest = at;
                    self.save_inbox_position(newest)?;
                }
            }
            if !page.more || page.receipts.is_empty() {
                break;
            }
        }
        let (missing, due) = missing::due(self.dir(), now)?;
        run.missing = missing;
        // After the new ones, so that they never wait for these.
        let due = if run.pending == 0 { due } else { Vec::new() };
        for m in due {
            let r = &m.receipt.receipt;
            if self.holds_receive_key(&r.receive_key) && !self.has_collected(&r.packet_id) {
                match self
                    .collect_and(client, &m.receipt, now, |data| save(r, data))
                    .await
                {
                    Ok(c) => run.collected.push(c),
                    Err(e @ AccountError::Io(..)) => return Err(e),
                    Err(e) if not_found(&e) => {
                        m.tried(self.dir(), now)?;
                        continue;
                    }
                    Err(e) if network(&e) => break,
                    Err(_) => run.skipped += 1,
                }
            }
            missing::remove(self.dir(), &r.packet_id)?;
            run.missing -= 1;
        }
        let low = !low_nodes.is_empty()
            || !run.without_last_keys.is_empty()
            || run.key_packages_left < KEY_PACKAGES_LOW;
        run.may_publish = !background || self.may_top_up(low, now)?;
        if !run.may_publish {
            return Ok(run);
        }
        for peer in low_nodes {
            let keys = self.new_receive_prekeys(RECEIVE_KEYS_PER_NODE, now)?;
            if client
                .publish_prekeys(peer, self.device_certificate(), &keys)
                .await
                .is_ok()
            {
                run.published += keys.len();
            }
        }
        Ok(run)
    }
}
