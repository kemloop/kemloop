//! Regenerates `spec/test-vectors/kemloop/envelope-v1.json`.
//!
//! ```sh
//! cargo run -p pq-crypto --example generate_vectors > spec/test-vectors/kemloop/envelope-v1.json
//! ```
//!
//! The inputs are fixed byte patterns, so the output is deterministic. The file is
//! checked independently by `crates/pq-crypto-interop` (RustCrypto `ml-kem`) and by
//! `spec/test-vectors/tools/check_envelope.py` (OpenSSL through Python `cryptography`).

use pq_crypto::{envelope, hazmat, SecretKey};
use serde_json::json;
use sha3::{Digest, Sha3_256};

/// `n` bytes of SHA3-256 in counter mode over `label`, as a simple public pattern.
fn pattern(label: &str, n: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i: u32 = 0;
    while out.len() < n {
        let mut h = Sha3_256::new();
        h.update(label.as_bytes());
        h.update(i.to_be_bytes());
        out.extend_from_slice(&h.finalize());
        i += 1;
    }
    out.truncate(n);
    out
}

fn main() {
    let cases: [(&str, Vec<u8>, &[u8]); 4] = [
        ("empty plaintext, no associated data", Vec::new(), b""),
        (
            "short text with associated data",
            b"Hello, Kemloop!".to_vec(),
            b"kemloop test",
        ),
        ("one AES block", pattern("plaintext-16", 16), b""),
        ("1000 bytes", pattern("plaintext-1000", 1000), b"mailbox:1"),
    ];

    let mut vectors = Vec::new();
    for (i, (name, plaintext, aad)) in cases.iter().enumerate() {
        let seed: [u8; 64] = pattern(&format!("seed-{i}"), 64).try_into().unwrap();
        let m: [u8; 32] = pattern(&format!("m-{i}"), 32).try_into().unwrap();

        let sk = SecretKey::from_seed(&seed);
        let pk = sk.public_key();
        let (ct, ss) = hazmat::mlkem768_encapsulate_derandomized(&pk, m);
        let okm = hazmat::envelope_v1_key_schedule(&ss, &pk).unwrap();
        let env = hazmat::seal_derandomized(&pk, plaintext, aad, m).unwrap();
        assert_eq!(&env[7..7 + envelope::MLKEM768_CT_LEN], &ct[..]);
        assert_eq!(envelope::open(&sk, &env, aad).unwrap(), *plaintext);

        vectors.push(json!({
            "name": name,
            "seed": hex::encode(seed),
            "ek": hex::encode(pk.as_raw()),
            "ek_sha3_256": hex::encode(pk.fingerprint()),
            "m": hex::encode(m),
            "kem_ciphertext": hex::encode(ct),
            "shared_secret": hex::encode(*ss),
            "aes_key": hex::encode(&okm[..32]),
            "aes_nonce": hex::encode(&okm[32..]),
            "plaintext": hex::encode(plaintext),
            "associated_data": hex::encode(aad),
            "envelope": hex::encode(&env),
        }));
    }

    let doc = json!({
        "description": "Kemloop envelope format version 1, suite 0x0001 (ML-KEM-768 + HKDF-SHA256 + AES-256-GCM). See spec/02-envelope.md.",
        "generator": "cargo run -p pq-crypto --example generate_vectors",
        "kdf_label": String::from_utf8(envelope::KDF_LABEL.to_vec()).unwrap(),
        "vectors": vectors,
    });
    println!("{}", serde_json::to_string_pretty(&doc).unwrap());
}
