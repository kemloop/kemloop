//! The sender's signed delivery receipt (`KLRC`, `spec/03-packets-and-receipts.md` §3).

use pq_crypto::sign::MLDSA65_SIG_LEN;
use pq_crypto::{Address, IdentityKey, Signature, VerifyingKey};
use sha3::{Digest, Sha3_256};

use crate::codec::{prefix, Reader, Writer};
use crate::fragment::{FragmentParams, Fragmented};
use crate::{Digest32, Error};

/// Magic of a receipt.
pub const RECEIPT_MAGIC: [u8; 4] = *b"KLRC";
/// Receipt format version.
pub const RECEIPT_VERSION: u8 = 1;
/// Signature suite: ML-DSA-65.
pub const SUITE_ML_DSA_65: u16 = 0x0101;
/// ML-DSA-65 context string for receipts (FIPS 204 `ctx`).
pub const RECEIPT_CONTEXT: &[u8] = b"kemloop/receipt/v1";
/// Default time a packet stays in the mailbox: 72 hours.
pub const DEFAULT_TTL_SECS: u64 = 72 * 3600;

/// The fields of a receipt, signed by the sender.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    /// The sender's ML-DSA-65 public key, included so anyone can verify offline.
    pub sender_key: VerifyingKey,
    /// The recipient's address.
    pub recipient: Address,
    /// SHA3-256 fingerprint of the recipient's receive key used for the envelope.
    pub receive_key: Digest32,
    /// `SHA3-256(envelope)`.
    pub packet_id: Digest32,
    /// Merkle root over fragment digests.
    pub fragment_root: Digest32,
    /// Envelope length in bytes.
    pub envelope_len: u64,
    /// Erasure-code parameters.
    pub params: FragmentParams,
    /// Unix seconds.
    pub created_at: u64,
    /// Unix seconds after which nodes may delete the fragments.
    pub expires_at: u64,
    /// Amount locked for the nodes, in the smallest token unit (0 until phase 4).
    pub payment: u64,
}

impl Receipt {
    /// Fills a receipt from a fragmented packet, expiring after [`DEFAULT_TTL_SECS`].
    pub fn for_packet(
        sender_key: VerifyingKey,
        recipient: Address,
        receive_key: Digest32,
        packet: &Fragmented,
        params: FragmentParams,
        envelope_len: u64,
        created_at: u64,
    ) -> Self {
        Self {
            sender_key,
            recipient,
            receive_key,
            packet_id: packet.packet_id,
            fragment_root: packet.fragment_root,
            envelope_len,
            params,
            created_at,
            expires_at: created_at.saturating_add(DEFAULT_TTL_SECS),
            payment: 0,
        }
    }

    /// The sender's address, derived from [`Receipt::sender_key`].
    pub fn sender(&self) -> Address {
        self.sender_key.address()
    }

    /// The bytes covered by the signature (everything except the signature).
    ///
    /// `"KLRC" ‖ 0x01 ‖ 0x0101 ‖ sender(20) ‖ sender_key(1952) ‖ recipient(20) ‖
    /// receive_key(32) ‖ packet_id(32) ‖ fragment_root(32) ‖ envelope_len u64 ‖
    /// k u8 ‖ n u8 ‖ created_at u64 ‖ expires_at u64 ‖ payment u64`
    pub fn signed_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        prefix(&mut w, RECEIPT_MAGIC, RECEIPT_VERSION, SUITE_ML_DSA_65);
        w.bytes(self.sender().as_bytes())
            .bytes(self.sender_key.as_raw())
            .bytes(self.recipient.as_bytes())
            .bytes(&self.receive_key)
            .bytes(&self.packet_id)
            .bytes(&self.fragment_root)
            .u64(self.envelope_len)
            .u8(self.params.k)
            .u8(self.params.n)
            .u64(self.created_at)
            .u64(self.expires_at)
            .u64(self.payment);
        w.0
    }

    /// Signs the receipt. `key` must be the identity key matching `sender_key`.
    pub fn sign(self, key: &IdentityKey) -> Result<SignedReceipt, Error> {
        if key.verifying_key() != self.sender_key {
            return Err(Error::Mismatch);
        }
        let signature = key.sign(&self.signed_bytes(), RECEIPT_CONTEXT)?;
        Ok(SignedReceipt {
            receipt: self,
            signature,
        })
    }
}

/// A receipt with the sender's signature.
#[derive(Clone, Debug)]
pub struct SignedReceipt {
    /// The signed fields.
    pub receipt: Receipt,
    /// ML-DSA-65 signature over [`Receipt::signed_bytes`] with context [`RECEIPT_CONTEXT`].
    pub signature: Signature,
}

impl SignedReceipt {
    /// Checks the signature and basic consistency (parameters, times).
    pub fn verify(&self) -> Result<(), Error> {
        let r = &self.receipt;
        r.params.validate()?;
        if r.expires_at <= r.created_at || r.envelope_len == 0 {
            return Err(Error::Malformed);
        }
        r.sender_key
            .verify(&r.signed_bytes(), RECEIPT_CONTEXT, &self.signature)?;
        Ok(())
    }

    /// `signed_bytes ‖ signature(3309)`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = self.receipt.signed_bytes();
        b.extend_from_slice(self.signature.as_bytes());
        b
    }

    /// `SHA3-256(to_bytes())`: how attestations refer to this receipt.
    pub fn digest(&self) -> Digest32 {
        Sha3_256::digest(self.to_bytes()).into()
    }

    /// Parses and verifies a receipt.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        r.prefix(RECEIPT_MAGIC, RECEIPT_VERSION, SUITE_ML_DSA_65)?;
        let sender: [u8; 20] = r.array()?;
        let sender_key = VerifyingKey::from_raw(r.take(pq_crypto::sign::MLDSA65_VK_LEN)?)?;
        if sender_key.address().as_bytes() != &sender {
            return Err(Error::Mismatch);
        }
        let receipt = Receipt {
            sender_key,
            recipient: Address(r.array()?),
            receive_key: r.array()?,
            packet_id: r.array()?,
            fragment_root: r.array()?,
            envelope_len: r.u64()?,
            params: FragmentParams {
                k: r.u8()?,
                n: r.u8()?,
            },
            created_at: r.u64()?,
            expires_at: r.u64()?,
            payment: r.u64()?,
        };
        let signature = Signature::from_bytes(r.take(MLDSA65_SIG_LEN)?)?;
        r.finish()?;
        let signed = Self { receipt, signature };
        signed.verify()?;
        Ok(signed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fragment::fragment;

    #[test]
    fn sign_encode_parse_verify() {
        let alice = IdentityKey::from_seed(&[1; 32]);
        let bob = IdentityKey::from_seed(&[2; 32]);
        let env = vec![7u8; 3000];
        let p = FragmentParams::default();
        let f = fragment(&env, p).unwrap();
        let r = Receipt::for_packet(
            alice.verifying_key(),
            bob.verifying_key().address(),
            [9; 32],
            &f,
            p,
            env.len() as u64,
            1_800_000_000,
        );
        let s = r.clone().sign(&alice).unwrap();
        s.verify().unwrap();
        let bytes = s.to_bytes();
        assert_eq!(bytes.len(), 7 + 20 + 1952 + 20 + 32 * 3 + 8 + 2 + 24 + 3309);
        let back = SignedReceipt::from_bytes(&bytes).unwrap();
        assert_eq!(back.receipt, r);
        assert_eq!(back.digest(), s.digest());

        let mut bad = bytes.clone();
        bad[7 + 20 + 1952] ^= 1; // recipient
        assert!(SignedReceipt::from_bytes(&bad).is_err());
        assert!(r.sign(&bob).is_err());
    }
}
