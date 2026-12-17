//! Known-answer tests for `spec/test-vectors/kemloop/device-v1.json` (spec/01 §6).
//!
//! Device certificates (`KLDC`) from fixed seeds, signed with the FIPS 204
//! deterministic variant (all-zero randomness), so every value is compared byte
//! for byte; plus encodings that must be refused. The same file is checked by
//! the chain's Go code (Cloudflare CIRCL) and by
//! `spec/test-vectors/tools/check_device.py`.
//!
//! Regenerate with `KEMLOOP_REGEN_VECTORS=1 cargo test -p pq-crypto --test device_vectors`
//! (only when the format changes on purpose; record why in the changelog).

use pq_crypto::device::{DEVICE_CERTIFICATE_LEN, DEVICE_CONTEXT};
use pq_crypto::{hazmat, DeviceCertificate, IdentityKey};
use serde_json::{json, Value};

const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/test-vectors/kemloop/device-v1.json"
);

/// (account seed, device seed, issued_at).
const CASES: [([u8; 32], [u8; 32], u64); 2] = [
    ([0xa1; 32], [0xd1; 32], 1_800_000_000),
    ([0xb0; 32], [0xd2; 32], 1_800_000_600),
];

fn cert(account: [u8; 32], device: [u8; 32], at: u64) -> DeviceCertificate {
    hazmat::device_certificate_derandomized(
        &IdentityKey::from_seed(&account),
        &IdentityKey::from_seed(&device).verifying_key(),
        at,
        [0; 32],
    )
    .unwrap()
}

fn generate() -> Value {
    let valid: Vec<Value> = CASES
        .iter()
        .map(|&(a, d, at)| {
            let c = cert(a, d, at);
            json!({
                "account_seed": hex::encode(a),
                "device_seed": hex::encode(d),
                "account_address_hex": hex::encode(c.account().as_bytes()),
                "account_address": c.account().to_string(),
                "device_key": hex::encode(c.device_key().as_raw()),
                "device_fingerprint": hex::encode(c.device_key().fingerprint()),
                "issued_at": at,
                "kldc": hex::encode(c.to_bytes()),
            })
        })
        .collect();

    let (a, d, at) = CASES[0];
    let good = cert(a, d, at).to_bytes();
    let mut invalid = Vec::new();
    let mut bad = |why: &str, bytes: Vec<u8>| {
        invalid.push(json!({ "why": why, "kldc": hex::encode(bytes) }));
    };
    let mut b = good.clone();
    b[7 + 1952 + 1952 + 7] ^= 1;
    bad("issued_at changed after signing", b);
    let mut b = good.clone();
    b[7 + 1952 + 100] ^= 1;
    bad("device key changed after signing", b);
    // Signed by the device key itself while naming the account key.
    let self_signed = cert(d, d, at).to_bytes();
    let mut b = self_signed.clone();
    b[7..7 + 1952].copy_from_slice(&good[7..7 + 1952]);
    bad("signed by the device key, not the account key", b);
    let mut b = good.clone();
    b[4] = 2;
    bad("unknown format version", b);
    bad("truncated", good[..good.len() - 1].to_vec());

    json!({
        "description": "Kemloop device certificates v1 (spec/01-identities-and-addresses.md §6): an account's identity key (ML-DSA-65) certifies a device key. KLDC = \"KLDC\" || 0x01 || 0x0101 || account key (1952) || device key (1952) || issued_at (u64 big endian) || ML-DSA-65 signature (3309) by the account key over all preceding bytes, context \"kemloop/device/v1\". Keys come from 32-byte seeds (FIPS 204 ML-DSA.KeyGen_internal); signatures use the deterministic variant (all-zero randomness). Invalid encodings must be refused.",
        "generator": "crates/pq-crypto/tests/device_vectors.rs",
        "context": String::from_utf8(DEVICE_CONTEXT.to_vec()).unwrap(),
        "length": DEVICE_CERTIFICATE_LEN,
        "valid": valid,
        "invalid": invalid,
    })
}

#[test]
fn device_vectors() {
    let fresh = generate();
    if std::env::var_os("KEMLOOP_REGEN_VECTORS").is_some() {
        std::fs::write(PATH, serde_json::to_string_pretty(&fresh).unwrap() + "\n").unwrap();
    }
    let stored: Value = serde_json::from_str(
        &std::fs::read_to_string(PATH).expect("vector file missing; regenerate it"),
    )
    .unwrap();
    assert_eq!(
        stored, fresh,
        "device-v1.json differs from the code's output"
    );

    for v in stored["valid"].as_array().unwrap() {
        let c = DeviceCertificate::from_bytes(&hex::decode(v["kldc"].as_str().unwrap()).unwrap())
            .unwrap();
        assert_eq!(c.account().to_string(), v["account_address"]);
    }
    for v in stored["invalid"].as_array().unwrap() {
        let b = hex::decode(v["kldc"].as_str().unwrap()).unwrap();
        assert!(DeviceCertificate::from_bytes(&b).is_err(), "{}", v["why"]);
    }
}
