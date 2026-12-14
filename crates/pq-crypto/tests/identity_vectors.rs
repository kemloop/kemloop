//! Known-answer tests for `spec/test-vectors/kemloop/identity-v1.json` (spec/01).
//!
//! Everything in the file is deterministic: keys come from fixed seeds and the
//! signatures use the FIPS 204 deterministic variant (all-zero randomness), so the
//! test compares every value byte for byte. The same file is checked by the chain's
//! Go code (Cloudflare CIRCL and the Cosmos SDK) and by
//! `spec/test-vectors/tools/check_identity.py`.
//!
//! Regenerate with `KEMLOOP_REGEN_VECTORS=1 cargo test -p pq-crypto --test identity_vectors`
//! (only when the format changes on purpose; record why in the changelog).

use pq_crypto::{hazmat, Address, IdentityKey, Signature, VerifyingKey};
use serde_json::{json, Value};

const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/test-vectors/kemloop/identity-v1.json"
);

fn seeds() -> Vec<[u8; 32]> {
    let mut counting = [0u8; 32];
    for (i, b) in counting.iter_mut().enumerate() {
        *b = i as u8;
    }
    vec![[0x00; 32], counting, [0xa1; 32], [0xb0; 32]]
}

/// (description, message, signing context, other context that must not verify).
type SignatureCase = (&'static str, &'static [u8], &'static [u8], &'static [u8]);

const SIGNATURES: [SignatureCase; 3] = [
    (
        "receipt context",
        b"Kemloop identity vector",
        b"kemloop/receipt/v1",
        b"kemloop/attestation/v1",
    ),
    (
        "attestation context",
        b"Kemloop identity vector",
        b"kemloop/attestation/v1",
        b"kemloop/receipt/v1",
    ),
    (
        "empty context, as chain transactions",
        b"",
        b"",
        b"kemloop/receipt/v1",
    ),
];

fn key_case(seed: &[u8; 32]) -> Value {
    let key = IdentityKey::from_seed(seed);
    let vk = key.verifying_key();
    json!({
        "seed": hex::encode(seed),
        "klik": hex::encode(&*key.to_bytes()),
        "klvk": hex::encode(vk.to_bytes()),
        "fingerprint": hex::encode(vk.fingerprint()),
        "address_hex": hex::encode(vk.address().as_bytes()),
        "address": vk.address().to_string(),
    })
}

fn signature_case((description, message, context, wrong): SignatureCase) -> Value {
    let key = IdentityKey::from_seed(&[0xa1; 32]);
    let sig = hazmat::mldsa65_sign_derandomized(&key, message, context, [0; 32]).unwrap();
    json!({
        "description": description,
        "seed": hex::encode([0xa1u8; 32]),
        "message": hex::encode(message),
        "context": hex::encode(context),
        "signature": hex::encode(sig.as_bytes()),
        "wrong_context": hex::encode(wrong),
    })
}

fn generate() -> Value {
    json!({
        "description": "Kemloop identities v1 (spec/01-identities-and-addresses.md): ML-DSA-65 keys from 32-byte seeds (FIPS 204 ML-DSA.KeyGen_internal), their KLIK and KLVK encodings, SHA3-256 fingerprints, addresses (SHA-256 of the raw key, first 20 bytes, Bech32 \"kem\"), and deterministic signatures (all-zero randomness) under the protocol's FIPS 204 contexts.",
        "generator": "crates/pq-crypto/tests/identity_vectors.rs",
        "keys": seeds().iter().map(key_case).collect::<Vec<_>>(),
        "signatures": SIGNATURES.into_iter().map(signature_case).collect::<Vec<_>>(),
    })
}

fn unhex(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

#[test]
fn identity_vectors() {
    if std::env::var_os("KEMLOOP_REGEN_VECTORS").is_some() {
        let s = serde_json::to_string_pretty(&generate()).unwrap() + "\n";
        std::fs::write(PATH, s).unwrap();
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(PATH).unwrap()).unwrap();
    assert_eq!(v, generate(), "identity-v1.json does not match the code");

    for k in v["keys"].as_array().unwrap() {
        // Decoding works from the stored bytes alone.
        let key = IdentityKey::from_bytes(&unhex(&k["klik"])).unwrap();
        let vk = VerifyingKey::from_bytes(&unhex(&k["klvk"])).unwrap();
        assert_eq!(key.verifying_key(), vk);
        let addr: Address = k["address"].as_str().unwrap().parse().unwrap();
        assert_eq!(addr, vk.address());
    }
    for s in v["signatures"].as_array().unwrap() {
        let key = IdentityKey::from_seed(&unhex(&s["seed"]).try_into().unwrap());
        let vk = key.verifying_key();
        let sig = Signature::from_bytes(&unhex(&s["signature"])).unwrap();
        let (msg, ctx) = (unhex(&s["message"]), unhex(&s["context"]));
        vk.verify(&msg, &ctx, &sig).expect("signature verifies");
        assert!(vk.verify(&msg, &unhex(&s["wrong_context"]), &sig).is_err());
    }
}
