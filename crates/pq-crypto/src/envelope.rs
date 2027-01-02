//! Envelopes: content encrypted to one recipient's public key.
//!
//! Layout of a version-1 envelope (all integers big-endian), see `spec/02-envelope.md`:
//!
//! | Offset | Length | Field |
//! |---|---|---|
//! | 0 | 4 | magic `"KLPE"` |
//! | 4 | 1 | format version, `0x01` |
//! | 5 | 2 | suite, `0x0001` |
//! | 7 | 1088 | ML-KEM-768 ciphertext `c` |
//! | 1095 | n + 16 | AES-256-GCM ciphertext and tag |
//!
//! Key schedule:
//!
//! ```text
//! (c, ss)      = ML-KEM-768.Encaps(ek)
//! info         = "kemloop/pq-crypto/envelope/v1" || 0x00 || SHA3-256(ek)
//! key || nonce = HKDF-SHA256(salt = "", ikm = ss, info, L = 44)
//! body         = AES-256-GCM(key, nonce, plaintext, aad = header || associated_data)
//! ```
//!
//! An envelope of suite `0x0003` ([`seal_shared`]) is for people who already share
//! a secret: instead of `c` it has a random 32-byte salt, and
//! `key || nonce = HKDF-SHA256(salt, ikm = secret, info = "kemloop/pq-crypto/shared-envelope/v1", L = 44)`.
//!
//! The nonce can be derived instead of sent because every envelope uses a fresh
//! ML-KEM shared secret, or a fresh salt, so a (key, nonce) pair is never reused.

use aes_gcm::aead::{Aead, KeyInit, Nonce, Payload};
use aes_gcm::{Aes256Gcm, Key};
use hkdf::Hkdf;
use libcrux_ml_kem::mlkem768::{self, MlKem768Ciphertext};
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::keys::{parse_prefix, prefix, PREFIX_LEN};
use crate::{random_bytes, Error, PublicKey, SecretKey, Suite};

/// Magic bytes of an envelope.
pub const MAGIC: [u8; 4] = *b"KLPE";
/// Current envelope format version.
pub const VERSION: u8 = 1;
/// Length of an ML-KEM-768 ciphertext (FIPS 203, Table 3).
pub const MLKEM768_CT_LEN: usize = 1088;
/// Length of the authenticated header: prefix + ML-KEM ciphertext.
pub const HEADER_LEN: usize = PREFIX_LEN + MLKEM768_CT_LEN;
/// Length of the AES-GCM authentication tag.
pub const TAG_LEN: usize = 16;
/// Bytes an envelope adds to the plaintext.
pub const OVERHEAD: usize = HEADER_LEN + TAG_LEN;
/// Largest plaintext accepted by suite `0x0001`: the AES-GCM limit of 2^36 − 32 bytes
/// (NIST SP 800-38D §5.2.1.1). Large files will use a chunked suite instead.
pub const MAX_PLAINTEXT_LEN: u64 = (1 << 36) - 32;

/// Domain-separation label for the key derivation of version-1 envelopes.
pub const KDF_LABEL: &[u8] = b"kemloop/pq-crypto/envelope/v1";

/// Encrypts `plaintext` to `recipient`.
///
/// `associated_data` is authenticated but not stored in the envelope: the
/// recipient must pass the same bytes to [`open`]. Use an empty slice if there
/// is none.
pub fn seal(
    recipient: &PublicKey,
    plaintext: &[u8],
    associated_data: &[u8],
) -> Result<Vec<u8>, Error> {
    let m = Zeroizing::new(random_bytes::<32>()?);
    seal_derandomized(recipient, plaintext, associated_data, *m)
}

/// [`seal`] with caller-supplied ML-KEM encapsulation randomness `m`.
///
/// Only for reproducible test vectors: reusing `m` breaks confidentiality.
/// Exposed as [`crate::hazmat::seal_derandomized`].
pub(crate) fn seal_derandomized(
    recipient: &PublicKey,
    plaintext: &[u8],
    associated_data: &[u8],
    m: [u8; 32],
) -> Result<Vec<u8>, Error> {
    if plaintext.len() as u64 > MAX_PLAINTEXT_LEN {
        return Err(Error::TooLarge);
    }
    let (ct, ss) = mlkem768::encapsulate(&recipient.ek, m);

    let mut out = Vec::with_capacity(OVERHEAD + plaintext.len());
    out.extend_from_slice(&prefix(MAGIC, VERSION, Suite::MlKem768HkdfSha256Aes256Gcm));
    out.extend_from_slice(ct.as_slice());

    let (cipher, nonce) = derive(&Zeroizing::new(ss), recipient)?;
    let aad = [&out[..], associated_data].concat();
    let body = cipher
        .encrypt(
            &nonce,
            Payload {
                msg: plaintext,
                aad: &aad,
            },
        )
        .map_err(|_| Error::TooLarge)?;
    out.extend_from_slice(&body);
    Ok(out)
}

/// Decrypts an envelope produced by [`seal`] for `recipient`.
///
/// Fails with [`Error::Decryption`] if the envelope was not made for this key,
/// was modified, or `associated_data` differs from the one used to seal it.
pub fn open(
    recipient: &SecretKey,
    envelope: &[u8],
    associated_data: &[u8],
) -> Result<Vec<u8>, Error> {
    let suite = parse_prefix(envelope, MAGIC, VERSION)?;
    match suite {
        Suite::MlKem768HkdfSha256Aes256Gcm => {}
        other => return Err(Error::UnsupportedSuite(other.id())),
    }
    if envelope.len() < OVERHEAD {
        return Err(Error::BadLength);
    }
    let (header, body) = envelope.split_at(HEADER_LEN);
    let ct_bytes: [u8; MLKEM768_CT_LEN] = header[PREFIX_LEN..]
        .try_into()
        .map_err(|_| Error::BadLength)?;
    let ct = MlKem768Ciphertext::from(ct_bytes);

    // ML-KEM decapsulation never fails: an invalid ciphertext yields a
    // pseudorandom secret (implicit rejection) and AES-GCM then rejects it.
    let ss = Zeroizing::new(mlkem768::decapsulate(recipient.pair().private_key(), &ct));
    let (cipher, nonce) = derive(&ss, &recipient.public_key())?;
    let aad = [header, associated_data].concat();
    cipher
        .decrypt(
            &nonce,
            Payload {
                msg: body,
                aad: &aad,
            },
        )
        .map_err(|_| Error::Decryption)
}

/// HKDF-SHA256 key schedule shared by [`seal`] and [`open`].
fn derive(ss: &[u8; 32], recipient: &PublicKey) -> Result<(Aes256Gcm, Nonce<Aes256Gcm>), Error> {
    let okm = derive_okm(ss, recipient)?;
    let key = Key::<Aes256Gcm>::try_from(&okm[..32]).map_err(|_| Error::BadLength)?;
    let nonce = Nonce::<Aes256Gcm>::try_from(&okm[32..]).map_err(|_| Error::BadLength)?;
    Ok((Aes256Gcm::new(&key), nonce))
}

pub(crate) fn derive_okm(
    ss: &[u8; 32],
    recipient: &PublicKey,
) -> Result<Zeroizing<[u8; 44]>, Error> {
    let mut info = Vec::with_capacity(KDF_LABEL.len() + 1 + 32);
    info.extend_from_slice(KDF_LABEL);
    info.push(0x00);
    info.extend_from_slice(&recipient.fingerprint());
    let mut okm = Zeroizing::new([0u8; 44]);
    Hkdf::<Sha256>::new(None, ss)
        .expand(&info, okm.as_mut())
        .map_err(|_| Error::BadLength)?;
    Ok(okm)
}

/// Domain-separation label for the key derivation of shared-secret envelopes.
pub const SHARED_KDF_LABEL: &[u8] = b"kemloop/pq-crypto/shared-envelope/v1";
/// Length of the salt of a shared-secret envelope.
pub const SALT_LEN: usize = 32;
/// Bytes a shared-secret envelope adds to the plaintext.
pub const SHARED_OVERHEAD: usize = PREFIX_LEN + SALT_LEN + TAG_LEN;

/// Derives 32 bytes from a secret, for one purpose (`label`) and `context`:
/// `HKDF-SHA256(salt = "", ikm = secret, info = label || 0x00 || context, L = 32)`.
pub fn derive_secret(secret: &[u8; 32], label: &[u8], context: &[u8]) -> Zeroizing<[u8; 32]> {
    let info = [label, &[0], context].concat();
    let mut out = Zeroizing::new([0u8; 32]);
    Hkdf::<Sha256>::new(None, secret)
        .expand(&info, out.as_mut())
        .expect("32 bytes is a valid length");
    out
}

/// Encrypts `plaintext` for whoever has `secret` (suite `0x0003`).
/// `associated_data` is as in [`seal`].
pub fn seal_shared(
    secret: &[u8; 32],
    plaintext: &[u8],
    associated_data: &[u8],
) -> Result<Vec<u8>, Error> {
    seal_shared_derandomized(secret, plaintext, associated_data, random_bytes()?)
}

/// [`seal_shared`] with a caller-supplied salt, which must never be used twice.
/// Exposed as [`crate::hazmat::seal_shared_derandomized`].
pub(crate) fn seal_shared_derandomized(
    secret: &[u8; 32],
    plaintext: &[u8],
    associated_data: &[u8],
    salt: [u8; SALT_LEN],
) -> Result<Vec<u8>, Error> {
    if plaintext.len() as u64 > MAX_PLAINTEXT_LEN {
        return Err(Error::TooLarge);
    }
    let mut out = Vec::with_capacity(SHARED_OVERHEAD + plaintext.len());
    out.extend_from_slice(&prefix(MAGIC, VERSION, Suite::SharedHkdfSha256Aes256Gcm));
    out.extend_from_slice(&salt);
    let (cipher, nonce) = derive_shared(secret, &salt)?;
    let aad = [&out[..], associated_data].concat();
    let payload = Payload {
        msg: plaintext,
        aad: &aad,
    };
    let body = cipher
        .encrypt(&nonce, payload)
        .map_err(|_| Error::TooLarge)?;
    out.extend_from_slice(&body);
    Ok(out)
}

/// Decrypts an envelope produced by [`seal_shared`].
pub fn open_shared(
    secret: &[u8; 32],
    envelope: &[u8],
    associated_data: &[u8],
) -> Result<Vec<u8>, Error> {
    match parse_prefix(envelope, MAGIC, VERSION)? {
        Suite::SharedHkdfSha256Aes256Gcm => {}
        other => return Err(Error::UnsupportedSuite(other.id())),
    }
    if envelope.len() < SHARED_OVERHEAD {
        return Err(Error::BadLength);
    }
    let (header, body) = envelope.split_at(PREFIX_LEN + SALT_LEN);
    let (cipher, nonce) = derive_shared(secret, &header[PREFIX_LEN..])?;
    let aad = [header, associated_data].concat();
    let payload = Payload {
        msg: body,
        aad: &aad,
    };
    cipher
        .decrypt(&nonce, payload)
        .map_err(|_| Error::Decryption)
}

fn derive_shared(secret: &[u8; 32], salt: &[u8]) -> Result<(Aes256Gcm, Nonce<Aes256Gcm>), Error> {
    let mut okm = Zeroizing::new([0u8; 44]);
    Hkdf::<Sha256>::new(Some(salt), secret)
        .expand(SHARED_KDF_LABEL, okm.as_mut())
        .map_err(|_| Error::BadLength)?;
    let key = Key::<Aes256Gcm>::try_from(&okm[..32]).map_err(|_| Error::BadLength)?;
    let nonce = Nonce::<Aes256Gcm>::try_from(&okm[32..]).map_err(|_| Error::BadLength)?;
    Ok((Aes256Gcm::new(&key), nonce))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_secret_round_trip_and_refusals() {
        let secret = [7; 32];
        let env = seal_shared(&secret, b"hello", b"ad").unwrap();
        assert_eq!(env.len(), 5 + SHARED_OVERHEAD);
        assert_eq!(open_shared(&secret, &env, b"ad").unwrap(), b"hello");
        assert_ne!(env, seal_shared(&secret, b"hello", b"ad").unwrap());
        assert_eq!(open_shared(&[8; 32], &env, b"ad"), Err(Error::Decryption));
        assert_eq!(open_shared(&secret, &env, b""), Err(Error::Decryption));
        for pos in [0, 4, 6, 7, 38, 39, env.len() - 1] {
            let mut bad = env.clone();
            bad[pos] ^= 1;
            assert!(open_shared(&secret, &bad, b"ad").is_err(), "{pos}");
        }
        let short = &env[..SHARED_OVERHEAD - 1];
        assert_eq!(open_shared(&secret, short, b"ad"), Err(Error::BadLength));
        // The two suites are never confused.
        let sk = SecretKey::generate().unwrap();
        assert_eq!(open(&sk, &env, b"ad"), Err(Error::UnsupportedSuite(3)));
        let other = seal(&sk.public_key(), b"x", b"").unwrap();
        assert_eq!(
            open_shared(&secret, &other, b""),
            Err(Error::UnsupportedSuite(1))
        );
    }

    #[test]
    fn derived_secrets_differ_by_purpose_and_context() {
        let d = |label: &[u8], context: &[u8]| *derive_secret(&[1; 32], label, context);
        assert_eq!(d(b"a", b"1"), d(b"a", b"1"));
        assert_ne!(d(b"a", b"1"), d(b"a", b"2"));
        assert_ne!(d(b"a", b"1"), d(b"b", b"1"));
    }

    #[test]
    fn round_trip() {
        let sk = SecretKey::generate().unwrap();
        let pk = sk.public_key();
        for len in [0usize, 1, 15, 16, 17, 1000, 65_537] {
            let msg: Vec<u8> = (0..len).map(|i| i as u8).collect();
            let env = seal(&pk, &msg, b"ad").unwrap();
            assert_eq!(env.len(), msg.len() + OVERHEAD);
            assert_eq!(open(&sk, &env, b"ad").unwrap(), msg);
        }
    }

    #[test]
    fn wrong_key_fails() {
        let a = SecretKey::generate().unwrap();
        let b = SecretKey::generate().unwrap();
        let env = seal(&a.public_key(), b"secret", b"").unwrap();
        assert_eq!(open(&b, &env, b""), Err(Error::Decryption));
    }

    #[test]
    fn wrong_associated_data_fails() {
        let sk = SecretKey::generate().unwrap();
        let env = seal(&sk.public_key(), b"secret", b"one").unwrap();
        assert_eq!(open(&sk, &env, b"two"), Err(Error::Decryption));
    }

    #[test]
    fn every_flipped_bit_in_a_sample_is_rejected() {
        let sk = SecretKey::generate().unwrap();
        let env = seal(&sk.public_key(), b"secret message", b"").unwrap();
        // Positions in the prefix, the KEM ciphertext, the body and the tag.
        for pos in [
            0,
            4,
            5,
            6,
            7,
            500,
            HEADER_LEN - 1,
            HEADER_LEN,
            env.len() - 1,
        ] {
            let mut bad = env.clone();
            bad[pos] ^= 0x01;
            assert!(open(&sk, &bad, b"").is_err(), "bit flip at {pos} accepted");
        }
    }

    #[test]
    fn truncated_envelopes_are_rejected() {
        let sk = SecretKey::generate().unwrap();
        let env = seal(&sk.public_key(), b"x", b"").unwrap();
        for len in [0, 3, 6, 7, HEADER_LEN, OVERHEAD - 1, env.len() - 1] {
            assert!(
                open(&sk, &env[..len], b"").is_err(),
                "length {len} accepted"
            );
        }
    }

    #[test]
    fn unknown_version_and_suite_are_reported() {
        let sk = SecretKey::generate().unwrap();
        let mut env = seal(&sk.public_key(), b"x", b"").unwrap();
        env[4] = 2;
        assert_eq!(open(&sk, &env, b""), Err(Error::UnsupportedVersion(2)));
        env[4] = 1;
        env[6] = 9;
        assert_eq!(open(&sk, &env, b""), Err(Error::UnsupportedSuite(9)));
    }

    #[test]
    fn key_encodings_round_trip() {
        let sk = SecretKey::generate().unwrap();
        let sk2 = SecretKey::from_bytes(&sk.to_bytes()).unwrap();
        assert_eq!(sk.seed(), sk2.seed());
        let pk = sk.public_key();
        let pk2 = PublicKey::from_bytes(&pk.to_bytes()).unwrap();
        assert_eq!(pk.as_raw(), pk2.as_raw());
        assert!(PublicKey::from_bytes(&sk.to_bytes()).is_err());
    }
}
