//! A packet announced to this device, in any of the three ways it can be
//! (spec/05 §7.3 and §12), and how to open it.

use std::fs;
use std::path::PathBuf;

use packet::sealed::{
    account_inbox, open_first_contact, unpad, ConversationSecret, InboxKind, SEALED_NOTICE_MAGIC,
};
use packet::{Digest32, InboxEntry, PacketInfo, PacketReceipt, SealedNotice, SignedReceipt};
use pq_crypto::{envelope, SecretKey};

use crate::account::{io_err, Account, AccountError, Result};

/// Length of an encoded notice, which the secret follows in [`Arrival::encode`].
const NOTICE_LEN: usize = 201;

/// What a receipt or a notice says, and what is needed to open the packet.
#[derive(Clone, Debug)]
pub(crate) enum Arrival {
    /// With a receipt that names the sender and this account.
    Signed(Box<SignedReceipt>),
    /// Sealed, in this account's inbox: a first contact.
    FirstContact(SealedNotice),
    /// Sealed, in an inbox of a conversation.
    Conversation(ConversationSecret, SealedNotice),
}

/// The secret that opens an arrival.
pub(crate) enum Opener {
    /// A receive key, and its file if it is a one-time key.
    Key(Box<SecretKey>, PathBuf),
    /// That of a conversation.
    Shared([u8; 32]),
}

impl From<InboxEntry> for Arrival {
    fn from(entry: InboxEntry) -> Self {
        match entry {
            InboxEntry::Signed(r) => Self::Signed(r),
            InboxEntry::Sealed(n) => Self::FirstContact(n),
        }
    }
}

impl Arrival {
    /// The packet announced.
    pub(crate) fn info(&self) -> PacketInfo {
        match self {
            Self::Signed(r) => r.info(),
            Self::FirstContact(n) | Self::Conversation(_, n) => n.receipt.info,
        }
    }

    /// The fingerprint of the receive key that it needs, if any.
    fn receive_key(&self) -> Option<&Digest32> {
        match self {
            Self::Signed(r) => Some(&r.receipt.receive_key),
            Self::FirstContact(n) => Some(&n.receive_key),
            Self::Conversation(..) => None,
        }
    }

    /// For a file of this device: `KLRC`, `KLSN` or `KLSN ‖ secret(32)`.
    pub(crate) fn encode(&self) -> Vec<u8> {
        match self {
            Self::Signed(r) => r.to_bytes(),
            Self::FirstContact(n) => n.to_bytes(),
            Self::Conversation(secret, n) => [&n.to_bytes()[..], &secret.0].concat(),
        }
    }

    /// Parses [`Self::encode`].
    pub(crate) fn decode(bytes: &[u8]) -> Option<Self> {
        if !bytes.starts_with(&SEALED_NOTICE_MAGIC) {
            return Some(Self::Signed(Box::new(
                SignedReceipt::from_bytes(bytes).ok()?,
            )));
        }
        let (notice, secret) = bytes.split_at_checked(NOTICE_LEN)?;
        let notice = SealedNotice::from_bytes(notice).ok()?;
        match notice.kind {
            InboxKind::Account => Some(Self::FirstContact(notice)),
            InboxKind::Conversation => {
                let secret = ConversationSecret(secret.try_into().ok()?);
                Some(Self::Conversation(secret, notice))
            }
        }
    }
}

impl Account {
    /// Whether this device can open a packet: it is not for another one.
    pub(crate) fn can_open(&self, arrival: &Arrival) -> bool {
        arrival
            .receive_key()
            .is_none_or(|fingerprint| self.holds_receive_key(fingerprint))
    }

    /// Checks that an arrival is for this account and finds what opens it.
    pub(crate) fn opener(&self, arrival: &Arrival) -> Result<Opener> {
        match arrival {
            Arrival::Signed(r) => {
                r.verify()?;
                if r.receipt.recipient != self.address() {
                    return Err(AccountError::NotForMe(r.receipt.recipient));
                }
            }
            Arrival::FirstContact(n) => {
                if n.inbox != account_inbox(&self.address()) {
                    return Err(packet::Error::Mismatch.into());
                }
            }
            Arrival::Conversation(secret, n) => {
                let period = packet::sealed::period(n.receipt.info.created_at);
                return Ok(Opener::Shared(secret.envelope_secret(period)));
            }
        }
        let fingerprint = arrival.receive_key().expect("the other kind returned");
        let path = self.receive_key_path(fingerprint);
        let key = match fs::read(&path) {
            Ok(bytes) => SecretKey::from_bytes(&bytes)?,
            Err(_) => self
                .last_receive_key(fingerprint)
                .ok_or_else(|| AccountError::UnknownReceiveKey(hex::encode(fingerprint)))?,
        };
        Ok(Opener::Key(Box::new(key), path))
    }

    /// Opens the envelope of an arrival. Returns its data and, if it is sealed,
    /// the claim that deletes it from the nodes.
    pub(crate) fn open_arrival(
        arrival: &Arrival,
        opener: &Opener,
        env: &[u8],
    ) -> Result<(Vec<u8>, Option<[u8; 32]>)> {
        use packet::sealed::ACCOUNT_ENVELOPE_CONTEXT as FIRST;
        match (arrival, opener) {
            (Arrival::Conversation(secret, n), Opener::Shared(key)) => {
                let content = envelope::open_shared(key, env, b"")?;
                let claim = secret.claim(&n.receipt.info);
                Ok((unpad(&content)?.to_vec(), Some(claim)))
            }
            (Arrival::FirstContact(n), Opener::Key(key, _)) => {
                let content = envelope::open(key, env, FIRST)?;
                let (claim, data) = open_first_contact(unpad(&content)?, &n.receipt)?;
                Ok((data.to_vec(), Some(claim)))
            }
            (Arrival::Signed(_), Opener::Key(key, _)) => Ok((envelope::open(key, env, b"")?, None)),
            _ => Err(packet::Error::Mismatch.into()),
        }
    }

    fn collected_path(&self, id: &Digest32) -> PathBuf {
        self.dir().join("collected").join(hex::encode(id))
    }

    /// Notes that a sealed packet is done with, until it expires: `expires_at
    /// u64 ‖ claim(32)`. Zeros instead of a claim if it could not be opened.
    pub(crate) fn note_collected(&self, info: &PacketInfo, claim: &[u8; 32]) -> Result<()> {
        let path = self.collected_path(&info.packet_id);
        let folder = self.dir().join("collected");
        fs::create_dir_all(&folder).map_err(io_err(&folder))?;
        let note = [&info.expires_at.to_be_bytes()[..], claim].concat();
        fs::write(&path, note).map_err(io_err(&path))
    }

    /// Whether a sealed packet is done with, and the claim noted for it.
    pub(crate) fn collected_claim(&self, id: &Digest32) -> Option<[u8; 32]> {
        let note = fs::read(self.collected_path(id)).ok()?;
        Some(
            note.get(8..)
                .and_then(|c| c.try_into().ok())
                .unwrap_or_default(),
        )
    }

    /// Forgets sealed packets that no node keeps any more.
    pub(crate) fn forget_collected(&self, now: u64) {
        let notes = fs::read_dir(self.dir().join("collected"));
        for path in notes.into_iter().flatten().flatten().map(|e| e.path()) {
            let until = fs::read(&path).ok().and_then(|n| {
                let at = n.get(..8)?.try_into().ok()?;
                Some(u64::from_be_bytes(at))
            });
            // An hour to spare for clocks that differ.
            if until.is_some_and(|u| u.saturating_add(3600) < now) {
                let _ = fs::remove_file(&path);
            }
        }
    }
}
