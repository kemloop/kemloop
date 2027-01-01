//! Directory objects for automatic delivery (`spec/05-mailbox-protocol.md` §7):
//! one-time keys that a device publishes for others to take (`KLPR`), and the
//! signed query with which a device reads its account's inbox (`KLIQ`).
//!
//! Both are signed by the device's key: the identity key on the device that
//! holds it, or a linked device's own key with its [`DeviceCertificate`]
//! (ADR 0009). [`device_authorized`] checks that the key speaks for the account.

use pq_crypto::sign::{MLDSA65_SIG_LEN, MLDSA65_VK_LEN};
use pq_crypto::{Address, DeviceCertificate, IdentityKey, PublicKey, Signature, VerifyingKey};
use sha3::{Digest, Sha3_256};

use crate::codec::{prefix, Reader, Writer};
use crate::receipt::SUITE_ML_DSA_65;
use crate::{Digest32, Error};

/// Magic of a published one-time key.
pub const PREKEY_MAGIC: [u8; 4] = *b"KLPR";
/// Magic of an inbox query.
pub const INBOX_QUERY_MAGIC: [u8; 4] = *b"KLIQ";
/// Format version of both objects.
pub const DIRECTORY_VERSION: u8 = 1;
/// ML-DSA-65 context string for published keys.
pub const PREKEY_CONTEXT: &[u8] = b"kemloop/prekey/v1";
/// ML-DSA-65 context string for inbox queries.
pub const INBOX_QUERY_CONTEXT: &[u8] = b"kemloop/inbox/v1";
/// Largest payload of a published key (an MLS key package is about 6 KiB, about
/// 18 KiB when its credential is a device certificate).
pub const MAX_PREKEY_PAYLOAD: usize = 32 * 1024;

/// What a published key is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum PrekeyKind {
    /// A one-time ML-KEM-768 receive key (`KLPK`), to encrypt one packet to the device.
    ReceiveKey = 0x01,
    /// An MLS key package (a `KLCM` frame of kind 1), to add the device to one conversation.
    KeyPackage = 0x02,
    /// A receive key that nodes give out again and again once the device has no
    /// [`PrekeyKind::ReceiveKey`] left (ADR 0022).
    LastReceiveKey = 0x03,
    /// The same for [`PrekeyKind::KeyPackage`]; the key package carries the MLS
    /// `last_resort` extension.
    LastKeyPackage = 0x04,
}

impl PrekeyKind {
    /// Every kind, in wire order.
    pub const ALL: [Self; 4] = [
        Self::ReceiveKey,
        Self::KeyPackage,
        Self::LastReceiveKey,
        Self::LastKeyPackage,
    ];
    /// The kinds that are given out once. Only these can be asked for.
    pub const ONE_TIME: [Self; 2] = [Self::ReceiveKey, Self::KeyPackage];

    /// The kind that nodes give out when a device has none of this one left.
    /// `None` if this already is a last resort.
    pub fn last_resort(self) -> Option<Self> {
        match self {
            Self::ReceiveKey => Some(Self::LastReceiveKey),
            Self::KeyPackage => Some(Self::LastKeyPackage),
            Self::LastReceiveKey | Self::LastKeyPackage => None,
        }
    }

    /// Parses the wire value.
    pub fn from_u8(v: u8) -> Result<Self, Error> {
        match v {
            0x01 => Ok(Self::ReceiveKey),
            0x02 => Ok(Self::KeyPackage),
            0x03 => Ok(Self::LastReceiveKey),
            0x04 => Ok(Self::LastKeyPackage),
            _ => Err(Error::Malformed),
        }
    }
}

/// Whether `device_key` speaks for `account`: it is the account's identity key,
/// or `certificate` (already verified when parsed) certifies it for the account.
pub fn device_authorized(
    account: &Address,
    device_key: &VerifyingKey,
    certificate: Option<&DeviceCertificate>,
) -> bool {
    if device_key.address() == *account {
        return true;
    }
    certificate.is_some_and(|c| c.account() == *account && c.device_key() == device_key)
}

/// The fields of a published one-time key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prekey {
    /// What the payload is.
    pub kind: PrekeyKind,
    /// The account the device belongs to.
    pub account: Address,
    /// The device's signing key (the identity key, or a linked device's key).
    pub device_key: VerifyingKey,
    /// Unix seconds.
    pub created_at: u64,
    /// Unix seconds after which nodes delete it and senders must not use it.
    pub expires_at: u64,
    /// The key itself: a `KLPK` public key, or a `KLCM` key-package frame.
    pub payload: Vec<u8>,
}

impl Prekey {
    /// `"KLPR" ‖ 0x01 ‖ 0x0101 ‖ kind u8 ‖ account(20) ‖ device_key(1952) ‖
    /// created_at u64 ‖ expires_at u64 ‖ var(payload)`
    pub fn signed_bytes(&self) -> Vec<u8> {
        let mut w = Writer::new();
        prefix(&mut w, PREKEY_MAGIC, DIRECTORY_VERSION, SUITE_ML_DSA_65);
        w.u8(self.kind as u8)
            .bytes(self.account.as_bytes())
            .bytes(self.device_key.as_raw())
            .u64(self.created_at)
            .u64(self.expires_at)
            .var(&self.payload);
        w.0
    }

    /// Signs with the device key, which must match [`Prekey::device_key`].
    pub fn sign(self, key: &IdentityKey) -> Result<SignedPrekey, Error> {
        if key.verifying_key() != self.device_key {
            return Err(Error::Mismatch);
        }
        let signature = key.sign(&self.signed_bytes(), PREKEY_CONTEXT)?;
        let signed = SignedPrekey {
            prekey: self,
            signature,
        };
        signed.verify()?;
        Ok(signed)
    }
}

/// A published one-time key with the device's signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedPrekey {
    /// The signed fields.
    pub prekey: Prekey,
    /// ML-DSA-65 over [`Prekey::signed_bytes`] with context [`PREKEY_CONTEXT`].
    pub signature: Signature,
}

impl SignedPrekey {
    /// Checks the signature, the times and the payload. Whether the device
    /// speaks for the account is checked separately ([`device_authorized`]).
    pub fn verify(&self) -> Result<(), Error> {
        let p = &self.prekey;
        if p.expires_at <= p.created_at
            || p.payload.is_empty()
            || p.payload.len() > MAX_PREKEY_PAYLOAD
        {
            return Err(Error::Malformed);
        }
        if matches!(p.kind, PrekeyKind::ReceiveKey | PrekeyKind::LastReceiveKey) {
            PublicKey::from_bytes(&p.payload)?;
        }
        p.device_key
            .verify(&p.signed_bytes(), PREKEY_CONTEXT, &self.signature)?;
        Ok(())
    }

    /// `signed_bytes ‖ signature(3309)`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = self.prekey.signed_bytes();
        b.extend_from_slice(self.signature.as_bytes());
        b
    }

    /// `SHA3-256(to_bytes())`.
    pub fn id(&self) -> Digest32 {
        Sha3_256::digest(self.to_bytes()).into()
    }

    /// Parses and verifies a published key.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        r.prefix(PREKEY_MAGIC, DIRECTORY_VERSION, SUITE_ML_DSA_65)?;
        let prekey = Prekey {
            kind: PrekeyKind::from_u8(r.u8()?)?,
            account: Address(r.array()?),
            device_key: VerifyingKey::from_raw(r.take(MLDSA65_VK_LEN)?)?,
            created_at: r.u64()?,
            expires_at: r.u64()?,
            payload: r.var()?.to_vec(),
        };
        let signature = Signature::from_bytes(r.take(MLDSA65_SIG_LEN)?)?;
        r.finish()?;
        let signed = Self { prekey, signature };
        signed.verify()?;
        Ok(signed)
    }
}

/// A device's signed request to list its account's inbox after a position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InboxQuery {
    /// The account whose inbox is read.
    pub account: Address,
    /// The asking device's key.
    pub device_key: VerifyingKey,
    /// List entries after this `(created_at, packet_id)` position (all zeros: from the start).
    pub after: (u64, Digest32),
    /// Unix seconds when the query was made; nodes refuse stale queries.
    pub time: u64,
    /// ML-DSA-65 over the preceding fields with context [`INBOX_QUERY_CONTEXT`].
    pub signature: Signature,
}

fn query_signed_bytes(
    account: &Address,
    device_key: &VerifyingKey,
    after: &(u64, Digest32),
    time: u64,
) -> Vec<u8> {
    let mut w = Writer::new();
    prefix(
        &mut w,
        INBOX_QUERY_MAGIC,
        DIRECTORY_VERSION,
        SUITE_ML_DSA_65,
    );
    w.bytes(account.as_bytes())
        .bytes(device_key.as_raw())
        .u64(after.0)
        .bytes(&after.1)
        .u64(time);
    w.0
}

impl InboxQuery {
    /// Signs a query for `account` with the device key.
    pub fn sign(
        key: &IdentityKey,
        account: Address,
        after: (u64, Digest32),
        time: u64,
    ) -> Result<Self, Error> {
        let device_key = key.verifying_key();
        let signature = key.sign(
            &query_signed_bytes(&account, &device_key, &after, time),
            INBOX_QUERY_CONTEXT,
        )?;
        Ok(Self {
            account,
            device_key,
            after,
            time,
            signature,
        })
    }

    /// The bytes the signature covers: [`InboxQuery::to_bytes`] without the signature.
    pub fn signed_bytes(&self) -> Vec<u8> {
        query_signed_bytes(&self.account, &self.device_key, &self.after, self.time)
    }

    /// Checks the signature.
    pub fn verify(&self) -> Result<(), Error> {
        self.device_key
            .verify(&self.signed_bytes(), INBOX_QUERY_CONTEXT, &self.signature)?;
        Ok(())
    }

    /// `"KLIQ" ‖ 0x01 ‖ 0x0101 ‖ account(20) ‖ device_key(1952) ‖ after_created u64 ‖
    /// after_packet(32) ‖ time u64 ‖ signature(3309)`.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut b = self.signed_bytes();
        b.extend_from_slice(self.signature.as_bytes());
        b
    }

    /// Parses and verifies a query.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        r.prefix(INBOX_QUERY_MAGIC, DIRECTORY_VERSION, SUITE_ML_DSA_65)?;
        let q = Self {
            account: Address(r.array()?),
            device_key: VerifyingKey::from_raw(r.take(MLDSA65_VK_LEN)?)?,
            after: (r.u64()?, r.array()?),
            time: r.u64()?,
            signature: Signature::from_bytes(r.take(MLDSA65_SIG_LEN)?)?,
        };
        r.finish()?;
        q.verify()?;
        Ok(q)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pq_crypto::SecretKey;

    #[test]
    fn prekey_roundtrip_and_tamper() {
        let phone = IdentityKey::from_seed(&[3; 32]);
        let account = phone.verifying_key().address();
        let rk = SecretKey::generate().unwrap().public_key().to_bytes();
        let p = Prekey {
            kind: PrekeyKind::ReceiveKey,
            account,
            device_key: phone.verifying_key(),
            created_at: 1_800_000_000,
            expires_at: 1_800_000_000 + 30 * 86400,
            payload: rk,
        };
        let s = p.clone().sign(&phone).unwrap();
        let bytes = s.to_bytes();
        assert_eq!(bytes.len(), 7 + 1 + 20 + 1952 + 16 + 4 + 1191 + 3309);
        let back = SignedPrekey::from_bytes(&bytes).unwrap();
        assert_eq!(back, s);
        assert_eq!(back.id(), s.id());
        assert!(device_authorized(&account, &s.prekey.device_key, None));

        let mut bad = bytes.clone();
        bad[8] ^= 1; // account
        assert!(SignedPrekey::from_bytes(&bad).is_err());
        // A receive key must be a KLPK public key.
        let junk = Prekey {
            payload: vec![1, 2, 3],
            ..p.clone()
        };
        assert!(junk.sign(&phone).is_err());
        // Only the device key signs.
        assert_eq!(
            p.sign(&IdentityKey::from_seed(&[4; 32])).unwrap_err(),
            Error::Mismatch
        );
    }

    #[test]
    fn linked_devices_need_a_certificate() {
        let identity = IdentityKey::from_seed(&[5; 32]);
        let laptop = IdentityKey::from_seed(&[6; 32]);
        let account = identity.verifying_key().address();
        let cert = DeviceCertificate::issue(&identity, &laptop.verifying_key(), 1).unwrap();
        let other = IdentityKey::from_seed(&[7; 32]);
        let other_cert = DeviceCertificate::issue(&other, &laptop.verifying_key(), 1).unwrap();
        assert!(!device_authorized(&account, &laptop.verifying_key(), None));
        assert!(device_authorized(
            &account,
            &laptop.verifying_key(),
            Some(&cert)
        ));
        assert!(!device_authorized(
            &account,
            &laptop.verifying_key(),
            Some(&other_cert)
        ));
        assert!(!device_authorized(
            &account,
            &other.verifying_key(),
            Some(&cert)
        ));
    }

    #[test]
    fn inbox_query_roundtrip() {
        let phone = IdentityKey::from_seed(&[8; 32]);
        let account = phone.verifying_key().address();
        let q = InboxQuery::sign(&phone, account, (5, [9; 32]), 1_800_000_000).unwrap();
        let bytes = q.to_bytes();
        assert_eq!(bytes.len(), 7 + 20 + 1952 + 8 + 32 + 8 + 3309);
        assert_eq!(InboxQuery::from_bytes(&bytes).unwrap(), q);
        let mut bad = bytes;
        bad[7 + 20 + 1952] ^= 1; // after
        assert!(InboxQuery::from_bytes(&bad).is_err());
    }
}
