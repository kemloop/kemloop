//! Finding the open network without knowing any node (`spec/05` §10).
//!
//! The directory of [`crate::outside`] keeps one small signed record per key.
//! A network has [`SLOTS`] *entry slots* there, with keys that anyone derives
//! from its name and the time. Nodes that offer themselves to the network write
//! their peer id in a free slot, and refresh it while they are on. A device
//! that starts for the first time reads the slots, connects to those nodes, and
//! learns the rest of the network from them. No server of the project takes
//! part, and nobody copies addresses.
//!
//! Anyone can write in the slots too, so an entry is a hint and not a proof of
//! anything: messages are encrypted before they reach a node.

use iroh::address_lookup::PkarrRelayClient;
use iroh::{Endpoint, SecretKey};
use iroh_dns::pkarr::SignedPacket;
use libp2p::{identity, PeerId};
use sha3::{Digest, Sha3_256};

use crate::outside::{endpoint_id, Bridges};

/// The name of the global Kemloop network.
pub const GLOBAL: &str = "global";
/// Entry slots of a network. A few entries are enough: any node knows the others.
pub const SLOTS: u8 = 8;
/// The keys of the slots change every hour, so that nobody can block one for long.
pub const PERIOD_SECS: u64 = 3600;
/// An entry not refreshed for this long belongs to a node that is off.
pub const FRESH_SECS: u64 = 30 * 60;
/// Tolerated clock difference for an entry from the future.
const SKEW_SECS: u64 = 300;
/// The name of the TXT record.
const RECORD: &str = "_kemloop";
const DOMAIN: &[u8] = b"kemloop/entry/v1";

/// The key pair of a slot: `SHA3-256("kemloop/entry/v1" ‖ network ‖ period u64 ‖ slot u8)`
/// is its Ed25519 seed. Everyone can derive it, on purpose.
fn slot_key(network: &str, period: u64, slot: u8) -> SecretKey {
    let mut h = Sha3_256::new();
    h.update(DOMAIN);
    h.update(network.as_bytes());
    h.update(period.to_be_bytes());
    h.update([slot]);
    SecretKey::from_bytes(&h.finalize().into())
}

fn signed_part(slot: &SecretKey, node: &[u8], time: u64) -> Vec<u8> {
    [
        DOMAIN,
        slot.public().as_bytes().as_slice(),
        node,
        &time.to_be_bytes(),
    ]
    .concat()
}

/// The text of an entry: `1 ` and, in hex, `node key(32) ‖ time u64 ‖ signature(64)`.
/// The node signs it, so that nobody offers a node that did not ask for it.
fn entry(keypair: &identity::Keypair, slot: &SecretKey, time: u64) -> Option<String> {
    let node = keypair.public().try_into_ed25519().ok()?.to_bytes();
    let signature = keypair.sign(&signed_part(slot, &node, time)).ok()?;
    let bytes = [node.as_slice(), &time.to_be_bytes(), &signature].concat();
    Some(format!("1 {}", hex::encode(bytes)))
}

/// The node of an entry, if it is well signed and recent.
fn read_entry(text: &str, slot: &SecretKey, now: u64) -> Option<PeerId> {
    let bytes = hex::decode(text.strip_prefix("1 ")?).ok()?;
    if bytes.len() != 32 + 8 + 64 {
        return None;
    }
    let (node, rest) = bytes.split_at(32);
    let (time, signature) = rest.split_at(8);
    let time = u64::from_be_bytes(time.try_into().ok()?);
    if time > now.saturating_add(SKEW_SECS) || time.saturating_add(FRESH_SECS) < now {
        return None;
    }
    let key: identity::PublicKey = identity::ed25519::PublicKey::try_from_bytes(node)
        .ok()?
        .into();
    let peer = key.to_peer_id();
    let good = key.verify(&signed_part(slot, node, time), signature);
    // The transport must be able to use the key as well.
    (good && endpoint_id(&peer).is_some()).then_some(peer)
}

/// The entry slots of one network.
#[derive(Clone)]
pub(crate) struct Entries {
    directory: PkarrRelayClient,
    network: String,
}

impl Entries {
    /// `None` if `bridges` names no open network.
    pub(crate) fn new(endpoint: &Endpoint, bridges: &Bridges) -> Option<Self> {
        let network = bridges.network.clone()?;
        let directory = PkarrRelayClient::new(
            bridges.directory.parse().ok()?,
            endpoint.tls_config().clone(),
            endpoint.dns_resolver().ok()?.clone(),
        );
        Some(Self { directory, network })
    }

    /// The node in each slot of a period.
    async fn read(&self, period: u64, now: u64) -> Vec<Option<PeerId>> {
        let slots = (0..SLOTS).map(|i| async move {
            let key = slot_key(&self.network, period, i);
            let record = self.directory.resolve(key.public()).await.ok()?;
            let texts = record.txt_records(RECORD);
            texts.iter().find_map(|t| read_entry(t, &key, now))
        });
        futures::future::join_all(slots).await
    }

    /// Nodes that offer an entry to the network now.
    pub(crate) async fn find(&self, now: u64) -> Vec<PeerId> {
        let period = now / PERIOD_SECS;
        let mut found: Vec<PeerId> = self.read(period, now).await.into_iter().flatten().collect();
        if found.is_empty() {
            // The hour just changed and the nodes have not written yet.
            let before = self.read(period.saturating_sub(1), now).await;
            found = before.into_iter().flatten().collect();
        }
        found.sort();
        found.dedup();
        found
    }

    /// Offers this node as an entry, if there is a free slot or it already has
    /// one. When all are taken the network has entries enough.
    pub(crate) async fn offer(&self, keypair: &identity::Keypair, now: u64) {
        let own = keypair.public().to_peer_id();
        let period = now / PERIOD_SECS;
        let slots = self.read(period, now).await;
        // Nodes that start at once do not all go for the first free slot.
        let first = own.to_bytes().last().map_or(0, |b| usize::from(*b));
        let slot = slots
            .iter()
            .position(|p| *p == Some(own))
            .or_else(|| {
                (0..slots.len())
                    .map(|i| (first + i) % slots.len())
                    .find(|i| slots[*i].is_none())
            })
            .and_then(|i| u8::try_from(i).ok());
        let Some(slot) = slot else { return };
        let key = slot_key(&self.network, period, slot);
        let Some(text) = entry(keypair, &key, now) else {
            return;
        };
        let record = match SignedPacket::from_txt_strings(&key, RECORD, [text], 300) {
            Ok(r) => r,
            Err(e) => return tracing::warn!(%e, "the entry was not written"),
        };
        match self.directory.publish(&record).await {
            Ok(()) => tracing::debug!(slot, "offered as an entry to the network"),
            Err(e) => tracing::warn!(%e, "the entry was not published"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_signed_recent_and_tied_to_their_slot() {
        let now = 1_800_000_000;
        let node = identity::Keypair::generate_ed25519();
        let slot = slot_key("test", now / PERIOD_SECS, 3);
        let text = entry(&node, &slot, now).unwrap();
        assert!(text.len() <= 255, "one TXT string");
        let peer = node.public().to_peer_id();
        assert_eq!(read_entry(&text, &slot, now), Some(peer));
        assert_eq!(read_entry(&text, &slot, now + FRESH_SECS), Some(peer));
        assert_eq!(read_entry(&text, &slot, now + FRESH_SECS + 1), None);
        assert_eq!(read_entry(&text, &slot, now - SKEW_SECS - 1), None);
        // Copied to another slot, network or hour, or altered.
        for other in [
            slot_key("test", now / PERIOD_SECS, 4),
            slot_key("other", now / PERIOD_SECS, 3),
            slot_key("test", now / PERIOD_SECS + 1, 3),
        ] {
            assert_eq!(read_entry(&text, &other, now), None);
        }
        let mut forged = text.clone().into_bytes();
        forged[2] = if forged[2] == b'0' { b'1' } else { b'0' };
        assert_eq!(
            read_entry(&String::from_utf8(forged).unwrap(), &slot, now),
            None
        );
        assert_eq!(read_entry("1 00", &slot, now), None);
        assert_eq!(read_entry("hello", &slot, now), None);
    }

    /// Fixes the derivation, which other implementations must follow.
    #[test]
    fn slot_keys_do_not_change() {
        let key = slot_key(GLOBAL, 500_000, 0);
        assert_eq!(
            hex::encode(key.public().as_bytes()),
            "c51715f0c60f5b2cf255686337055a5480edb46d8d6e496f3ed49c54aaad0094"
        );
    }
}
