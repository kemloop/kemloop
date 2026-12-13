//! Account addresses.
//!
//! An address is `SHA-256(ML-DSA-65 verification key)[0..20]`, the derivation used by
//! Cosmos SDK v0.55 and CometBFT v0.40 for ML-DSA-65 keys, so that the same 20 bytes
//! name an identity off-chain and its account on the chain (ADR 0007). It is shown in
//! Bech32 (BIP 173) with the human-readable part [`HRP`], for example `kem1…`.

use core::fmt;
use core::str::FromStr;

use bech32::{Bech32, Hrp};
use sha2::{Digest, Sha256};

use crate::{Error, VerifyingKey};

/// Human-readable part of Bech32 addresses.
pub const HRP: &str = "kem";
/// Length of an address in bytes.
pub const ADDRESS_LEN: usize = 20;

/// A 20-byte account address.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Address(pub [u8; ADDRESS_LEN]);

impl Address {
    /// Derives the address of a verification key.
    pub fn from_verifying_key(vk: &VerifyingKey) -> Self {
        let h = Sha256::digest(vk.as_raw());
        let mut a = [0u8; ADDRESS_LEN];
        a.copy_from_slice(&h[..ADDRESS_LEN]);
        Self(a)
    }

    /// The raw 20 bytes.
    pub fn as_bytes(&self) -> &[u8; ADDRESS_LEN] {
        &self.0
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hrp = Hrp::parse(HRP).map_err(|_| fmt::Error)?;
        let s = bech32::encode::<Bech32>(hrp, &self.0).map_err(|_| fmt::Error)?;
        f.write_str(&s)
    }
}

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Address({self})")
    }
}

impl FromStr for Address {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        let (hrp, data) = bech32::decode(s).map_err(|_| Error::BadAddress)?;
        if hrp.as_str() != HRP {
            return Err(Error::BadAddress);
        }
        Ok(Self(data.try_into().map_err(|_| Error::BadAddress)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IdentityKey;

    #[test]
    fn bech32_round_trip() {
        let a = IdentityKey::generate().unwrap().verifying_key().address();
        let s = a.to_string();
        assert!(s.starts_with("kem1"));
        assert_eq!(s.parse::<Address>().unwrap(), a);
        assert!("cosmos1qqqsyqcyq5rqwzqfpg9scrgwpugpzysn3g0x0g"
            .parse::<Address>()
            .is_err());
    }
}
