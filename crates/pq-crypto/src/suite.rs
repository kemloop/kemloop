use crate::Error;

/// An algorithm suite: the full set of algorithms used by an encoded object.
///
/// The identifier is written into every envelope and key, big-endian, as two bytes.
/// New suites get new identifiers; an identifier is never reused for different algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Suite {
    /// `0x0001`: ML-KEM-768 + HKDF-SHA256 + AES-256-GCM, single-shot.
    MlKem768HkdfSha256Aes256Gcm,
    /// `0x0003`: HKDF-SHA256 + AES-256-GCM under a secret that both sides have.
    SharedHkdfSha256Aes256Gcm,
    /// `0x0101`: ML-DSA-65 signatures (FIPS 204), pure mode.
    MlDsa65,
}

impl Suite {
    /// The two-byte identifier written on the wire.
    pub const fn id(self) -> u16 {
        match self {
            Suite::MlKem768HkdfSha256Aes256Gcm => 0x0001,
            Suite::SharedHkdfSha256Aes256Gcm => 0x0003,
            Suite::MlDsa65 => 0x0101,
        }
    }

    /// Looks up a suite by its wire identifier.
    pub fn from_id(id: u16) -> Result<Self, Error> {
        match id {
            0x0001 => Ok(Suite::MlKem768HkdfSha256Aes256Gcm),
            0x0003 => Ok(Suite::SharedHkdfSha256Aes256Gcm),
            0x0101 => Ok(Suite::MlDsa65),
            other => Err(Error::UnsupportedSuite(other)),
        }
    }
}
