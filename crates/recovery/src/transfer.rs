//! Layer 1: hand the identity key to another device of the account (spec/09 §2).
//!
//! The receiving device creates a one-time receive key (spec/02) and shows its
//! fingerprint as a QR code; the device holding the identity key checks the
//! carried public key against it and seals the identity key to it. The result
//! is an ordinary envelope (`KLPE`) with associated data
//! `kemloop/identity-transfer/v1`, so it cannot be mistaken for a file.

use pq_crypto::{envelope, IdentityKey, PublicKey, SecretKey};

use crate::{Error, Result};

/// Associated data of an identity transfer envelope.
pub const TRANSFER_AD: &[u8] = b"kemloop/identity-transfer/v1";

/// Seals `identity` to the receiving device's one-time key.
pub fn seal(identity: &IdentityKey, to: &PublicKey) -> Result<Vec<u8>> {
    Ok(envelope::seal(to, &identity.to_bytes(), TRANSFER_AD)?)
}

/// Opens a transfer with the receiving device's one-time key. The caller
/// deletes that key afterwards.
pub fn open(key: &SecretKey, sealed: &[u8]) -> Result<IdentityKey> {
    let bytes = zeroize::Zeroizing::new(envelope::open(key, sealed, TRANSFER_AD)?);
    IdentityKey::from_bytes(&bytes).map_err(|_| Error::BadFormat("identity transfer"))
}
