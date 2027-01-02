//! Kemloop conversations: 1:1 and group chats over mailboxes (ADR 0002, ADR 0008).
//!
//! A conversation is an MLS group (RFC 9420) run with [OpenMLS] and the draft
//! post-quantum cipher suite [`CIPHERSUITE`]: ML-KEM-768 for key exchange,
//! AES-256-GCM for messages, SHA-384, and ML-DSA-65 signatures. A two-person chat
//! is a group of two; groups add and remove members with the same mechanism, and a
//! removed member cannot read anything sent afterwards.
//!
//! **Identity binding.** Every member signs MLS messages with its Kemloop identity
//! key (ML-DSA-65, the key behind its `kem1…` address), and its MLS credential is a
//! basic credential whose identity is the 20-byte address. A member is accepted only
//! if the address is the one derived from the signature key
//! (`SHA-256(key)[0..20]`, spec/01), so a key package or a commit cannot claim
//! someone else's address. Whether that address is the person you think it is is
//! checked out of band (fingerprints, QR) and on chain (`x/identity`).
//!
//! **Transport.** This crate produces and consumes opaque byte strings, framed as
//! [`Frame`]s. The caller carries each frame to each recipient as a mailbox packet
//! (spec/05), encrypted again to the recipient's one-time receive key; see the
//! `over_mailboxes` test.
//!
//! **State.** A [`Participant`] keeps every secret MLS needs (key package keys,
//! group secrets) in memory. [`Participant::state`] encodes it, with the list of
//! conversations, for the caller to store; [`Participant::from_state`] restores
//! it. The encoding holds secrets and must be stored like the identity key.
//!
//! [OpenMLS]: https://github.com/openmls/openmls

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use openmls::prelude::tls_codec::{Deserialize as _, Serialize as _};
use openmls::prelude::*;
use openmls_libcrux_crypto::CryptoProvider;
use openmls_memory_storage::MemoryStorage;
use openmls_traits::signatures::{Signer, SignerError};
use openmls_traits::storage::StorageProvider as _;
use openmls_traits::OpenMlsProvider;
use pq_crypto::{Address, DeviceCertificate, IdentityKey, VerifyingKey};

/// The MLS cipher suite: `MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65`
/// (draft-ietf-mls-pq-ciphersuites; code point `0x0021` as implemented by OpenMLS
/// 0.10, until IANA assigns the final one).
pub const CIPHERSUITE: Ciphersuite = Ciphersuite::MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65;

/// What a device lists among the MLS extensions it supports to say that it reads
/// the sealed inboxes of its conversations (spec/06 §4.1). In the private-use
/// range of RFC 9420; no message carries the extension.
pub const SEALED_DELIVERY: u16 = 0xf4b1;
/// Label of the MLS exporter for [`Conversation::delivery_secret`].
const DELIVERY_LABEL: &str = "kemloop/sealed-delivery/v1";

fn capabilities() -> Capabilities {
    Capabilities::new(
        None,
        None,
        Some(&[ExtensionType::Unknown(SEALED_DELIVERY)]),
        None,
        None,
    )
}

/// Errors of this crate.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A frame is not a Kemloop conversation frame, or not of the expected kind.
    #[error("not a conversation frame of the expected kind")]
    BadFrame,
    /// A credential's address does not match its signature key.
    #[error("credential does not match its signature key")]
    BadCredential,
    /// The address is not a member of the conversation.
    #[error("{0} is not a member")]
    NotMember(Address),
    /// No conversation with this id.
    #[error("no conversation {}", hex_id(.0))]
    UnknownConversation(Vec<u8>),
    /// A saved state is malformed or belongs to another identity.
    #[error("bad conversation state: {0}")]
    BadState(&'static str),
    /// An error from OpenMLS (message processing, commits, key packages).
    #[error("MLS: {0}")]
    Mls(String),
}

/// A conversation id in hexadecimal, as shown to people.
pub fn hex_id(id: &[u8]) -> String {
    id.iter().map(|b| format!("{b:02x}")).collect()
}

fn mls<E: std::fmt::Debug>(e: E) -> Error {
    Error::Mls(format!("{e:?}"))
}

type Result<T> = std::result::Result<T, Error>;

/// Signs MLS messages with a Kemloop identity key (ML-DSA-65, pure mode, empty
/// context as RFC 9420 signs its own labelled content).
struct IdentitySigner<'a>(&'a IdentityKey);

impl Signer for IdentitySigner<'_> {
    fn sign(&self, payload: &[u8]) -> std::result::Result<Vec<u8>, SignerError> {
        self.0
            .sign(payload, b"")
            .map(|s| s.as_bytes().to_vec())
            .map_err(|_| SignerError::SigningError)
    }

    fn signature_scheme(&self) -> SignatureScheme {
        SignatureScheme::MLDSA65
    }
}

/// Frame kinds (first byte after the common prefix).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FrameKind {
    /// A key package: "add me to a conversation".
    KeyPackage = 1,
    /// A welcome: "you were added to a conversation".
    Welcome = 2,
    /// A message in a conversation (chat text or a membership change).
    Message = 3,
    /// Acknowledgements: which messages arrived or were read (spec/06 §3.1).
    /// Versions that do not know this kind refuse the frame and show nothing.
    Ack = 4,
    /// A photo, file or voice message (spec/06 §3.3).
    File = 5,
    /// Its author edits or deletes a message sent before (spec/06 §3.2).
    /// Versions that do not know this kind go on showing it as it was.
    Change = 6,
}

/// A conversation frame: `"KLCM" ‖ 0x01 ‖ 0x0401 ‖ kind u8 ‖ MLS message`
/// (common prefix of spec/00; suite `0x0401` = [`CIPHERSUITE`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// What the MLS message is.
    pub kind: FrameKind,
    /// The TLS-encoded `MLSMessage` (RFC 9420 §6).
    pub mls: Vec<u8>,
}

const PREFIX: [u8; 7] = *b"KLCM\x01\x04\x01";

impl Frame {
    /// Encodes the frame.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + self.mls.len());
        out.extend_from_slice(&PREFIX);
        out.push(self.kind as u8);
        out.extend_from_slice(&self.mls);
        out
    }

    /// Decodes a frame.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 8 || bytes[..7] != PREFIX {
            return Err(Error::BadFrame);
        }
        let kind = match bytes[7] {
            1 => FrameKind::KeyPackage,
            2 => FrameKind::Welcome,
            3 => FrameKind::Message,
            4 => FrameKind::Ack,
            5 => FrameKind::File,
            6 => FrameKind::Change,
            _ => return Err(Error::BadFrame),
        };
        Ok(Self {
            kind,
            mls: bytes[8..].to_vec(),
        })
    }

    fn out(kind: FrameKind, msg: &MlsMessageOut) -> Result<Vec<u8>> {
        Ok(Self {
            kind,
            mls: msg.tls_serialize_detached().map_err(mls)?,
        }
        .to_bytes())
    }

    fn parse(bytes: &[u8], kind: FrameKind) -> Result<MlsMessageIn> {
        Self::parse_any(bytes, &[kind])
    }

    /// A message of the group: chat, membership change, acknowledgements, file or
    /// a change of a message.
    fn parse_group(bytes: &[u8]) -> Result<ProtocolMessage> {
        const KINDS: [FrameKind; 4] = [
            FrameKind::Message,
            FrameKind::Ack,
            FrameKind::File,
            FrameKind::Change,
        ];
        Self::parse_any(bytes, &KINDS)?
            .try_into_protocol_message()
            .map_err(mls)
    }

    fn parse_any(bytes: &[u8], kinds: &[FrameKind]) -> Result<MlsMessageIn> {
        let f = Self::from_bytes(bytes)?;
        if !kinds.contains(&f.kind) {
            return Err(Error::BadFrame);
        }
        let mut rest = f.mls.as_slice();
        let msg = MlsMessageIn::tls_deserialize(&mut rest).map_err(mls)?;
        if !rest.is_empty() {
            return Err(Error::BadFrame);
        }
        Ok(msg)
    }
}

/// The account a credential speaks for, if it is bound to the signature key
/// (spec/06 §2): either the 20-byte address of the signature key itself (the
/// identity key signs), or a device certificate (`KLDC`, spec/01 §6) signed by
/// the account's identity key that certifies the signature key.
fn bound_address(credential: &Credential, signature_key: &[u8]) -> Result<Address> {
    let basic = BasicCredential::try_from(credential.clone()).map_err(|_| Error::BadCredential)?;
    let vk = VerifyingKey::from_raw(signature_key).map_err(|_| Error::BadCredential)?;
    let id = basic.identity();
    if id.len() == 20 {
        let address = vk.address();
        if id != address.as_bytes() {
            return Err(Error::BadCredential);
        }
        return Ok(address);
    }
    let cert = DeviceCertificate::from_bytes(id).map_err(|_| Error::BadCredential)?;
    if cert.device_key() != &vk {
        return Err(Error::BadCredential);
    }
    Ok(cert.account())
}

/// One device of a member: the account and the device's signature key
/// fingerprint (SHA3-256).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Device {
    /// The account the device speaks for.
    pub account: Address,
    /// SHA3-256 of the device's signature key (for the identity key itself, the
    /// account's own fingerprint).
    pub fingerprint: [u8; 32],
}

fn device_of(credential: &Credential, signature_key: &[u8]) -> Result<Device> {
    let account = bound_address(credential, signature_key)?;
    let vk = VerifyingKey::from_raw(signature_key).map_err(|_| Error::BadCredential)?;
    Ok(Device {
        account,
        fingerprint: vk.fingerprint(),
    })
}

/// The OpenMLS provider: libcrux for cryptography and randomness, and an
/// in-memory key-value store that [`Participant::state`] can encode.
struct Store {
    crypto: CryptoProvider,
    storage: MemoryStorage,
}

impl OpenMlsProvider for Store {
    type CryptoProvider = CryptoProvider;
    type RandProvider = CryptoProvider;
    type StorageProvider = MemoryStorage;

    fn storage(&self) -> &MemoryStorage {
        &self.storage
    }
    fn crypto(&self) -> &CryptoProvider {
        &self.crypto
    }
    fn rand(&self) -> &CryptoProvider {
        &self.crypto
    }
}

/// How many later messages of the same sender may be read before one that is
/// late (MLS keeps 5 by itself). The key of a message that never comes stays as
/// long.
const LATE_MESSAGES: u32 = 200;
/// How many messages of a sender may be missing in a row (as MLS by itself).
const MOST_SKIPPED: u32 = 1000;

/// Magic and version of the state encoding ([`Participant::state`]).
const STATE_MAGIC: [u8; 5] = *b"KLCS\x01";

/// One device of an account taking part in conversations: the key it signs
/// with (the identity key, or a device key with its certificate), its MLS state
/// and the ids of its conversations.
pub struct Participant {
    identity: IdentityKey,
    account: Address,
    provider: Store,
    credential: CredentialWithKey,
    conversations: RefCell<BTreeSet<Vec<u8>>>,
}

impl Participant {
    /// A participant signing with the account's identity key.
    pub fn new(identity: &IdentityKey) -> Result<Self> {
        let address = identity.verifying_key().address();
        Self::with_credential(identity, address, address.as_bytes().to_vec())
    }

    /// A participant on a linked device: it signs with `device_key`, and
    /// `certificate` (signed by the account's identity key) proves that it
    /// speaks for the account.
    pub fn new_device(device_key: &IdentityKey, certificate: &DeviceCertificate) -> Result<Self> {
        if certificate.device_key() != &device_key.verifying_key() {
            return Err(Error::BadCredential);
        }
        Self::with_credential(device_key, certificate.account(), certificate.to_bytes())
    }

    fn with_credential(key: &IdentityKey, account: Address, identity: Vec<u8>) -> Result<Self> {
        let identity_key = IdentityKey::from_seed(key.seed());
        let vk = identity_key.verifying_key();
        let credential = CredentialWithKey {
            credential: BasicCredential::new(identity).into(),
            signature_key: vk.as_raw().to_vec().into(),
        };
        Ok(Self {
            identity: identity_key,
            account,
            provider: Store {
                crypto: CryptoProvider::new().map_err(mls)?,
                storage: MemoryStorage::default(),
            },
            credential,
            conversations: RefCell::new(BTreeSet::new()),
        })
    }

    /// Restores a participant from [`Self::state`]. The state must have been
    /// saved by the same identity.
    pub fn from_state(identity: &IdentityKey, state: &[u8]) -> Result<Self> {
        Self::new(identity)?.restore(state)
    }

    /// Like [`Self::from_state`], for a linked device.
    pub fn from_state_device(
        device_key: &IdentityKey,
        certificate: &DeviceCertificate,
        state: &[u8],
    ) -> Result<Self> {
        Self::new_device(device_key, certificate)?.restore(state)
    }

    fn restore(self, state: &[u8]) -> Result<Self> {
        let p = self;
        let mut r = state;
        let take = |r: &mut &[u8], n: usize| -> Result<Vec<u8>> {
            if r.len() < n {
                return Err(Error::BadState("truncated"));
            }
            let (a, b) = r.split_at(n);
            *r = b;
            Ok(a.to_vec())
        };
        let len = |r: &mut &[u8]| -> Result<usize> {
            Ok(u32::from_be_bytes(take(r, 4)?.try_into().unwrap()) as usize)
        };
        if take(&mut r, STATE_MAGIC.len())? != STATE_MAGIC {
            return Err(Error::BadState("not a conversation state"));
        }
        if take(&mut r, 20)? != p.address().as_bytes() {
            return Err(Error::BadState("saved by another identity"));
        }
        let mut ids = BTreeSet::new();
        for _ in 0..len(&mut r)? {
            let n = len(&mut r)?;
            ids.insert(take(&mut r, n)?);
        }
        let mut values = std::collections::HashMap::new();
        for _ in 0..len(&mut r)? {
            let n = len(&mut r)?;
            let key = take(&mut r, n)?;
            let n = len(&mut r)?;
            values.insert(key, take(&mut r, n)?);
        }
        if !r.is_empty() {
            return Err(Error::BadState("trailing bytes"));
        }
        *p.provider.storage.values.write().map_err(mls)? = values;
        *p.conversations.borrow_mut() = ids;
        Ok(p)
    }

    /// Encodes the MLS state and the list of conversations, to store and pass
    /// to [`Self::from_state`] later. It contains secrets.
    ///
    /// ```text
    /// "KLCS" ‖ 0x01 ‖ address (20) ‖ u32 n ‖ n × (u32 len ‖ conversation id)
    ///        ‖ u32 m ‖ m × (u32 len ‖ key ‖ u32 len ‖ value)      (big endian, keys sorted)
    /// ```
    pub fn state(&self) -> Result<Vec<u8>> {
        let mut out = STATE_MAGIC.to_vec();
        out.extend_from_slice(self.address().as_bytes());
        let put = |out: &mut Vec<u8>, b: &[u8]| {
            out.extend_from_slice(&(b.len() as u32).to_be_bytes());
            out.extend_from_slice(b);
        };
        let ids = self.conversations.borrow();
        out.extend_from_slice(&(ids.len() as u32).to_be_bytes());
        for id in ids.iter() {
            put(&mut out, id);
        }
        let values = self.provider.storage.values.read().map_err(mls)?;
        let sorted: BTreeMap<_, _> = values.iter().collect();
        out.extend_from_slice(&(sorted.len() as u32).to_be_bytes());
        for (k, v) in sorted {
            put(&mut out, k);
            put(&mut out, v);
        }
        Ok(out)
    }

    /// The ids of this participant's conversations.
    pub fn conversations(&self) -> Vec<Vec<u8>> {
        self.conversations.borrow().iter().cloned().collect()
    }

    /// Loads a conversation by id.
    pub fn conversation(&self, id: &[u8]) -> Result<Conversation> {
        if !self.conversations.borrow().contains(id) {
            return Err(Error::UnknownConversation(id.to_vec()));
        }
        let group = MlsGroup::load(&self.provider.storage, &GroupId::from_slice(id))
            .map_err(mls)?
            .ok_or_else(|| Error::UnknownConversation(id.to_vec()))?;
        Ok(Conversation { group })
    }

    /// Processes a message frame for whichever conversation it belongs to.
    /// Returns the conversation id and what happened. When this participant was
    /// removed, the conversation and its secrets are deleted.
    pub fn receive(&self, frame: &[u8]) -> Result<(Vec<u8>, Event)> {
        let id = Frame::parse_group(frame)?.group_id().as_slice().to_vec();
        let mut c = self.conversation(&id)?;
        c.wait_for_late_messages(self)?;
        let event = c.receive(self, frame)?;
        if event == Event::Removed {
            self.forget(&mut c)?;
        }
        Ok((id, event))
    }

    /// Whether a frame that could not be processed may be later: it belongs to a
    /// conversation that this participant is not in yet, or to a change of
    /// members that it has not seen.
    pub fn may_read_later(&self, frame: &[u8]) -> bool {
        let Ok(msg) = Frame::parse_group(frame) else {
            return false;
        };
        match self.conversation(msg.group_id().as_slice()) {
            Ok(c) => msg.epoch() > c.group.epoch(),
            Err(e) => matches!(e, Error::UnknownConversation(_)),
        }
    }

    /// Deletes a conversation and its secrets from this participant's state.
    pub fn forget(&self, conversation: &mut Conversation) -> Result<()> {
        conversation
            .group
            .delete(&self.provider.storage)
            .map_err(mls)?;
        self.conversations.borrow_mut().remove(&conversation.id());
        Ok(())
    }

    /// The address of the account this participant speaks for.
    pub fn address(&self) -> Address {
        self.account
    }

    /// This device: its account and signature key fingerprint.
    pub fn device(&self) -> Device {
        Device {
            account: self.account,
            fingerprint: self.identity.verifying_key().fingerprint(),
        }
    }

    fn signer(&self) -> IdentitySigner<'_> {
        IdentitySigner(&self.identity)
    }

    /// A new key package frame. Give it to someone who wants to add you to a
    /// conversation; each one can be used once.
    pub fn key_package(&self) -> Result<Vec<u8>> {
        let bundle = KeyPackage::builder()
            .leaf_node_capabilities(capabilities())
            .capabilities_policy(CapabilitiesPolicy::Widen)
            .build(
                CIPHERSUITE,
                &self.provider,
                &self.signer(),
                self.credential.clone(),
            )
            .map_err(mls)?;
        let msg = MlsMessageOut::from(bundle.key_package().clone());
        Frame::out(FrameKind::KeyPackage, &msg)
    }

    /// A key package frame that can be used more than once, for when there is no
    /// other left (ADR 0022). Its secrets stay until [`Self::forget_key_package`].
    pub fn last_key_package(&self) -> Result<Vec<u8>> {
        let bundle = KeyPackage::builder()
            .leaf_node_capabilities(capabilities())
            .capabilities_policy(CapabilitiesPolicy::Widen)
            .mark_as_last_resort()
            .build(
                CIPHERSUITE,
                &self.provider,
                &self.signer(),
                self.credential.clone(),
            )
            .map_err(mls)?;
        let msg = MlsMessageOut::from(bundle.key_package().clone());
        Frame::out(FrameKind::KeyPackage, &msg)
    }

    /// Deletes the secrets of a key package frame made by this participant.
    pub fn forget_key_package(&self, frame: &[u8]) -> Result<()> {
        let MlsMessageBodyIn::KeyPackage(kp) =
            Frame::parse(frame, FrameKind::KeyPackage)?.extract()
        else {
            return Err(Error::BadFrame);
        };
        let kp = kp
            .validate(self.provider.crypto(), ProtocolVersion::Mls10)
            .map_err(mls)?;
        let id = kp.hash_ref(self.provider.crypto()).map_err(mls)?;
        self.provider.storage.delete_key_package(&id).map_err(mls)
    }

    /// Starts a conversation with only this participant in it.
    pub fn create(&self) -> Result<Conversation> {
        let config = MlsGroupCreateConfig::builder()
            .capabilities(capabilities())
            .capabilities_policy(CapabilitiesPolicy::Widen)
            .ciphersuite(CIPHERSUITE)
            .use_ratchet_tree_extension(true)
            .build();
        let group = MlsGroup::new(
            &self.provider,
            &self.signer(),
            &config,
            self.credential.clone(),
        )
        .map_err(mls)?;
        let c = Conversation { group };
        self.conversations.borrow_mut().insert(c.id());
        Ok(c)
    }

    /// Joins a conversation from a welcome frame. Every member's credential must
    /// match its signature key.
    pub fn join(&self, welcome: &[u8]) -> Result<Conversation> {
        let welcome = match Frame::parse(welcome, FrameKind::Welcome)?.extract() {
            MlsMessageBodyIn::Welcome(w) => w,
            _ => return Err(Error::BadFrame),
        };
        let config = MlsGroupJoinConfig::builder()
            .use_ratchet_tree_extension(true)
            .build();
        let group = StagedWelcome::new_from_welcome(&self.provider, &config, welcome, None)
            .map_err(mls)?
            .into_group(&self.provider)
            .map_err(mls)?;
        let conversation = Conversation { group };
        conversation.check_members()?;
        self.conversations.borrow_mut().insert(conversation.id());
        Ok(conversation)
    }
}

/// What a received message did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// A chat message.
    Message {
        /// The sender's address, checked against its signature key.
        from: Address,
        /// The message bytes.
        body: Vec<u8>,
    },
    /// Members were added or removed.
    Membership {
        /// New members.
        added: Vec<Address>,
        /// Members removed.
        removed: Vec<Address>,
    },
    /// This participant was removed: the conversation is over for it.
    Removed,
}

/// One conversation (an MLS group) as seen by one participant.
pub struct Conversation {
    group: MlsGroup,
}

impl Conversation {
    /// The conversation id (random, chosen by its creator).
    pub fn id(&self) -> Vec<u8> {
        self.group.group_id().as_slice().to_vec()
    }

    /// Keeps the keys of messages that were skipped for longer than MLS does by
    /// itself. They are written in the order they were sent, but one whose nodes
    /// were off arrives after many others.
    fn wait_for_late_messages(&mut self, me: &Participant) -> Result<()> {
        let keep = SenderRatchetConfiguration::new(LATE_MESSAGES, MOST_SKIPPED);
        if self.group.configuration().sender_ratchet_configuration() == &keep {
            return Ok(());
        }
        let config = MlsGroupJoinConfig::builder()
            .use_ratchet_tree_extension(true)
            .sender_ratchet_configuration(keep)
            .build();
        self.group
            .set_configuration(&me.provider.storage, &config)
            .map_err(mls)
    }

    /// Whether this participant is still a member.
    pub fn is_active(&self) -> bool {
        self.group.is_active()
    }

    /// The members' addresses (one per account, however many devices it has).
    pub fn members(&self) -> BTreeSet<Address> {
        self.group
            .members()
            .filter_map(|m| bound_address(&m.credential, &m.signature_key).ok())
            .collect()
    }

    /// Every device in the conversation.
    pub fn devices(&self) -> BTreeSet<Device> {
        self.group
            .members()
            .filter_map(|m| device_of(&m.credential, &m.signature_key).ok())
            .collect()
    }

    /// The keys with which the devices of the conversation sign.
    pub fn device_keys(&self) -> Vec<VerifyingKey> {
        self.group
            .members()
            .filter_map(|m| VerifyingKey::from_raw(&m.signature_key).ok())
            .collect()
    }

    /// The fingerprints of the devices that said, when they joined, that they
    /// read sealed inboxes.
    pub fn sealed_devices(&self) -> BTreeSet<[u8; 32]> {
        let says = |m: &Member| {
            let leaf = self.group.public_group().leaf(m.index)?;
            let known = leaf.capabilities().extensions();
            known
                .contains(&ExtensionType::Unknown(SEALED_DELIVERY))
                .then(|| VerifyingKey::from_raw(&m.signature_key).ok())?
                .map(|k| k.fingerprint())
        };
        self.group.members().filter_map(|m| says(&m)).collect()
    }

    /// The secret for delivering to one device of the conversation without the
    /// nodes knowing whose it is. Every member can derive it. It changes when
    /// members do.
    pub fn delivery_secret(&self, me: &Participant, device: &[u8; 32]) -> Result<[u8; 32]> {
        let secret = self
            .group
            .export_secret(me.provider.crypto(), DELIVERY_LABEL, device, 32)
            .map_err(mls)?;
        secret
            .as_slice()
            .try_into()
            .map_err(|_| Error::Mls("exported secret of another length".into()))
    }

    /// Removes one device (for example a lost phone) while the account's other
    /// devices stay. Returns the commit frame, for every device that was a
    /// member before, the removed one included.
    pub fn unlink(&mut self, me: &Participant, device: &Device) -> Result<Vec<u8>> {
        let leaf = self
            .group
            .members()
            .find(|m| device_of(&m.credential, &m.signature_key).ok().as_ref() == Some(device))
            .ok_or(Error::NotMember(device.account))?;
        self.commit_removal(me, &[leaf.index])
    }

    fn check_members(&self) -> Result<()> {
        for m in self.group.members() {
            bound_address(&m.credential, &m.signature_key)?;
        }
        Ok(())
    }

    /// Adds the owners of `key_packages`. Returns the commit frame, for the
    /// existing members, and the welcome frame, for the new ones.
    pub fn add(
        &mut self,
        me: &Participant,
        key_packages: &[Vec<u8>],
    ) -> Result<(Vec<u8>, Vec<u8>)> {
        let mut kps = Vec::new();
        for kp in key_packages {
            let kp = match Frame::parse(kp, FrameKind::KeyPackage)?.extract() {
                MlsMessageBodyIn::KeyPackage(kp) => kp,
                _ => return Err(Error::BadFrame),
            };
            let kp = kp
                .validate(me.provider.crypto(), ProtocolVersion::Mls10)
                .map_err(mls)?;
            if kp.ciphersuite() != CIPHERSUITE {
                return Err(Error::Mls("key package uses another cipher suite".into()));
            }
            let leaf = kp.leaf_node();
            bound_address(leaf.credential(), leaf.signature_key().as_slice())?;
            kps.push(kp);
        }
        let (commit, welcome, _info) = self
            .group
            .add_members(&me.provider, &me.signer(), &kps)
            .map_err(mls)?;
        self.group.merge_pending_commit(&me.provider).map_err(mls)?;
        Ok((
            Frame::out(FrameKind::Message, &commit)?,
            Frame::out(FrameKind::Welcome, &welcome)?,
        ))
    }

    /// Removes members, with all their devices. Returns the commit frame, to
    /// send to everyone who was a member before (the removed members learn
    /// they were removed).
    pub fn remove(&mut self, me: &Participant, who: &[Address]) -> Result<Vec<u8>> {
        let mut leaves = Vec::new();
        for a in who {
            let before = leaves.len();
            leaves.extend(
                self.group
                    .members()
                    .filter(|m| bound_address(&m.credential, &m.signature_key).ok() == Some(*a))
                    .map(|m| m.index),
            );
            if leaves.len() == before {
                return Err(Error::NotMember(*a));
            }
        }
        self.commit_removal(me, &leaves)
    }

    fn commit_removal(&mut self, me: &Participant, leaves: &[LeafNodeIndex]) -> Result<Vec<u8>> {
        let (commit, _welcome, _info) = self
            .group
            .remove_members(&me.provider, &me.signer(), leaves)
            .map_err(mls)?;
        self.group.merge_pending_commit(&me.provider).map_err(mls)?;
        Frame::out(FrameKind::Message, &commit)
    }

    /// Encrypts a chat message for the current members.
    pub fn send(&mut self, me: &Participant, body: &[u8]) -> Result<Vec<u8>> {
        self.send_as(me, FrameKind::Message, body)
    }

    /// Encrypts acknowledgements for the current members.
    pub fn send_ack(&mut self, me: &Participant, body: &[u8]) -> Result<Vec<u8>> {
        self.send_as(me, FrameKind::Ack, body)
    }

    /// Encrypts a photo, file or voice message for the current members.
    pub fn send_file(&mut self, me: &Participant, body: &[u8]) -> Result<Vec<u8>> {
        self.send_as(me, FrameKind::File, body)
    }

    /// Encrypts the change of a message for the current members.
    pub fn send_change(&mut self, me: &Participant, body: &[u8]) -> Result<Vec<u8>> {
        self.send_as(me, FrameKind::Change, body)
    }

    /// Whether the members can still decrypt a frame that was encrypted before:
    /// nobody joined or left since.
    pub fn is_current(&self, frame: &[u8]) -> bool {
        Frame::parse_group(frame).is_ok_and(|m| m.epoch() == self.group.epoch())
    }

    fn send_as(&mut self, me: &Participant, kind: FrameKind, body: &[u8]) -> Result<Vec<u8>> {
        let msg = self
            .group
            .create_message(&me.provider, &me.signer(), body)
            .map_err(mls)?;
        Frame::out(kind, &msg)
    }

    /// Processes a message frame from another member.
    pub fn receive(&mut self, me: &Participant, frame: &[u8]) -> Result<Event> {
        let msg = Frame::parse_group(frame)?;
        let processed = self.group.process_message(&me.provider, msg).map_err(mls)?;
        let sender = processed.credential().clone();
        match processed.into_content() {
            ProcessedMessageContent::ApplicationMessage(app) => {
                let from = self
                    .group
                    .members()
                    .find(|m| m.credential == sender)
                    .map(|m| bound_address(&m.credential, &m.signature_key))
                    .ok_or(Error::BadCredential)??;
                Ok(Event::Message {
                    from,
                    body: app.into_bytes(),
                })
            }
            ProcessedMessageContent::StagedCommitMessage(staged) => {
                for c in staged.credentials_to_verify() {
                    BasicCredential::try_from(c.clone()).map_err(|_| Error::BadCredential)?;
                }
                let added = staged
                    .add_proposals()
                    .map(|p| {
                        let leaf = p.add_proposal().key_package().leaf_node();
                        bound_address(leaf.credential(), leaf.signature_key().as_slice())
                    })
                    .collect::<Result<Vec<_>>>()?;
                let before: Vec<_> = self.group.members().collect();
                let removed = staged
                    .remove_proposals()
                    .filter_map(|p| {
                        let i = p.remove_proposal().removed();
                        before
                            .iter()
                            .find(|m| m.index == i)
                            .map(|m| bound_address(&m.credential, &m.signature_key))
                    })
                    .collect::<Result<Vec<_>>>()?;
                let me_removed = staged.self_removed();
                self.group
                    .merge_staged_commit(&me.provider, *staged)
                    .map_err(mls)?;
                if me_removed {
                    Ok(Event::Removed)
                } else {
                    Ok(Event::Membership { added, removed })
                }
            }
            _ => Err(Error::Mls("unsupported message (proposal)".into())),
        }
    }
}
