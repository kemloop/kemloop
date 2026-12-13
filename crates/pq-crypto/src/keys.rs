//! ML-KEM-768 key pairs and their encodings.

use libcrux_ml_kem::mlkem768::{self, MlKem768KeyPair, MlKem768PublicKey};
use sha3::{Digest, Sha3_256};
use zeroize::{Zeroize, Zeroizing};

use crate::{random_bytes, Error, Suite};

/// Magic bytes of an encoded public key.
pub const PUBLIC_KEY_MAGIC: [u8; 4] = *b"KLPK";
/// Magic bytes of an encoded secret key.
pub const SECRET_KEY_MAGIC: [u8; 4] = *b"KLSK";
/// Current key format version.
pub const KEY_FORMAT_VERSION: u8 = 1;

/// Length of the common prefix: magic (4) + version (1) + suite (2).
pub(crate) const PREFIX_LEN: usize = 7;
/// Length of an ML-KEM-768 encapsulation (public) key, FIPS 203 Table 3.
pub const MLKEM768_EK_LEN: usize = 1184;
/// Length of the ML-KEM-768 seed `d || z` (FIPS 203, Algorithm 19).
pub const MLKEM768_SEED_LEN: usize = 64;
/// Length of an encoded [`PublicKey`].
pub const PUBLIC_KEY_LEN: usize = PREFIX_LEN + MLKEM768_EK_LEN;
/// Length of an encoded [`SecretKey`].
pub const SECRET_KEY_LEN: usize = PREFIX_LEN + MLKEM768_SEED_LEN;

pub(crate) fn prefix(magic: [u8; 4], version: u8, suite: Suite) -> [u8; PREFIX_LEN] {
    let s = suite.id().to_be_bytes();
    [magic[0], magic[1], magic[2], magic[3], version, s[0], s[1]]
}

/// Parses and checks the common prefix, returning the suite.
pub(crate) fn parse_prefix(bytes: &[u8], magic: [u8; 4], version: u8) -> Result<Suite, Error> {
    if bytes.len() < PREFIX_LEN {
        return Err(Error::BadLength);
    }
    if bytes[..4] != magic {
        return Err(Error::BadMagic);
    }
    if bytes[4] != version {
        return Err(Error::UnsupportedVersion(bytes[4]));
    }
    Suite::from_id(u16::from_be_bytes([bytes[5], bytes[6]]))
}

/// A recipient's public key (ML-KEM-768 encapsulation key).
///
/// Anyone may hold it; it is used to [`seal`](crate::envelope::seal) envelopes.
#[derive(Clone)]
pub struct PublicKey {
    pub(crate) ek: MlKem768PublicKey,
}

impl PublicKey {
    /// Builds a public key from the raw 1184-byte ML-KEM-768 encapsulation key,
    /// running the FIPS 203 encapsulation-key check (§7.2).
    pub fn from_raw(ek: &[u8]) -> Result<Self, Error> {
        let arr: [u8; MLKEM768_EK_LEN] = ek.try_into().map_err(|_| Error::BadLength)?;
        let ek = MlKem768PublicKey::from(arr);
        if !mlkem768::validate_public_key(&ek) {
            return Err(Error::InvalidPublicKey);
        }
        Ok(Self { ek })
    }

    /// The raw 1184-byte ML-KEM-768 encapsulation key.
    pub fn as_raw(&self) -> &[u8] {
        self.ek.as_slice()
    }

    /// Encodes the key as `"KLPK" || version || suite || ek`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(PUBLIC_KEY_LEN);
        out.extend_from_slice(&prefix(
            PUBLIC_KEY_MAGIC,
            KEY_FORMAT_VERSION,
            Suite::MlKem768HkdfSha256Aes256Gcm,
        ));
        out.extend_from_slice(self.as_raw());
        out
    }

    /// Decodes a key produced by [`PublicKey::to_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let suite = parse_prefix(bytes, PUBLIC_KEY_MAGIC, KEY_FORMAT_VERSION)?;
        match suite {
            Suite::MlKem768HkdfSha256Aes256Gcm => Self::from_raw(&bytes[PREFIX_LEN..]),
            other => Err(Error::UnsupportedSuite(other.id())),
        }
    }

    /// SHA3-256 of the raw encapsulation key. Users compare it out of band
    /// (for example by reading it aloud or scanning a QR code) to make sure
    /// they hold the right key.
    pub fn fingerprint(&self) -> [u8; 32] {
        Sha3_256::digest(self.as_raw()).into()
    }
}

impl core::fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let fp = self.fingerprint();
        write!(f, "PublicKey(sha3-256:")?;
        for b in &fp[..8] {
            write!(f, "{b:02x}")?;
        }
        write!(f, "…)")
    }
}

/// A recipient's secret key.
///
/// It is stored as the 64-byte FIPS 203 seed `d || z`, from which the full
/// key pair is derived deterministically. The seed and the expanded key are
/// wiped from memory when the value is dropped.
pub struct SecretKey {
    seed: Zeroizing<[u8; MLKEM768_SEED_LEN]>,
    pair: MlKem768KeyPair,
}

impl SecretKey {
    /// Generates a new key from the operating system's random number generator.
    pub fn generate() -> Result<Self, Error> {
        let seed = Zeroizing::new(random_bytes::<MLKEM768_SEED_LEN>()?);
        Ok(Self::from_seed(&seed))
    }

    /// Derives the key pair from a 64-byte seed `d || z` (FIPS 203, ML-KEM.KeyGen_internal).
    pub fn from_seed(seed: &[u8; MLKEM768_SEED_LEN]) -> Self {
        let pair = mlkem768::generate_key_pair(*seed);
        Self {
            seed: Zeroizing::new(*seed),
            pair,
        }
    }

    /// The matching public key.
    pub fn public_key(&self) -> PublicKey {
        PublicKey {
            ek: self.pair.public_key().clone(),
        }
    }

    /// The 64-byte seed. Treat it as the secret key itself.
    pub fn seed(&self) -> &[u8; MLKEM768_SEED_LEN] {
        &self.seed
    }

    pub(crate) fn pair(&self) -> &MlKem768KeyPair {
        &self.pair
    }

    /// Encodes the key as `"KLSK" || version || suite || seed`.
    ///
    /// The result is **not encrypted**: protect it like a password.
    pub fn to_bytes(&self) -> Zeroizing<Vec<u8>> {
        let mut out = Zeroizing::new(Vec::with_capacity(SECRET_KEY_LEN));
        out.extend_from_slice(&prefix(
            SECRET_KEY_MAGIC,
            KEY_FORMAT_VERSION,
            Suite::MlKem768HkdfSha256Aes256Gcm,
        ));
        out.extend_from_slice(self.seed.as_ref());
        out
    }

    /// Decodes a key produced by [`SecretKey::to_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let suite = parse_prefix(bytes, SECRET_KEY_MAGIC, KEY_FORMAT_VERSION)?;
        match suite {
            Suite::MlKem768HkdfSha256Aes256Gcm => {
                let mut seed: [u8; MLKEM768_SEED_LEN] = bytes[PREFIX_LEN..]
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

impl core::fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "SecretKey(<redacted>)")
    }
}
