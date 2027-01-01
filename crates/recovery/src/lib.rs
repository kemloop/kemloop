//! # recovery
//!
//! Account recovery, layers 1 and 2 (spec/09, ADR 0010):
//!
//! * **Layer 1, another device** ([`transfer`]): the device that holds the
//!   identity key hands it to another of the account's devices, encrypted to a
//!   one-time receive key of that device (the envelope of spec/02). Linked
//!   devices (ADR 0009) keep working when one device is lost; the transfer lets
//!   the account keep a second holder of the identity key, or move it to a new
//!   phone.
//! * **Layer 2, a passphrase backup** ([`backup`], `KLBK`): the identity seed
//!   encrypted with AES-256-GCM under a key derived from a passphrase with
//!   Argon2id (RFC 9106), to keep anywhere.
//! * **Layer 2, a backup of the whole account** ([`account`], `KLBA`): the same
//!   encryption over the identity seed, the contacts and, if the user wants, the
//!   wallets. It is what the app makes and restores.
//! * **Layer 2, threshold shares** ([`shares`], `KLSH`): the identity seed split
//!   into `n` shares so that any `k` of them rebuild it (Shamir's secret sharing
//!   over GF(2^8), constant time, without lookup tables), to give to people or places
//!   the user trusts. Fewer than `k` shares reveal nothing about the seed.
//!
//! Every recovered key is checked against the account address stored with it,
//! so a wrong passphrase, a corrupted file or shares of two accounts are
//! reported instead of producing a different identity.
//!
//! **Status:** not independently audited. Do not use with real data yet.

#![forbid(unsafe_code)]

pub mod account;
pub mod backup;
mod gf256;
pub mod hazmat;
pub mod shares;
pub mod transfer;

use pq_crypto::Address;

/// Errors of this crate. A wrong passphrase and a corrupted backup are the same
/// error, so the error reveals nothing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// Not an object of the expected type, version or suite.
    #[error("not a Kemloop {0} (bad prefix or version)")]
    BadFormat(&'static str),
    /// The input has the wrong length.
    #[error("input has the wrong length")]
    BadLength,
    /// Key-derivation parameters out of the allowed range.
    #[error("Argon2id parameters out of range")]
    BadParameters,
    /// The passphrase is wrong or the backup was changed.
    #[error("wrong passphrase, or the backup was changed")]
    Decryption,
    /// The password of a new account backup has too few characters.
    #[error("the password needs at least {} characters", account::MIN_PASSWORD)]
    ShortPassword,
    /// Shares are inconsistent: different accounts or thresholds, repeated or
    /// invalid indices.
    #[error("these shares do not belong together: {0}")]
    MixedShares(&'static str),
    /// Fewer shares than the threshold.
    #[error("{have} shares given, {need} needed")]
    NotEnoughShares {
        /// Shares given.
        have: usize,
        /// Threshold.
        need: usize,
    },
    /// The recovered key is not the key of the stated account.
    #[error("the recovered key is not the key of {0}")]
    WrongAccount(Address),
    /// An error from `pq-crypto` (keys, envelopes, randomness).
    #[error(transparent)]
    Crypto(#[from] pq_crypto::Error),
}

type Result<T> = std::result::Result<T, Error>;

/// The common 7-byte prefix of Kemloop objects (spec/00).
fn prefix(magic: [u8; 4], suite: u16) -> [u8; 7] {
    let s = suite.to_be_bytes();
    [magic[0], magic[1], magic[2], magic[3], 0x01, s[0], s[1]]
}

fn check_prefix(bytes: &[u8], magic: [u8; 4], suite: u16, what: &'static str) -> Result<()> {
    if bytes.len() < 7 || bytes[..7] != prefix(magic, suite) {
        return Err(Error::BadFormat(what));
    }
    Ok(())
}

fn random<const N: usize>() -> Result<[u8; N]> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|_| pq_crypto::Error::Randomness)?;
    Ok(b)
}
