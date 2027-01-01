//! # pq-crypto
//!
//! Post-quantum building blocks for Kemloop, behind a crypto-agile interface.
//!
//! It implements three algorithm suites:
//!
//! * `0x0101`, **ML-DSA-65** (FIPS 204) signatures for identities, receipts and
//!   attestations (module [`sign`]), and account [addresses](address);
//!   [device certificates](device) (`KLDC`) use the same suite;
//! * `0x0001`, envelopes (module [`envelope`]):
//!
//! * **ML-KEM-768** (FIPS 203) to agree on a fresh shared secret with the recipient,
//! * **HKDF-SHA256** (RFC 5869) to derive an AES key and nonce from that secret,
//! * **AES-256-GCM** (NIST SP 800-38D) to encrypt and authenticate the content;
//! * `0x0003`, envelopes between people who already share a secret
//!   ([`envelope::seal_shared`]): the same without ML-KEM.
//!
//! Every encoded object (envelope, public key, secret key) starts with a magic value,
//! a format version and a suite identifier, so that new algorithms can be added later
//! without breaking existing data ("crypto agility", ADR 0003).
//!
//! The exact byte layout is specified in `spec/02-envelope.md`, and the test vectors in
//! `spec/test-vectors/` are checked by this crate's tests.
//!
//! ```
//! use pq_crypto::{SecretKey, envelope};
//!
//! let recipient = SecretKey::generate().unwrap();
//! let public = recipient.public_key();
//!
//! let sealed = envelope::seal(&public, b"hello", b"").unwrap();
//! let opened = envelope::open(&recipient, &sealed, b"").unwrap();
//! assert_eq!(opened, b"hello");
//! ```
//!
//! **Status:** not independently audited. Do not use with real data yet.

#![forbid(unsafe_code)]

pub mod address;
pub mod device;
pub mod envelope;
mod error;
pub mod hazmat;
mod keys;
pub mod sign;
mod suite;

pub use address::Address;
pub use device::DeviceCertificate;
pub use error::Error;
pub use keys::{PublicKey, SecretKey};
pub use sign::{IdentityKey, Signature, VerifyingKey};
pub use suite::Suite;

/// 32 random bytes, for a secret.
pub fn random_secret() -> Result<zeroize::Zeroizing<[u8; 32]>, Error> {
    random_bytes().map(zeroize::Zeroizing::new)
}

/// Fills `buf` with bytes from the operating system's secure random number generator.
pub(crate) fn random_bytes<const N: usize>() -> Result<[u8; N], Error> {
    let mut buf = [0u8; N];
    getrandom::fill(&mut buf).map_err(|_| Error::Randomness)?;
    Ok(buf)
}
