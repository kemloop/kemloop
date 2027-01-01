//! Deterministic variants for test vectors. **Hazardous:** reusing a salt,
//! nonce or random stream with real keys destroys their protection.

use pq_crypto::IdentityKey;

use crate::account::Contents;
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

/// [`crate::shares::split`] with an explicit source for the polynomial
/// coefficients: `fill` is called `threshold − 1` times with a 32-byte buffer,
/// the coefficients of x, x^2, … for each byte of the seed.
pub fn split_with_random(
    identity: &IdentityKey,
    threshold: u8,
    count: u8,
    fill: impl FnMut(&mut [u8]),
) -> Result<Vec<Share>> {
    crate::shares::split_with(identity, threshold, count, fill)
}

/// [`crate::account::seal`] with explicit cost, salt and nonce.
pub fn account_seal_with(
    contents: &Contents,
    password: &str,
    cost: Cost,
    salt: [u8; 16],
    nonce: [u8; 12],
) -> Result<Vec<u8>> {
    crate::account::seal_with(contents, password, cost, salt, nonce)
}
