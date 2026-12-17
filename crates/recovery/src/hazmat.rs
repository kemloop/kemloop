//! Deterministic variants for test vectors. **Hazardous:** reusing a salt,
//! nonce or random stream with real keys destroys their protection.

use pq_crypto::IdentityKey;
use rand_core::{CryptoRng, RngCore};

use crate::backup::Cost;
use crate::shares::Share;
use crate::Result;

/// [`crate::backup::seal`] with explicit salt and nonce, and any cost that a
/// backup may be opened with (also below [`Cost::MINIMUM`], to keep vectors fast).
pub fn backup_seal_with(
    identity: &IdentityKey,
    passphrase: &[u8],
    cost: Cost,
    salt: [u8; 16],
    nonce: [u8; 12],
) -> Result<Vec<u8>> {
    crate::backup::seal_with(identity, passphrase, cost, salt, nonce)
}

/// [`crate::shares::split`] with an explicit random number generator.
pub fn split_with_rng(
    identity: &IdentityKey,
    threshold: u8,
    count: u8,
    rng: impl RngCore + CryptoRng,
) -> Result<Vec<Share>> {
    crate::shares::split_with(identity, threshold, count, rng)
}
