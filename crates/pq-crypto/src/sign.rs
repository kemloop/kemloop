//! ML-DSA-65 signatures (FIPS 204), suite `0x0101`.
//!
//! Identities sign receipts, attestations and chain transactions with these keys.
//! Every Kemloop object is signed with its own **context string** (FIPS 204 §5.2),
//! such as `b"kemloop/receipt/v1"`, so a signature made for one kind of object can
//! never be accepted as another. Chain transactions use the empty context, as
//! Cosmos SDK and CometBFT do.
//!
//! Encodings (see `spec/01-identities-and-addresses.md`):
//!
//! | Object | Layout | Length |
//! |---|---|---|
//! | Verifying key | `"KLVK" ‖ 0x01 ‖ 0x0101 ‖ vk` | 7 + 1952 |
//! | Identity (secret) key | `"KLIK" ‖ 0x01 ‖ 0x0101 ‖ ξ` | 7 + 32 |
//! | Signature | raw | 3309 |

use libcrux_ml_dsa::ml_dsa_65::{
    self, MLDSA65KeyPair, MLDSA65Signature, MLDSA65SigningKey, MLDSA65VerificationKey,
};
use sha3::{Digest, Sha3_256};
use zeroize::{Zeroize, Zeroizing};

use crate::keys::{parse_prefix, prefix, PREFIX_LEN};
use crate::{random_bytes, Address, Error, Suite};

/// Magic bytes of an encoded verifying key.
pub const VERIFYING_KEY_MAGIC: [u8; 4] = *b"KLVK";
/// Magic bytes of an encoded identity (signing) key.
pub const IDENTITY_KEY_MAGIC: [u8; 4] = *b"KLIK";
/// Current format version of both key encodings.
pub const KEY_FORMAT_VERSION: u8 = 1;
/// Length of an ML-DSA-65 verification key (FIPS 204, Table 2).
pub const MLDSA65_VK_LEN: usize = 1952;
/// Length of an ML-DSA-65 expanded signing key (FIPS 204, Table 2).
pub const MLDSA65_SK_LEN: usize = 4032;
/// Length of an ML-DSA-65 signature (FIPS 204, Table 2).
pub const MLDSA65_SIG_LEN: usize = 3309;
/// Length of the key-generation seed ξ (FIPS 204, Algorithm 1).
pub const MLDSA65_SEED_LEN: usize = 32;
/// Longest context string FIPS 204 allows.
pub const MAX_CONTEXT_LEN: usize = 255;

/// An ML-DSA-65 signature.
#[derive(Clone, PartialEq, Eq)]
pub struct Signature(pub(crate) [u8; MLDSA65_SIG_LEN]);

impl Signature {
    /// Reads a raw 3309-byte signature.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        Ok(Self(bytes.try_into().map_err(|_| Error::BadLength)?))
    }

    /// The raw signature bytes.
    pub fn as_bytes(&self) -> &[u8; MLDSA65_SIG_LEN] {
        &self.0
    }
}

impl core::fmt::Debug for Signature {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Signature({:02x}{:02x}{:02x}{:02x}…)",
            self.0[0], self.0[1], self.0[2], self.0[3]
        )
    }
}

/// A public ML-DSA-65 verification key.
#[derive(Clone)]
pub struct VerifyingKey {
    vk: MLDSA65VerificationKey,
}

impl PartialEq for VerifyingKey {
    fn eq(&self, other: &Self) -> bool {
        self.as_raw() == other.as_raw()
    }
}
impl Eq for VerifyingKey {}

impl VerifyingKey {
    /// Builds a key from the raw 1952-byte FIPS 204 encoding.
    pub fn from_raw(vk: &[u8]) -> Result<Self, Error> {
        let arr: [u8; MLDSA65_VK_LEN] = vk.try_into().map_err(|_| Error::BadLength)?;
        Ok(Self {
            vk: MLDSA65VerificationKey::new(arr),
        })
    }

    /// The raw 1952-byte key.
    pub fn as_raw(&self) -> &[u8] {
        self.vk.as_slice()
    }

    /// Encodes the key as `"KLVK" ‖ version ‖ suite ‖ vk`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(PREFIX_LEN + MLDSA65_VK_LEN);
        out.extend_from_slice(&prefix(
            VERIFYING_KEY_MAGIC,
            KEY_FORMAT_VERSION,
            Suite::MlDsa65,
        ));
        out.extend_from_slice(self.as_raw());
        out
    }

    /// Decodes a key produced by [`VerifyingKey::to_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        match parse_prefix(bytes, VERIFYING_KEY_MAGIC, KEY_FORMAT_VERSION)? {
            Suite::MlDsa65 => Self::from_raw(&bytes[PREFIX_LEN..]),
            other => Err(Error::UnsupportedSuite(other.id())),
        }
    }

    /// Checks `signature` over `message` under `context`.
    pub fn verify(
        &self,
        message: &[u8],
        context: &[u8],
        signature: &Signature,
    ) -> Result<(), Error> {
        if context.len() > MAX_CONTEXT_LEN {
            return Err(Error::BadLength);
        }
        let sig = MLDSA65Signature::new(signature.0);
        ml_dsa_65::verify(&self.vk, message, context, &sig).map_err(|_| Error::BadSignature)
    }

    /// The account address of this key (see [`Address`]).
    pub fn address(&self) -> Address {
        Address::from_verifying_key(self)
    }

    /// SHA3-256 of the raw key, shown to people to compare identities out of band.
    pub fn fingerprint(&self) -> [u8; 32] {
        Sha3_256::digest(self.as_raw()).into()
    }
}

impl core::fmt::Debug for VerifyingKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "VerifyingKey({})", self.address())
    }
}

/// A secret ML-DSA-65 identity key.
///
/// Stored as the 32-byte FIPS 204 seed ξ; the expanded key is derived on load.
/// Both are wiped from memory on drop.
pub struct IdentityKey {
    seed: Zeroizing<[u8; MLDSA65_SEED_LEN]>,
    pair: MLDSA65KeyPair,
}

impl Drop for IdentityKey {
    fn drop(&mut self) {
        self.pair.signing_key.as_ref_mut().zeroize();
    }
}

impl IdentityKey {
    /// Generates a new identity from the operating system's random number generator.
    pub fn generate() -> Result<Self, Error> {
        let seed = Zeroizing::new(random_bytes::<MLDSA65_SEED_LEN>()?);
        Ok(Self::from_seed(&seed))
    }

    /// Derives the key pair from a 32-byte seed (FIPS 204, ML-DSA.KeyGen_internal).
    pub fn from_seed(seed: &[u8; MLDSA65_SEED_LEN]) -> Self {
        Self {
            seed: Zeroizing::new(*seed),
            pair: ml_dsa_65::generate_key_pair(*seed),
        }
    }

    /// The matching public key.
    pub fn verifying_key(&self) -> VerifyingKey {
        VerifyingKey {
            vk: self.pair.verification_key.clone(),
        }
    }

    /// The 32-byte seed. Treat it as the secret key itself.
    pub fn seed(&self) -> &[u8; MLDSA65_SEED_LEN] {
        &self.seed
    }

    /// Signs `message` under `context` with fresh randomness (FIPS 204 "hedged" signing).
    pub fn sign(&self, message: &[u8], context: &[u8]) -> Result<Signature, Error> {
        let rnd = Zeroizing::new(random_bytes::<32>()?);
        self.sign_with_randomness(message, context, *rnd)
    }

    /// Signing with explicit randomness. All zeros gives the FIPS 204 deterministic variant.
    pub(crate) fn sign_with_randomness(
        &self,
        message: &[u8],
        context: &[u8],
        rnd: [u8; 32],
    ) -> Result<Signature, Error> {
        if context.len() > MAX_CONTEXT_LEN {
            return Err(Error::BadLength);
        }
        let sig = ml_dsa_65::sign(&self.pair.signing_key, message, context, rnd)
            .map_err(|_| Error::Randomness)?;
        Ok(Signature(*sig.as_ref()))
    }

    pub(crate) fn signing_key(&self) -> &MLDSA65SigningKey {
        &self.pair.signing_key
    }

    pub(crate) fn expanded(&self) -> &[u8] {
        self.pair.signing_key.as_slice()
    }

    /// Encodes the key as `"KLIK" ‖ version ‖ suite ‖ seed`. **Not encrypted.**
    pub fn to_bytes(&self) -> Zeroizing<Vec<u8>> {
        let mut out = Zeroizing::new(Vec::with_capacity(PREFIX_LEN + MLDSA65_SEED_LEN));
        out.extend_from_slice(&prefix(
            IDENTITY_KEY_MAGIC,
            KEY_FORMAT_VERSION,
            Suite::MlDsa65,
        ));
        out.extend_from_slice(self.seed.as_ref());
        out
    }

    /// Decodes a key produced by [`IdentityKey::to_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        match parse_prefix(bytes, IDENTITY_KEY_MAGIC, KEY_FORMAT_VERSION)? {
            Suite::MlDsa65 => {
                let mut seed: [u8; MLDSA65_SEED_LEN] = bytes[PREFIX_LEN..]
                    .try_into()
                    .map_err(|_| Error::BadLength)?;
                let key = Self::from_seed(&seed);
                seed.zeroize();
                Ok(key)
            }
            other => Err(Error::UnsupportedSuite(other.id())),
        }
    }
}

impl core::fmt::Debug for IdentityKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "IdentityKey(<redacted>, {})",
            self.verifying_key().address()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_and_verify() {
        let id = IdentityKey::generate().unwrap();
        let vk = id.verifying_key();
        let sig = id.sign(b"message", b"kemloop/test").unwrap();
        vk.verify(b"message", b"kemloop/test", &sig).unwrap();
        assert_eq!(
            vk.verify(b"messagE", b"kemloop/test", &sig),
            Err(Error::BadSignature)
        );
        assert_eq!(
            vk.verify(b"message", b"kemloop/other", &sig),
            Err(Error::BadSignature)
        );
        let other = IdentityKey::generate().unwrap().verifying_key();
        assert_eq!(
            other.verify(b"message", b"kemloop/test", &sig),
            Err(Error::BadSignature)
        );
    }

    #[test]
    fn encodings_round_trip() {
        let id = IdentityKey::generate().unwrap();
        let id2 = IdentityKey::from_bytes(&id.to_bytes()).unwrap();
        assert_eq!(id.seed(), id2.seed());
        let vk = VerifyingKey::from_bytes(&id.verifying_key().to_bytes()).unwrap();
        assert_eq!(vk, id.verifying_key());
        assert!(VerifyingKey::from_bytes(&id.to_bytes()).is_err());
    }

    #[test]
    fn context_too_long_is_rejected() {
        let id = IdentityKey::generate().unwrap();
        assert_eq!(id.sign(b"m", &[0u8; 256]).unwrap_err(), Error::BadLength);
    }
}
