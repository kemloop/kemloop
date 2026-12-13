use core::fmt;

/// Errors returned by this crate.
///
/// Decryption failures are deliberately reported as a single [`Error::Decryption`]
/// value, without saying which check failed, so that an attacker learns nothing
/// from the error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The input does not start with the expected magic bytes.
    BadMagic,
    /// The format version is not supported by this implementation.
    UnsupportedVersion(u8),
    /// The algorithm suite is not supported by this implementation.
    UnsupportedSuite(u16),
    /// The input has the wrong length.
    BadLength,
    /// The ML-KEM public key failed the FIPS 203 input check.
    InvalidPublicKey,
    /// The envelope could not be authenticated or decrypted.
    Decryption,
    /// The plaintext is larger than the suite allows.
    TooLarge,
    /// The operating system's random number generator failed.
    Randomness,
    /// A signature did not verify.
    BadSignature,
    /// An address is not valid Bech32 with the `kem` prefix and 20 bytes.
    BadAddress,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::BadMagic => write!(f, "not a Kemloop object (bad magic bytes)"),
            Error::UnsupportedVersion(v) => write!(f, "unsupported format version {v}"),
            Error::UnsupportedSuite(s) => write!(f, "unsupported algorithm suite 0x{s:04x}"),
            Error::BadLength => write!(f, "input has the wrong length"),
            Error::InvalidPublicKey => write!(f, "invalid ML-KEM-768 public key"),
            Error::Decryption => write!(f, "decryption failed"),
            Error::TooLarge => write!(f, "plaintext too large for this suite"),
            Error::Randomness => write!(f, "operating system random number generator failed"),
            Error::BadSignature => write!(f, "signature verification failed"),
            Error::BadAddress => write!(f, "invalid Kemloop address"),
        }
    }
}

impl std::error::Error for Error {}
