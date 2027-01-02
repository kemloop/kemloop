//! # packet
//!
//! Everything a Kemloop delivery is made of, independent of how it travels
//! (see `spec/03-packets-and-receipts.md`, `spec/04-attestations.md` and
//! `spec/05-mailbox-protocol.md`):
//!
//! * [`mod@fragment`]: split an envelope into `n` Reed-Solomon fragments, any `k` of which rebuild it;
//! * [`merkle`]: a BLAKE3 Merkle tree over 1 KiB blocks of all fragments, whose root
//!   (`fragment_root`) lets anyone check a block or a whole fragment;
//! * [`receipt`]: the sender's ML-DSA-65-signed statement of what was sent to whom;
//! * [`attestation`]: signed records that a packet was collected or expired;
//! * [`challenge`]: proofs of retention, so nodes show they still hold their fragments;
//! * [`directory`]: one-time keys published for senders, and signed inbox queries;
//! * [`sealed`]: receipts and inboxes that do not say who sent a packet or to whom.
//!
//! All encodings are fixed binary layouts, big-endian, starting with the common
//! `magic ‖ version ‖ suite` prefix of `spec/00-conventions.md`.
//!
//! ```
//! use packet::{fragment, reassemble, FragmentParams};
//!
//! let envelope = vec![42u8; 10_000];
//! let f = fragment(&envelope, FragmentParams::default())?; // k = 10, n = 16
//! // Any 10 of the 16 fragments are enough.
//! let back = reassemble(&f.fragments[6..], &f.packet_id, &f.fragment_root)?;
//! assert_eq!(back, envelope);
//! # Ok::<(), packet::Error>(())
//! ```

#![forbid(unsafe_code)]

pub mod attestation;
pub mod challenge;
mod codec;
pub mod directory;
pub mod fragment;
pub mod merkle;
pub mod receipt;
pub mod sealed;

use sha3::{Digest, Sha3_256};

pub use attestation::{Attestation, AttestationKind};
pub use challenge::{Challenge, RetentionProof};
pub use directory::{device_authorized, InboxQuery, Prekey, PrekeyKind, SignedPrekey};
pub use fragment::{fragment, reassemble, Fragment, FragmentParams, Fragmented};
pub use receipt::{Receipt, SignedReceipt};
pub use sealed::{AnyReceipt, Claim, InboxEntry, PacketInfo, PacketReceipt, SealedNotice};

/// A 32-byte digest.
pub type Digest32 = [u8; 32];

/// `packet_id = SHA3-256(envelope)`.
pub fn packet_id(envelope: &[u8]) -> Digest32 {
    Sha3_256::digest(envelope).into()
}

/// Errors returned by this crate.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// The input is too short or has trailing bytes.
    #[error("malformed encoding")]
    Malformed,
    /// The magic bytes, version or suite are not the expected ones.
    #[error("unexpected object type, version or suite")]
    WrongType,
    /// The k/n parameters are out of range.
    #[error("invalid fragment parameters")]
    BadParams,
    /// Fewer than k consistent fragments were supplied.
    #[error("not enough fragments to rebuild the packet")]
    NotEnoughFragments,
    /// Fragments disagree with each other or with the expected digests.
    #[error("fragment does not match the packet")]
    Mismatch,
    /// A Merkle proof does not lead to the expected root.
    #[error("invalid Merkle proof")]
    BadProof,
    /// A signature or key failed.
    #[error("cryptographic check failed: {0}")]
    Crypto(#[from] pq_crypto::Error),
    /// The Reed-Solomon codec failed.
    #[error("erasure coding failed")]
    Codec,
}
