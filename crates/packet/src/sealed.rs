//! Sealed delivery (spec/05 §12, ADR 0028): what a node needs to keep and hand
//! out a packet, without who sent it or who it is for.
//!
//! * [`SealedReceipt`] (`KLSR`) describes a packet. In place of the recipient it
//!   has the hash of a **claim**, a secret that the recipient shows to delete it.
//! * [`SealedNotice`] (`KLSN`) puts a receipt in an inbox. A conversation has its
//!   own inboxes, which change every day ([`ConversationSecret`]); a first
//!   contact uses the inbox of an account.
//! * [`SealedQuery`] (`KLSQ`) reads inboxes of conversations, and
//!   [`Claim`] (`KLSC`) says that a packet was collected.
//! * [`Hello`] (`KLHI`) tells a member of an older conversation that this device
//!   reads its sealed inbox.

use pq_crypto::envelope::derive_secret;
use pq_crypto::sign::MLDSA65_SIG_LEN;
use pq_crypto::{Address, IdentityKey, Signature, VerifyingKey};
use sha3::{Digest, Sha3_256};

use crate::codec::{prefix, Reader, Writer};
use crate::fragment::{FragmentParams, Fragmented};
use crate::receipt::{DEFAULT_TTL_SECS, RECEIPT_MAGIC, SUITE_ML_DSA_65};
use crate::{Digest32, Error, SignedReceipt};

/// Suite of the sealed objects: HKDF-SHA256 and SHA3-256 commitments.
pub const SUITE_SEALED: u16 = 0x0601;
/// Magic of a sealed receipt.
pub const SEALED_RECEIPT_MAGIC: [u8; 4] = *b"KLSR";
/// Magic of a sealed notice.
pub const SEALED_NOTICE_MAGIC: [u8; 4] = *b"KLSN";
/// Magic of a query of sealed inboxes.
pub const SEALED_QUERY_MAGIC: [u8; 4] = *b"KLSQ";
/// Magic of a claim.
pub const CLAIM_MAGIC: [u8; 4] = *b"KLSC";
/// Magic of a hello.
pub const HELLO_MAGIC: [u8; 4] = *b"KLHI";
/// ML-DSA-65 context string for a hello.
pub const HELLO_CONTEXT: &[u8] = b"kemloop/hello/v1";
/// Authenticated with an envelope of a first contact, so that it is never taken
/// for one of another format.
pub const ACCOUNT_ENVELOPE_CONTEXT: &[u8] = b"kemloop/sealed/account/v1";
/// How long a conversation uses the same inbox.
pub const INBOX_PERIOD_SECS: u64 = 86400;
/// Inboxes in one query, at most.
pub const MAX_QUERY_INBOXES: usize = 256;

const VERSION: u8 = 1;
/// Contents are padded to the first of these that fits, or else to a multiple of
/// [`LARGE_STEP`].
const STEPS: [usize; 4] = [8 << 10, 32 << 10, 128 << 10, 512 << 10];
const LARGE_STEP: usize = 1 << 20;

/// What the nodes and the recipient need to know about a packet, in any kind of
/// receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PacketInfo {
    /// `SHA3-256(envelope)`.
    pub packet_id: Digest32,
    /// Merkle root over fragment digests.
    pub fragment_root: Digest32,
    /// Envelope length in bytes.
    pub envelope_len: u64,
    /// Erasure-code parameters.
    pub params: FragmentParams,
    /// Unix seconds.
    pub created_at: u64,
    /// Unix seconds after which nodes may delete the fragments.
    pub expires_at: u64,
}

impl PacketInfo {
    /// Describes a fragmented packet that expires after [`DEFAULT_TTL_SECS`].
    pub fn for_packet(
        packet: &Fragmented,
        params: FragmentParams,
        envelope_len: u64,
        created_at: u64,
    ) -> Self {
        Self {
            packet_id: packet.packet_id,
            fragment_root: packet.fragment_root,
            envelope_len,
            params,
            created_at,
            expires_at: created_at.saturating_add(DEFAULT_TTL_SECS),
        }
    }

    /// `packet_id(32) ‖ fragment_root(32) ‖ envelope_len u64 ‖ k u8 ‖ n u8 ‖
    /// created_at u64 ‖ expires_at u64`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.bytes(&self.packet_id)
            .bytes(&self.fragment_root)
            .u64(self.envelope_len)
            .u8(self.params.k)
            .u8(self.params.n)
            .u64(self.created_at)
            .u64(self.expires_at);
        w.0
    }

    fn read(r: &mut Reader<'_>) -> Result<Self, Error> {
        let info = Self {
            packet_id: r.array()?,
            fragment_root: r.array()?,
            envelope_len: r.u64()?,
            params: FragmentParams {
                k: r.u8()?,
                n: r.u8()?,
            },
            created_at: r.u64()?,
            expires_at: r.u64()?,
        };
        info.params.validate()?;
        if info.expires_at <= info.created_at || info.envelope_len == 0 {
            return Err(Error::Malformed);
        }
        Ok(info)
    }
}

/// A receipt with which nodes accept fragments.
pub trait PacketReceipt {
    /// The packet it describes.
    fn info(&self) -> PacketInfo;
    /// Its encoding.
    fn encode(&self) -> Vec<u8>;
}

impl PacketReceipt for SignedReceipt {
    fn info(&self) -> PacketInfo {
        let r = &self.receipt;
        PacketInfo {
            packet_id: r.packet_id,
            fragment_root: r.fragment_root,
            envelope_len: r.envelope_len,
            params: r.params,
            created_at: r.created_at,
            expires_at: r.expires_at,
        }
    }

    fn encode(&self) -> Vec<u8> {
        self.to_bytes()
    }
}

/// `SHA3-256("kemloop/claim/v1" ‖ claim)`: what a sealed receipt says of its claim.
pub fn claim_hash(claim: &[u8; 32]) -> Digest32 {
    let mut h = Sha3_256::new();
    h.update(b"kemloop/claim/v1");
    h.update(claim);
    h.finalize().into()
}

/// `SHA3-256("kemloop/sealed/account/v1" ‖ address)`: the inbox for first contacts.
pub fn account_inbox(account: &Address) -> Digest32 {
    let mut h = Sha3_256::new();
    h.update(ACCOUNT_ENVELOPE_CONTEXT);
    h.update(account.as_bytes());
    h.finalize().into()
}

/// A receipt that names nobody.
///
/// It has no signature: one made with a key that nobody knows would prove
/// nothing. The recipient checks it with the claim (see
/// [`ConversationSecret::checks`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SealedReceipt {
    /// [`claim_hash`] of the secret that deletes the packet.
    pub claim_hash: Digest32,
    /// The packet.
    pub info: PacketInfo,
}

impl SealedReceipt {
    /// `"KLSR" ‖ 0x01 ‖ 0x0601 ‖ claim_hash(32) ‖ info(90)`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        prefix(&mut w, SEALED_RECEIPT_MAGIC, VERSION, SUITE_SEALED);
        w.bytes(&self.claim_hash).bytes(&self.info.to_bytes());
        w.0
    }

    fn read(r: &mut Reader<'_>) -> Result<Self, Error> {
        r.prefix(SEALED_RECEIPT_MAGIC, VERSION, SUITE_SEALED)?;
        Ok(Self {
            claim_hash: r.array()?,
            info: PacketInfo::read(r)?,
        })
    }

    /// Parses [`Self::to_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        let receipt = Self::read(&mut r)?;
        r.finish()?;
        Ok(receipt)
    }
}

impl PacketReceipt for SealedReceipt {
    fn info(&self) -> PacketInfo {
        self.info
    }

    fn encode(&self) -> Vec<u8> {
        self.to_bytes()
    }
}

/// A receipt of any kind, as nodes keep it.
#[derive(Clone, Debug)]
pub enum AnyReceipt {
    /// `KLRC`: names the sender and the recipient.
    Signed(Box<SignedReceipt>),
    /// `KLSR`: names nobody.
    Sealed(SealedReceipt),
}

impl AnyReceipt {
    /// Parses, and verifies if it is signed.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.starts_with(&RECEIPT_MAGIC) {
            return Ok(Self::Signed(Box::new(SignedReceipt::from_bytes(bytes)?)));
        }
        SealedReceipt::from_bytes(bytes).map(Self::Sealed)
    }

    /// Whether an encoded receipt is a sealed one.
    pub fn is_sealed(bytes: &[u8]) -> bool {
        bytes.starts_with(&SEALED_RECEIPT_MAGIC)
    }
}

impl PacketReceipt for AnyReceipt {
    fn info(&self) -> PacketInfo {
        match self {
            Self::Signed(r) => r.info(),
            Self::Sealed(r) => r.info,
        }
    }

    fn encode(&self) -> Vec<u8> {
        match self {
            Self::Signed(r) => r.to_bytes(),
            Self::Sealed(r) => r.to_bytes(),
        }
    }
}

/// Whose inbox a notice is for, and so who may read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum InboxKind {
    /// One of a conversation: whoever knows its id.
    Conversation = 1,
    /// That of an account, for first contacts: its devices, with a signed query.
    Account = 2,
}

/// A receipt on its way to an inbox. Nodes that only keep fragments never see
/// the inbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SealedNotice {
    /// Whose inbox.
    pub kind: InboxKind,
    /// The inbox.
    pub inbox: Digest32,
    /// Fingerprint of the receive key that opens the envelope, for an account;
    /// zeros for a conversation.
    pub receive_key: Digest32,
    /// The packet.
    pub receipt: SealedReceipt,
}

impl SealedNotice {
    /// `"KLSN" ‖ 0x01 ‖ 0x0601 ‖ kind u8 ‖ inbox(32) ‖ receive_key(32) ‖ KLSR(129)`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        prefix(&mut w, SEALED_NOTICE_MAGIC, VERSION, SUITE_SEALED);
        w.u8(self.kind as u8)
            .bytes(&self.inbox)
            .bytes(&self.receive_key)
            .bytes(&self.receipt.to_bytes());
        w.0
    }

    /// Parses [`Self::to_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        r.prefix(SEALED_NOTICE_MAGIC, VERSION, SUITE_SEALED)?;
        let kind = match r.u8()? {
            1 => InboxKind::Conversation,
            2 => InboxKind::Account,
            _ => return Err(Error::Malformed),
        };
        let notice = Self {
            kind,
            inbox: r.array()?,
            receive_key: r.array()?,
            receipt: SealedReceipt::read(&mut r)?,
        };
        r.finish()?;
        if kind == InboxKind::Conversation && notice.receive_key != [0; 32] {
            return Err(Error::Malformed);
        }
        Ok(notice)
    }
}

/// An entry of an account's inbox.
#[derive(Clone, Debug)]
pub enum InboxEntry {
    /// A signed receipt.
    Signed(Box<SignedReceipt>),
    /// A sealed notice.
    Sealed(SealedNotice),
}

impl InboxEntry {
    /// Parses, and verifies if it is signed.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.starts_with(&RECEIPT_MAGIC) {
            return Ok(Self::Signed(Box::new(SignedReceipt::from_bytes(bytes)?)));
        }
        SealedNotice::from_bytes(bytes).map(Self::Sealed)
    }

    /// The packet it announces.
    pub fn info(&self) -> PacketInfo {
        match self {
            Self::Signed(r) => r.info(),
            Self::Sealed(n) => n.receipt.info,
        }
    }

    /// Its place in the inbox.
    pub fn position(&self) -> (u64, Digest32) {
        let info = self.info();
        (info.created_at, info.packet_id)
    }

    /// Whether it is in the inbox of `account`.
    pub fn is_for(&self, account: &Address) -> bool {
        match self {
            Self::Signed(r) => r.receipt.recipient == *account,
            Self::Sealed(n) => n.kind == InboxKind::Account && n.inbox == account_inbox(account),
        }
    }
}

/// Inboxes of conversations to read, each after a position.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SealedQuery {
    /// Each inbox, and the last entry already read (zeros: from the start).
    pub inboxes: Vec<(Digest32, (u64, Digest32))>,
}

impl SealedQuery {
    /// `"KLSQ" ‖ 0x01 ‖ 0x0601 ‖ count u16 ‖ (inbox(32) ‖ after_created u64 ‖
    /// after_packet(32)) × count`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        prefix(&mut w, SEALED_QUERY_MAGIC, VERSION, SUITE_SEALED);
        w.u16(self.inboxes.len() as u16);
        for (inbox, after) in &self.inboxes {
            w.bytes(inbox).u64(after.0).bytes(&after.1);
        }
        w.0
    }

    /// Parses [`Self::to_bytes`]; 1 to [`MAX_QUERY_INBOXES`] inboxes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        r.prefix(SEALED_QUERY_MAGIC, VERSION, SUITE_SEALED)?;
        let n = usize::from(r.u16()?);
        if n == 0 || n > MAX_QUERY_INBOXES {
            return Err(Error::Malformed);
        }
        let mut inboxes = Vec::with_capacity(n);
        for _ in 0..n {
            inboxes.push((r.array()?, (r.u64()?, r.array()?)));
        }
        r.finish()?;
        Ok(Self { inboxes })
    }
}

/// Proof of collection: the secret behind a receipt's [`claim_hash`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Claim {
    /// The packet collected.
    pub packet_id: Digest32,
    /// The secret.
    pub claim: [u8; 32],
}

impl Claim {
    /// Whether it is the claim of `receipt`.
    pub fn matches(&self, receipt: &SealedReceipt) -> bool {
        receipt.info.packet_id == self.packet_id && receipt.claim_hash == claim_hash(&self.claim)
    }

    /// `"KLSC" ‖ 0x01 ‖ 0x0601 ‖ packet_id(32) ‖ claim(32)`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        prefix(&mut w, CLAIM_MAGIC, VERSION, SUITE_SEALED);
        w.bytes(&self.packet_id).bytes(&self.claim);
        w.0
    }

    /// Parses [`Self::to_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        r.prefix(CLAIM_MAGIC, VERSION, SUITE_SEALED)?;
        let claim = Self {
            packet_id: r.array()?,
            claim: r.array()?,
        };
        r.finish()?;
        Ok(claim)
    }
}

/// The secret from which the members of a conversation derive the inboxes of one
/// of its devices. It comes from the MLS group (spec/06 §4.1).
#[derive(Clone, PartialEq, Eq)]
pub struct ConversationSecret(pub [u8; 32]);

impl std::fmt::Debug for ConversationSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ConversationSecret")
    }
}

/// The period of a time: which inbox is in use.
pub fn period(at: u64) -> u64 {
    at / INBOX_PERIOD_SECS
}

impl ConversationSecret {
    /// The inbox used during `period`.
    pub fn inbox(&self, period: u64) -> Digest32 {
        let at = period.to_be_bytes();
        *derive_secret(&self.0, b"kemloop/sealed/inbox/v1", &at)
    }

    /// The secret of the envelopes sent during `period`.
    pub fn envelope_secret(&self, period: u64) -> [u8; 32] {
        let at = period.to_be_bytes();
        *derive_secret(&self.0, b"kemloop/sealed/envelope/v1", &at)
    }

    /// The claim of a packet. It depends on everything the receipt says, so a
    /// receipt whose claim fits was made by a member and was not changed.
    pub fn claim(&self, info: &PacketInfo) -> [u8; 32] {
        *derive_secret(&self.0, b"kemloop/sealed/claim/v1", &info.to_bytes())
    }

    /// The notice of a packet for this device.
    pub fn notice(&self, info: PacketInfo) -> SealedNotice {
        SealedNotice {
            kind: InboxKind::Conversation,
            inbox: self.inbox(period(info.created_at)),
            receive_key: [0; 32],
            receipt: SealedReceipt {
                claim_hash: claim_hash(&self.claim(&info)),
                info,
            },
        }
    }

    /// Whether a member of the conversation made this notice.
    pub fn checks(&self, notice: &SealedNotice) -> bool {
        self.notice(notice.receipt.info) == *notice
    }
}

/// The length to which `len` bytes are padded.
pub fn padded_len(len: usize) -> usize {
    STEPS
        .into_iter()
        .find(|s| *s >= len)
        .unwrap_or_else(|| len.div_ceil(LARGE_STEP) * LARGE_STEP)
}

/// `len u32 ‖ data ‖ zeros`, in one of a few sizes.
pub fn pad(data: &[u8]) -> Result<Vec<u8>, Error> {
    let len = u32::try_from(data.len()).map_err(|_| Error::Malformed)?;
    let mut out = len.to_be_bytes().to_vec();
    out.extend_from_slice(data);
    out.resize(padded_len(out.len()), 0);
    Ok(out)
}

/// The data of [`pad`].
pub fn unpad(padded: &[u8]) -> Result<&[u8], Error> {
    let mut r = Reader::new(padded);
    r.var()
}

/// The content of a first contact, before [`pad`]: `claim(32) ‖ created_at u64 ‖
/// data`. The time is that of the receipt, which nobody can then change.
pub fn first_contact(claim: &[u8; 32], created_at: u64, data: &[u8]) -> Vec<u8> {
    [claim, &created_at.to_be_bytes()[..], data].concat()
}

/// The claim and the data of a first contact announced by `receipt`.
pub fn open_first_contact<'a>(
    content: &'a [u8],
    receipt: &SealedReceipt,
) -> Result<([u8; 32], &'a [u8]), Error> {
    let mut r = Reader::new(content);
    let claim = r.array()?;
    if r.u64()? != receipt.info.created_at || claim_hash(&claim) != receipt.claim_hash {
        return Err(Error::Mismatch);
    }
    Ok((claim, &content[40..]))
}

/// "This device reads the sealed inbox of our conversation." For conversations
/// that began with versions that did not; the others say so in MLS (spec/06 §4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hello {
    /// Fingerprint of the key with which the device signs in the conversation.
    pub device: Digest32,
    /// The sender already knows that the recipient reads sealed inboxes, so it
    /// needs no answer.
    pub knows_you: bool,
}

impl Hello {
    /// `"KLHI" ‖ 0x01 ‖ 0x0101 ‖ device(32) ‖ knows_you u8`.
    fn head(&self) -> Vec<u8> {
        let mut w = Writer::new();
        prefix(&mut w, HELLO_MAGIC, VERSION, SUITE_ML_DSA_65);
        w.bytes(&self.device).u8(u8::from(self.knows_you));
        w.0
    }

    /// Signs a hello of the device `key` in a conversation: the fields and an
    /// ML-DSA-65 signature of it and the conversation id.
    pub fn sign(key: &IdentityKey, knows_you: bool, conversation: &[u8]) -> Result<Vec<u8>, Error> {
        let hello = Self {
            device: key.verifying_key().fingerprint(),
            knows_you,
        };
        let mut out = hello.head();
        let signature = key.sign(&[&out, conversation].concat(), HELLO_CONTEXT)?;
        out.extend_from_slice(signature.as_bytes());
        Ok(out)
    }

    /// Whether a content is a hello and not a frame of the conversation.
    pub fn is_hello(data: &[u8]) -> bool {
        data.starts_with(&HELLO_MAGIC)
    }

    /// Parses a hello from one of the `devices` of a conversation.
    pub fn verify(
        bytes: &[u8],
        conversation: &[u8],
        devices: &[VerifyingKey],
    ) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        r.prefix(HELLO_MAGIC, VERSION, SUITE_ML_DSA_65)?;
        let hello = Self {
            device: r.array()?,
            knows_you: match r.u8()? {
                0 => false,
                1 => true,
                _ => return Err(Error::Malformed),
            },
        };
        let signature = Signature::from_bytes(r.take(MLDSA65_SIG_LEN)?)?;
        r.finish()?;
        let key = devices.iter().find(|k| k.fingerprint() == hello.device);
        let message = [&hello.head(), conversation].concat();
        key.ok_or(Error::Mismatch)?
            .verify(&message, HELLO_CONTEXT, &signature)?;
        Ok(hello)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fragment;

    fn info(created_at: u64) -> PacketInfo {
        let params = FragmentParams::default();
        let f = fragment(&[7; 3000], params).unwrap();
        PacketInfo::for_packet(&f, params, 3000, created_at)
    }

    #[test]
    fn only_members_make_notices_and_claims() {
        let secret = ConversationSecret([1; 32]);
        let notice = secret.notice(info(1_800_000_000));
        let bytes = notice.to_bytes();
        assert_eq!(bytes.len(), 7 + 1 + 64 + 129);
        let back = SealedNotice::from_bytes(&bytes).unwrap();
        assert_eq!(back, notice);
        assert!(secret.checks(&back));
        assert!(!ConversationSecret([2; 32]).checks(&back));

        // Changing anything that the receipt says, also by whoever keeps it.
        for i in [40, 72, 104, 136, 168, 176, 185, bytes.len() - 1] {
            let mut bad = bytes.clone();
            bad[i] ^= 1;
            let bad = SealedNotice::from_bytes(&bad);
            assert!(!bad.is_ok_and(|n| secret.checks(&n)), "byte {i}");
        }
        let claim = Claim {
            packet_id: notice.receipt.info.packet_id,
            claim: secret.claim(&notice.receipt.info),
        };
        assert!(claim.matches(&notice.receipt));
        assert_eq!(Claim::from_bytes(&claim.to_bytes()), Ok(claim));
        let wrong = Claim {
            claim: [0; 32],
            ..claim
        };
        assert!(!wrong.matches(&notice.receipt));
    }

    #[test]
    fn inboxes_change_every_day_and_differ_by_device() {
        let (a, b) = (ConversationSecret([1; 32]), ConversationSecret([2; 32]));
        let day = period(1_800_000_000);
        assert_eq!(a.inbox(day), a.inbox(period(day * INBOX_PERIOD_SECS)));
        assert_ne!(a.inbox(day), a.inbox(day + 1));
        assert_ne!(a.inbox(day), b.inbox(day));
        assert_ne!(a.inbox(day), a.envelope_secret(day));
    }

    #[test]
    fn contents_have_few_sizes() {
        assert_eq!(pad(b"").unwrap().len(), 8 << 10);
        assert_eq!(pad(&[1; (8 << 10) - 4]).unwrap().len(), 8 << 10);
        assert_eq!(pad(&[1; (8 << 10) - 3]).unwrap().len(), 32 << 10);
        assert_eq!(padded_len((512 << 10) + 1), 1 << 20);
        assert_eq!(padded_len(10_000_000), 10 << 20);
        let data = vec![5; 9000];
        assert_eq!(unpad(&pad(&data).unwrap()).unwrap(), data);
        assert!(unpad(&[0, 0, 0, 9, 1]).is_err());
    }

    #[test]
    fn a_first_contact_cannot_be_dated_again() {
        let info = info(1000);
        let receipt = SealedReceipt {
            claim_hash: claim_hash(&[3; 32]),
            info,
        };
        let content = first_contact(&[3; 32], 1000, b"hi");
        let (claim, data) = open_first_contact(&content, &receipt).unwrap();
        assert_eq!((claim, data), ([3; 32], &b"hi"[..]));
        let mut later = receipt;
        later.info.created_at += 1;
        assert!(open_first_contact(&content, &later).is_err());
        assert!(open_first_contact(b"short", &receipt).is_err());
    }

    #[test]
    fn queries_and_receipts_of_both_kinds() {
        let q = SealedQuery {
            inboxes: vec![([1; 32], (0, [0; 32])), ([2; 32], (9, [8; 32]))],
        };
        assert_eq!(SealedQuery::from_bytes(&q.to_bytes()), Ok(q));
        assert!(SealedQuery::from_bytes(&SealedQuery::default().to_bytes()).is_err());
        let sealed = ConversationSecret([1; 32]).notice(info(5)).receipt;
        assert!(matches!(
            AnyReceipt::from_bytes(&sealed.to_bytes()),
            Ok(AnyReceipt::Sealed(r)) if r == sealed
        ));
        // An earlier node refuses it, and does not take it for one of its own.
        assert_eq!(
            SignedReceipt::from_bytes(&sealed.to_bytes()).unwrap_err(),
            Error::WrongType
        );
    }

    #[test]
    fn a_hello_is_from_a_device_of_that_conversation() {
        let alice = IdentityKey::from_seed(&[1; 32]);
        let mallory = IdentityKey::from_seed(&[2; 32]);
        let devices = [alice.verifying_key()];
        let hello = Hello::sign(&alice, true, b"chat").unwrap();
        assert!(Hello::is_hello(&hello));
        let read = Hello::verify(&hello, b"chat", &devices).unwrap();
        assert!(read.knows_you && read.device == devices[0].fingerprint());
        assert!(Hello::verify(&hello, b"other", &devices).is_err());
        let forged = Hello::sign(&mallory, true, b"chat").unwrap();
        assert!(Hello::verify(&forged, b"chat", &devices).is_err());
        let mut changed = hello;
        changed[39] = 0;
        assert!(Hello::verify(&changed, b"chat", &devices).is_err());
    }
}
