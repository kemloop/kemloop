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
use zeroize::Zeroizing;

use crate::{check_prefix, gf256, prefix, Error, Result};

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

/// Fills `buf` from the operating system's random number generator.
fn os_random(buf: &mut [u8]) {
    getrandom::fill(buf).expect("operating system random number generator failed");
}

pub(crate) fn split_with(
    identity: &IdentityKey,
    threshold: u8,
    count: u8,
    mut fill: impl FnMut(&mut [u8]),
) -> Result<Vec<Share>> {
    if threshold < 2 || count < threshold {
        return Err(Error::BadParameters);
    }
    let account = identity.verifying_key().address();
    // coefficients[j][i] is the coefficient of x^(j+1) in the polynomial of byte i.
    let mut coefficients = Zeroizing::new(vec![[0u8; 32]; threshold as usize - 1]);
    for c in coefficients.iter_mut() {
        fill(c);
    }
    let seed = identity.seed();
    Ok((1..=count)
        .map(|x| {
            let mut y = Zeroizing::new([0u8; 32]);
            for (i, out) in y.iter_mut().enumerate() {
                // Horner's rule, from the highest coefficient down to the secret.
                let mut acc = 0u8;
                for c in coefficients.iter().rev() {
                    acc = gf256::mul(acc, x) ^ c[i];
                }
                *out = gf256::mul(acc, x) ^ seed[i];
            }
            Share {
                account,
                threshold,
                x,
                y,
            }
        })
        .collect())
}

/// Splits the identity key into `count` shares, any `threshold` of which
/// rebuild it (2 ≤ threshold ≤ count ≤ 255).
pub fn split(identity: &IdentityKey, threshold: u8, count: u8) -> Result<Vec<Share>> {
    split_with(identity, threshold, count, os_random)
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
    // Lagrange interpolation at 0: seed = Σ_j y_j · Π_{m≠j} x_m / (x_m − x_j),
    // where subtraction is XOR. The points are public; the bytes are not.
    let mut seed = Zeroizing::new([0u8; 32]);
    for (j, sj) in shares.iter().enumerate() {
        let mut basis = 1u8;
        for (m, sm) in shares.iter().enumerate() {
            if m != j {
                basis = gf256::mul(basis, gf256::mul(sm.x, gf256::inv(sm.x ^ sj.x)));
            }
        }
        for (out, y) in seed.iter_mut().zip(sj.y.iter()) {
            *out ^= gf256::mul(basis, *y);
        }
    }
    let identity = IdentityKey::from_seed(&seed);
    if identity.verifying_key().address() != account {
        return Err(Error::WrongAccount(account));
    }
    Ok(identity)
}
