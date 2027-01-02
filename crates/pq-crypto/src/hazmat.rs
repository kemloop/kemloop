//! Low-level operations for test vectors and cross-implementation tests.
//!
//! **Hazardous.** Nothing here is needed to encrypt or decrypt: use
//! [`envelope::seal`](crate::envelope::seal) and [`envelope::open`](crate::envelope::open).
//! Functions that take explicit randomness destroy confidentiality if that
//! randomness is ever reused or predictable.

use libcrux_ml_kem::mlkem768::{self, MlKem768Ciphertext};
use zeroize::Zeroizing;

use crate::envelope::MLKEM768_CT_LEN;
use crate::{DeviceCertificate, Error, IdentityKey, PublicKey, SecretKey, Signature, VerifyingKey};

/// Raw ML-KEM-768 encapsulation with explicit randomness `m` (FIPS 203, ML-KEM.Encaps_internal).
pub fn mlkem768_encapsulate_derandomized(
    pk: &PublicKey,
    m: [u8; 32],
) -> ([u8; MLKEM768_CT_LEN], Zeroizing<[u8; 32]>) {
    let (ct, ss) = mlkem768::encapsulate(&pk.ek, m);
    (*ct.as_slice(), Zeroizing::new(ss))
}

/// Raw ML-KEM-768 decapsulation (FIPS 203, ML-KEM.Decaps).
pub fn mlkem768_decapsulate(sk: &SecretKey, ct: &[u8]) -> Result<Zeroizing<[u8; 32]>, Error> {
    let ct: [u8; MLKEM768_CT_LEN] = ct.try_into().map_err(|_| Error::BadLength)?;
    let ct = MlKem768Ciphertext::from(ct);
    Ok(Zeroizing::new(mlkem768::decapsulate(
        sk.pair().private_key(),
        &ct,
    )))
}

/// The 2400-byte expanded ML-KEM-768 decapsulation key (FIPS 203 `dk`),
/// for libraries such as liboqs that do not accept the 64-byte seed.
pub fn mlkem768_expanded_decapsulation_key(sk: &SecretKey) -> Zeroizing<Vec<u8>> {
    Zeroizing::new(sk.pair().sk().to_vec())
}

/// The 44 bytes `key || nonce` produced by the envelope key schedule for shared secret `ss`.
pub fn envelope_v1_key_schedule(
    ss: &[u8; 32],
    recipient: &PublicKey,
) -> Result<Zeroizing<[u8; 44]>, Error> {
    crate::envelope::derive_okm(ss, recipient)
}

/// [`envelope::seal`](crate::envelope::seal) with explicit ML-KEM randomness `m`.
pub fn seal_derandomized(
    recipient: &PublicKey,
    plaintext: &[u8],
    associated_data: &[u8],
    m: [u8; 32],
) -> Result<Vec<u8>, Error> {
    crate::envelope::seal_derandomized(recipient, plaintext, associated_data, m)
}

/// [`envelope::seal_shared`](crate::envelope::seal_shared) with an explicit salt.
pub fn seal_shared_derandomized(
    secret: &[u8; 32],
    plaintext: &[u8],
    associated_data: &[u8],
    salt: [u8; 32],
) -> Result<Vec<u8>, Error> {
    crate::envelope::seal_shared_derandomized(secret, plaintext, associated_data, salt)
}

/// ML-DSA-65 signing with explicit randomness `rnd` (all zeros: deterministic variant).
pub fn mldsa65_sign_derandomized(
    key: &IdentityKey,
    message: &[u8],
    context: &[u8],
    rnd: [u8; 32],
) -> Result<Signature, Error> {
    key.sign_with_randomness(message, context, rnd)
}

/// The 4032-byte expanded ML-DSA-65 signing key, for libraries that do not accept the seed.
pub fn mldsa65_expanded_signing_key(key: &IdentityKey) -> Zeroizing<Vec<u8>> {
    let _ = key.signing_key();
    Zeroizing::new(key.expanded().to_vec())
}

/// [`DeviceCertificate::issue`] with explicit signing randomness `rnd` (all zeros:
/// deterministic), for test vectors.
pub fn device_certificate_derandomized(
    account: &IdentityKey,
    device_key: &VerifyingKey,
    issued_at: u64,
    rnd: [u8; 32],
) -> Result<DeviceCertificate, Error> {
    DeviceCertificate::issue_with_randomness(account, device_key, issued_at, rnd)
}
