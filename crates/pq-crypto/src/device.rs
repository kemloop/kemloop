//! Device certificates (`KLDC`, spec/01 §6, ADR 0009).
//!
//! An account can use several devices. Each device has its own ML-DSA-65 key,
//! and the account's identity key signs a certificate that names it:
//!
//! ```text
//! "KLDC" ‖ 0x01 ‖ 0x0101 ‖ account key (1952) ‖ device key (1952) ‖ issued_at u64
//!        ‖ signature (3309)
//! ```
//!
//! The signature is made by the account (identity) key over every byte before
//! it, under the FIPS 204 context `kemloop/device/v1`. A device signs with its
//! own key and shows the certificate to prove that it speaks for the account;
//! the identity key itself can stay on one device (or offline).

use crate::keys::{parse_prefix, prefix, PREFIX_LEN};
use crate::sign::{MLDSA65_SIG_LEN, MLDSA65_VK_LEN};
use crate::{Address, Error, IdentityKey, Signature, Suite, VerifyingKey};

/// Magic bytes of a device certificate.
pub const DEVICE_CERTIFICATE_MAGIC: [u8; 4] = *b"KLDC";
/// Current format version of device certificates.
pub const DEVICE_CERTIFICATE_VERSION: u8 = 1;
/// FIPS 204 context of the certificate signature.
pub const DEVICE_CONTEXT: &[u8] = b"kemloop/device/v1";
/// Length of an encoded certificate.
pub const DEVICE_CERTIFICATE_LEN: usize = PREFIX_LEN + 2 * MLDSA65_VK_LEN + 8 + MLDSA65_SIG_LEN;
const SIGNED_LEN: usize = DEVICE_CERTIFICATE_LEN - MLDSA65_SIG_LEN;

/// A device key certified by an account's identity key. A value of this type
/// always has a valid signature.
#[derive(Clone, PartialEq, Eq)]
pub struct DeviceCertificate {
    account_key: VerifyingKey,
    device_key: VerifyingKey,
    issued_at: u64,
    signature: Signature,
}

fn signed_bytes(account_key: &VerifyingKey, device_key: &VerifyingKey, issued_at: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(SIGNED_LEN);
    out.extend_from_slice(&prefix(
        DEVICE_CERTIFICATE_MAGIC,
        DEVICE_CERTIFICATE_VERSION,
        Suite::MlDsa65,
    ));
    out.extend_from_slice(account_key.as_raw());
    out.extend_from_slice(device_key.as_raw());
    out.extend_from_slice(&issued_at.to_be_bytes());
    out
}

impl DeviceCertificate {
    /// Certifies `device_key` for the account of `account` (its identity key).
    pub fn issue(
        account: &IdentityKey,
        device_key: &VerifyingKey,
        issued_at: u64,
    ) -> Result<Self, Error> {
        let account_key = account.verifying_key();
        let signature = account.sign(
            &signed_bytes(&account_key, device_key, issued_at),
            DEVICE_CONTEXT,
        )?;
        Ok(Self {
            account_key,
            device_key: device_key.clone(),
            issued_at,
            signature,
        })
    }

    pub(crate) fn issue_with_randomness(
        account: &IdentityKey,
        device_key: &VerifyingKey,
        issued_at: u64,
        rnd: [u8; 32],
    ) -> Result<Self, Error> {
        let account_key = account.verifying_key();
        let signature = account.sign_with_randomness(
            &signed_bytes(&account_key, device_key, issued_at),
            DEVICE_CONTEXT,
            rnd,
        )?;
        Ok(Self {
            account_key,
            device_key: device_key.clone(),
            issued_at,
            signature,
        })
    }

    /// Decodes a certificate and checks its signature.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        match parse_prefix(bytes, DEVICE_CERTIFICATE_MAGIC, DEVICE_CERTIFICATE_VERSION)? {
            Suite::MlDsa65 => {}
            other => return Err(Error::UnsupportedSuite(other.id())),
        }
        if bytes.len() != DEVICE_CERTIFICATE_LEN {
            return Err(Error::BadLength);
        }
        let mut at = PREFIX_LEN;
        let mut take = |n: usize| {
            let s = &bytes[at..at + n];
            at += n;
            s
        };
        let account_key = VerifyingKey::from_raw(take(MLDSA65_VK_LEN))?;
        let device_key = VerifyingKey::from_raw(take(MLDSA65_VK_LEN))?;
        let issued_at = u64::from_be_bytes(take(8).try_into().unwrap());
        let signature = Signature::from_bytes(take(MLDSA65_SIG_LEN))?;
        account_key.verify(&bytes[..SIGNED_LEN], DEVICE_CONTEXT, &signature)?;
        Ok(Self {
            account_key,
            device_key,
            issued_at,
            signature,
        })
    }

    /// Encodes the certificate.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = signed_bytes(&self.account_key, &self.device_key, self.issued_at);
        out.extend_from_slice(self.signature.as_bytes());
        out
    }

    /// The account this device speaks for.
    pub fn account(&self) -> Address {
        self.account_key.address()
    }

    /// The account's identity key.
    pub fn account_key(&self) -> &VerifyingKey {
        &self.account_key
    }

    /// The certified device key.
    pub fn device_key(&self) -> &VerifyingKey {
        &self.device_key
    }

    /// When the certificate was issued (Unix seconds).
    pub fn issued_at(&self) -> u64 {
        self.issued_at
    }
}

impl core::fmt::Debug for DeviceCertificate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "DeviceCertificate({} device {:02x?})",
            self.account(),
            &self.device_key.fingerprint()[..4]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_and_check() {
        let account = IdentityKey::generate().unwrap();
        let device = IdentityKey::generate().unwrap();
        let c = DeviceCertificate::issue(&account, &device.verifying_key(), 42).unwrap();
        let bytes = c.to_bytes();
        assert_eq!(bytes.len(), DEVICE_CERTIFICATE_LEN);
        let d = DeviceCertificate::from_bytes(&bytes).unwrap();
        assert_eq!(d, c);
        assert_eq!(d.account(), account.verifying_key().address());
        assert_eq!(d.device_key(), &device.verifying_key());
        assert_eq!(d.issued_at(), 42);

        // Any change breaks the signature, and a certificate signed by the device
        // itself does not speak for the account.
        for i in [
            0,
            10,
            PREFIX_LEN + MLDSA65_VK_LEN + 5,
            SIGNED_LEN - 1,
            SIGNED_LEN + 7,
        ] {
            let mut b = bytes.clone();
            b[i] ^= 1;
            assert!(DeviceCertificate::from_bytes(&b).is_err(), "byte {i}");
        }
        let forged = DeviceCertificate::issue(&device, &device.verifying_key(), 42).unwrap();
        let mut b = forged.to_bytes();
        b[PREFIX_LEN..PREFIX_LEN + MLDSA65_VK_LEN]
            .copy_from_slice(account.verifying_key().as_raw());
        assert_eq!(DeviceCertificate::from_bytes(&b), Err(Error::BadSignature));
        assert!(DeviceCertificate::from_bytes(&bytes[..bytes.len() - 1]).is_err());
    }
}
