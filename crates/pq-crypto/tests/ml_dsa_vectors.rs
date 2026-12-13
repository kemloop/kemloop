//! ML-DSA-65 known-answer tests against NIST ACVP vectors (external interface, pure mode).

use libcrux_ml_dsa::ml_dsa_65::{self, MLDSA65SigningKey};
use pq_crypto::{hazmat, IdentityKey, Signature, VerifyingKey};
use serde_json::Value;

fn load() -> Value {
    let p = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/test-vectors/nist-acvp/ml-dsa-65.json"
    );
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn h(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

#[test]
fn keygen() {
    let doc = load();
    let cases = doc["keygen"].as_array().unwrap();
    assert!(!cases.is_empty());
    for t in cases {
        let seed: [u8; 32] = h(&t["seed"]).try_into().unwrap();
        let id = IdentityKey::from_seed(&seed);
        assert_eq!(
            id.verifying_key().as_raw(),
            h(&t["pk"]),
            "tcId {}",
            t["tcId"]
        );
        assert_eq!(
            hazmat::mldsa65_expanded_signing_key(&id).as_slice(),
            h(&t["sk"]),
            "tcId {}",
            t["tcId"]
        );
    }
}

#[test]
fn siggen() {
    let doc = load();
    let cases = doc["siggen"].as_array().unwrap();
    assert!(!cases.is_empty());
    for t in cases {
        let sk = MLDSA65SigningKey::new(h(&t["sk"]).try_into().unwrap());
        let rnd: [u8; 32] = h(&t["rnd"]).try_into().unwrap();
        let sig = ml_dsa_65::sign(&sk, &h(&t["message"]), &h(&t["context"]), rnd).unwrap();
        assert_eq!(sig.as_slice(), h(&t["signature"]), "tcId {}", t["tcId"]);
        // The pq-crypto verifier must accept it.
        let vk = VerifyingKey::from_raw(&h(&t["pk"])).unwrap();
        vk.verify(
            &h(&t["message"]),
            &h(&t["context"]),
            &Signature::from_bytes(sig.as_slice()).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn sigver() {
    let doc = load();
    let cases = doc["sigver"].as_array().unwrap();
    assert!(!cases.is_empty());
    for t in cases {
        let vk = VerifyingKey::from_raw(&h(&t["pk"])).unwrap();
        let ok = match Signature::from_bytes(&h(&t["signature"])) {
            Ok(sig) => vk
                .verify(&h(&t["message"]), &h(&t["context"]), &sig)
                .is_ok(),
            Err(_) => false,
        };
        assert_eq!(
            ok,
            t["valid"].as_bool().unwrap(),
            "tcId {} ({})",
            t["tcId"],
            t["reason"]
        );
    }
}
