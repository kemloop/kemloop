//! Signed attestations (`KLAT`, `spec/04-attestations.md`).

use pq_crypto::sign::{MLDSA65_SIG_LEN, MLDSA65_VK_LEN};
use pq_crypto::{Address, IdentityKey, Signature, VerifyingKey};
use sha3::{Digest, Sha3_256};

use crate::codec::{prefix, Reader, Writer};
use crate::receipt::SUITE_ML_DSA_65;
use crate::{Digest32, Error};

/// Magic of an attestation.
pub const ATTESTATION_MAGIC: [u8; 4] = *b"KLAT";
/// Attestation format version.
pub const ATTESTATION_VERSION: u8 = 1;
/// ML-DSA-65 context string for attestations.
pub const ATTESTATION_CONTEXT: &[u8] = b"kemloop/attestation/v1";

/// What an attestation states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AttestationKind {
    /// The recipient rebuilt, checked and opened the packet.
    Collected = 0x01,
    /// The packet expired uncollected.
    Expired = 0x02,
    /// A software release was published (subject = release digest).
    Release = 0x10,
}

impl AttestationKind {
    fn from_u8(v: u8) -> Result<Self, Error> {
        match v {
            0x01 => Ok(Self::Collected),
            0x02 => Ok(Self::Expired),
            0x10 => Ok(Self::Release),
            _ => Err(Error::Malformed),
        }
    }
}

/// A signed attestation.
#[derive(Clone, Debug)]
pub struct Attestation {
    /// What happened.
    pub kind: AttestationKind,
    /// `packet_id`, or the release digest.
    pub subject: Digest32,
    /// SHA3-256 of the sender's encoded receipt (all zeros for releases).
    pub receipt: Digest32,
    /// The signer's public key.
    pub signer_key: VerifyingKey,
    /// Unix seconds.
    pub time: u64,
    /// ML-DSA-65 over [`Attestation::signed_bytes`] with context [`ATTESTATION_CONTEXT`].
    pub signature: Signature,
}

fn signed_bytes(
    kind: AttestationKind,
    subject: &Digest32,
    receipt: &Digest32,
    signer_key: &VerifyingKey,
    time: u64,
) -> Vec<u8> {
    let mut w = Writer::new();
    prefix(
        &mut w,
        ATTESTATION_MAGIC,
        ATTESTATION_VERSION,
        SUITE_ML_DSA_65,
    );
    w.u8(kind as u8)
        .bytes(subject)
        .bytes(receipt)
        .bytes(signer_key.address().as_bytes())
        .bytes(signer_key.as_raw())
        .u64(time);
    w.0
}

impl Attestation {
    /// Creates and signs an attestation.
    pub fn sign(
        key: &IdentityKey,
        kind: AttestationKind,
        subject: Digest32,
        receipt: Digest32,
        time: u64,
    ) -> Result<Self, Error> {
        let signer_key = key.verifying_key();
        let msg = signed_bytes(kind, &subject, &receipt, &signer_key, time);
        let signature = key.sign(&msg, ATTESTATION_CONTEXT)?;
        Ok(Self {
            kind,
            subject,
            receipt,
            signer_key,
            time,
            signature,
        })
    }

    /// The signer's address.
    pub fn signer(&self) -> Address {
        self.signer_key.address()
    }

    /// `"KLAT" ‖ 0x01 ‖ 0x0101 ‖ kind u8 ‖ subject(32) ‖ receipt(32) ‖ signer(20) ‖
    /// signer_key(1952) ‖ time u64`.
    pub fn signed_bytes(&self) -> Vec<u8> {
        signed_bytes(
            self.kind,
            &self.subject,
            &self.receipt,
            &self.signer_key,
            self.time,
        )
    }

    /// Checks the signature.
    pub fn verify(&self) -> Result<(), Error> {
        self.signer_key
            .verify(&self.signed_bytes(), ATTESTATION_CONTEXT, &self.signature)?;
        Ok(())
    }

    /// `signed_bytes ‖ signature(3309)`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = self.signed_bytes();
        b.extend_from_slice(self.signature.as_bytes());
        b
    }

    /// `SHA3-256(to_bytes())`: the leaf used when attestations are batched on chain.
    pub fn digest(&self) -> Digest32 {
        Sha3_256::digest(self.to_bytes()).into()
    }

    /// Parses and verifies an attestation.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        r.prefix(ATTESTATION_MAGIC, ATTESTATION_VERSION, SUITE_ML_DSA_65)?;
        let kind = AttestationKind::from_u8(r.u8()?)?;
        let subject = r.array()?;
        let receipt = r.array()?;
        let signer: [u8; 20] = r.array()?;
        let signer_key = VerifyingKey::from_raw(r.take(MLDSA65_VK_LEN)?)?;
        if signer_key.address().as_bytes() != &signer {
            return Err(Error::Mismatch);
        }
        let time = r.u64()?;
        let signature = Signature::from_bytes(r.take(MLDSA65_SIG_LEN)?)?;
        r.finish()?;
        let a = Self {
            kind,
            subject,
            receipt,
            signer_key,
            time,
            signature,
        };
        a.verify()?;
        Ok(a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_tamper() {
        let bob = IdentityKey::from_seed(&[2; 32]);
        let a = Attestation::sign(&bob, AttestationKind::Collected, [1; 32], [2; 32], 42).unwrap();
        let bytes = a.to_bytes();
        let back = Attestation::from_bytes(&bytes).unwrap();
        assert_eq!(back.signer(), bob.verifying_key().address());
        assert_eq!(back.digest(), a.digest());
        let mut bad = bytes.clone();
        bad[8] ^= 1;
        assert!(Attestation::from_bytes(&bad).is_err());
        let mut bad = bytes;
        bad[7] = 0x03;
        assert_eq!(Attestation::from_bytes(&bad).unwrap_err(), Error::Malformed);
    }
}
