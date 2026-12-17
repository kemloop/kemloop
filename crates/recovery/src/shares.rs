//! Layer 2: threshold shares of the identity key (`KLSH`, spec/09 §4).
//!
//! The 32-byte identity seed is split with Shamir's secret sharing over
//! GF(2^8) (the AES field, x^8 + x^4 + x^3 + x + 1), one random polynomial of
//! degree `k − 1` per byte, evaluated at `x = 1..n`:
//!
//! ```text
//! "KLSH" ‖ 0x01 ‖ 0x0502 ‖ address (20) ‖ k u8 ‖ x u8 ‖ y (32)
//! ```
//!
//! Total 61 bytes. Any `k` shares with distinct `x` rebuild the seed by
//! Lagrange interpolation at 0; fewer reveal nothing about it. The address and
//! `k` let a holder see which account a share is for, and let recovery refuse
//! shares of different accounts; the rebuilt key must match the address.

use pq_crypto::{Address, IdentityKey};
use rand_core::{CryptoRng, RngCore};
use vsss_rs::Gf256;
use zeroize::Zeroizing;

use crate::{check_prefix, prefix, Error, Result};

/// Magic bytes of a share.
pub const MAGIC: [u8; 4] = *b"KLSH";
/// Suite: Shamir's secret sharing over GF(2^8).
pub const SUITE: u16 = 0x0502;
/// Length of an encoded share.
pub const LEN: usize = 7 + 20 + 1 + 1 + 32;

/// One share of an identity seed.
#[derive(Clone, PartialEq, Eq)]
pub struct Share {
    /// The account whose identity this share rebuilds.
    pub account: Address,
    /// How many shares rebuild it.
    pub threshold: u8,
    /// The evaluation point (1 to 255).
    pub x: u8,
    y: Zeroizing<[u8; 32]>,
}

impl core::fmt::Debug for Share {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Share({} {} of k={})",
            self.account, self.x, self.threshold
        )
    }
}

impl Share {
    /// Encodes the share.
    pub fn to_bytes(&self) -> Zeroizing<Vec<u8>> {
        let mut out = Zeroizing::new(Vec::with_capacity(LEN));
        out.extend_from_slice(&prefix(MAGIC, SUITE));
        out.extend_from_slice(self.account.as_bytes());
        out.push(self.threshold);
        out.push(self.x);
        out.extend_from_slice(self.y.as_ref());
        out
    }

    /// Decodes a share.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        check_prefix(bytes, MAGIC, SUITE, "share")?;
        if bytes.len() != LEN {
            return Err(Error::BadLength);
        }
        let (threshold, x) = (bytes[27], bytes[28]);
        if threshold < 2 || x == 0 {
            return Err(Error::BadFormat("share"));
        }
        Ok(Self {
            account: Address(bytes[7..27].try_into().unwrap()),
            threshold,
            x,
            y: Zeroizing::new(bytes[29..].try_into().unwrap()),
        })
    }
}

/// The operating system's random number generator, for `vsss-rs`.
struct OsRng;

impl RngCore for OsRng {
    fn next_u32(&mut self) -> u32 {
        let mut b = [0u8; 4];
        self.fill_bytes(&mut b);
        u32::from_le_bytes(b)
    }
    fn next_u64(&mut self) -> u64 {
        let mut b = [0u8; 8];
        self.fill_bytes(&mut b);
        u64::from_le_bytes(b)
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        getrandom::fill(dest).expect("operating system random number generator failed");
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> std::result::Result<(), rand_core::Error> {
        getrandom::fill(dest).map_err(|_| {
            rand_core::Error::from(
                core::num::NonZeroU32::new(rand_core::Error::CUSTOM_START).unwrap(),
            )
        })
    }
}
impl CryptoRng for OsRng {}

pub(crate) fn split_with(
    identity: &IdentityKey,
    threshold: u8,
    count: u8,
    rng: impl RngCore + CryptoRng,
) -> Result<Vec<Share>> {
    if threshold < 2 || count < threshold {
        return Err(Error::BadParameters);
    }
    let account = identity.verifying_key().address();
    let raw = Gf256::split_array(threshold as usize, count as usize, identity.seed(), rng)
        .map_err(|_| Error::BadParameters)?;
    raw.into_iter()
        .map(|mut s| {
            let share = Share {
                account,
                threshold,
                x: s[0],
                y: Zeroizing::new(s[1..].try_into().map_err(|_| Error::BadLength)?),
            };
            zeroize::Zeroize::zeroize(&mut s);
            Ok(share)
        })
        .collect()
}

/// Splits the identity key into `count` shares, any `threshold` of which
/// rebuild it (2 ≤ threshold ≤ count ≤ 255).
pub fn split(identity: &IdentityKey, threshold: u8, count: u8) -> Result<Vec<Share>> {
    split_with(identity, threshold, count, OsRng)
}

/// Rebuilds the identity key from at least `threshold` shares of one account.
pub fn combine(shares: &[Share]) -> Result<IdentityKey> {
    let first = shares
        .first()
        .ok_or(Error::NotEnoughShares { have: 0, need: 2 })?;
    let (account, threshold) = (first.account, first.threshold);
    if shares.iter().any(|s| s.account != account) {
        return Err(Error::MixedShares("different accounts"));
    }
    if shares.iter().any(|s| s.threshold != threshold) {
        return Err(Error::MixedShares("different thresholds"));
    }
    let mut xs: Vec<u8> = shares.iter().map(|s| s.x).collect();
    xs.sort_unstable();
    xs.dedup();
    if xs.len() != shares.len() {
        return Err(Error::MixedShares("the same share twice"));
    }
    if shares.len() < threshold as usize {
        return Err(Error::NotEnoughShares {
            have: shares.len(),
            need: threshold as usize,
        });
    }
    let raw: Vec<Vec<u8>> = shares
        .iter()
        .map(|s| {
            let mut v = Vec::with_capacity(33);
            v.push(s.x);
            v.extend_from_slice(s.y.as_ref());
            v
        })
        .collect();
    let seed = Zeroizing::new(
        Gf256::combine_array(&raw).map_err(|_| Error::MixedShares("invalid shares"))?,
    );
    for mut r in raw {
        zeroize::Zeroize::zeroize(&mut r);
    }
    let seed: [u8; 32] = seed.as_slice().try_into().map_err(|_| Error::BadLength)?;
    let identity = IdentityKey::from_seed(&seed);
    if identity.verifying_key().address() != account {
        return Err(Error::WrongAccount(account));
    }
    Ok(identity)
}
