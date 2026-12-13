//! Known-answer tests against the published vectors in `spec/test-vectors/`.

use libcrux_ml_kem::mlkem768::{self, MlKem768Ciphertext, MlKem768PrivateKey};
use pq_crypto::{envelope, hazmat, PublicKey, SecretKey};
use serde_json::Value;

fn load(path: &str) -> Value {
    let full = format!(
        "{}/../../spec/test-vectors/{path}",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"));
    serde_json::from_str(&text).unwrap()
}

fn h(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

fn arr<const N: usize>(v: &Value) -> [u8; N] {
    h(v).try_into().unwrap()
}

#[test]
fn nist_acvp_keygen() {
    let doc = load("nist-acvp/ml-kem-768.json");
    let cases = doc["keygen"].as_array().unwrap();
    assert!(!cases.is_empty());
    for t in cases {
        let mut seed = [0u8; 64];
        seed[..32].copy_from_slice(&h(&t["d"]));
        seed[32..].copy_from_slice(&h(&t["z"]));
        let sk = SecretKey::from_seed(&seed);
        assert_eq!(sk.public_key().as_raw(), h(&t["ek"]), "tcId {}", t["tcId"]);
        assert_eq!(
            hazmat::mlkem768_expanded_decapsulation_key(&sk).as_slice(),
            h(&t["dk"]),
            "tcId {}",
            t["tcId"]
        );
    }
}

#[test]
fn nist_acvp_encapsulation() {
    let doc = load("nist-acvp/ml-kem-768.json");
    for t in doc["encapsulation"].as_array().unwrap() {
        let pk = PublicKey::from_raw(&h(&t["ek"])).unwrap();
        let (ct, ss) = hazmat::mlkem768_encapsulate_derandomized(&pk, arr(&t["m"]));
        assert_eq!(ct.to_vec(), h(&t["c"]), "tcId {}", t["tcId"]);
        assert_eq!(ss.to_vec(), h(&t["k"]), "tcId {}", t["tcId"]);
    }
}

#[test]
fn nist_acvp_decapsulation_including_implicit_rejection() {
    let doc = load("nist-acvp/ml-kem-768.json");
    for t in doc["decapsulation"].as_array().unwrap() {
        let dk = MlKem768PrivateKey::from(arr::<2400>(&t["dk"]));
        let ct = MlKem768Ciphertext::from(arr::<1088>(&t["c"]));
        let k = mlkem768::decapsulate(&dk, &ct);
        assert_eq!(
            k.to_vec(),
            h(&t["k"]),
            "tcId {} ({})",
            t["tcId"],
            t["reason"]
        );
    }
}

#[test]
fn nist_acvp_encapsulation_key_check() {
    let doc = load("nist-acvp/ml-kem-768.json");
    for t in doc["encapsulation_key_check"].as_array().unwrap() {
        let valid = t["valid"].as_bool().unwrap();
        assert_eq!(
            PublicKey::from_raw(&h(&t["ek"])).is_ok(),
            valid,
            "tcId {} ({})",
            t["tcId"],
            t["reason"]
        );
    }
}

#[test]
fn nist_acvp_decapsulation_key_check() {
    let doc = load("nist-acvp/ml-kem-768.json");
    for t in doc["decapsulation_key_check"].as_array().unwrap() {
        let dk = MlKem768PrivateKey::from(arr::<2400>(&t["dk"]));
        assert_eq!(
            mlkem768::portable::validate_private_key_only(&dk),
            t["valid"].as_bool().unwrap(),
            "tcId {} ({})",
            t["tcId"],
            t["reason"]
        );
    }
}

#[test]
fn kemloop_envelope_v1() {
    let doc = load("kemloop/envelope-v1.json");
    assert_eq!(
        doc["kdf_label"].as_str().unwrap().as_bytes(),
        envelope::KDF_LABEL
    );
    for v in doc["vectors"].as_array().unwrap() {
        let name = v["name"].as_str().unwrap();
        let sk = SecretKey::from_seed(&arr(&v["seed"]));
        let pk = sk.public_key();
        assert_eq!(pk.as_raw(), h(&v["ek"]), "{name}");
        assert_eq!(pk.fingerprint().to_vec(), h(&v["ek_sha3_256"]), "{name}");

        let (ct, ss) = hazmat::mlkem768_encapsulate_derandomized(&pk, arr(&v["m"]));
        assert_eq!(ct.to_vec(), h(&v["kem_ciphertext"]), "{name}");
        assert_eq!(ss.to_vec(), h(&v["shared_secret"]), "{name}");

        let okm = hazmat::envelope_v1_key_schedule(&ss, &pk).unwrap();
        assert_eq!(okm[..32].to_vec(), h(&v["aes_key"]), "{name}");
        assert_eq!(okm[32..].to_vec(), h(&v["aes_nonce"]), "{name}");

        let pt = h(&v["plaintext"]);
        let ad = h(&v["associated_data"]);
        let env = hazmat::seal_derandomized(&pk, &pt, &ad, arr(&v["m"])).unwrap();
        assert_eq!(env, h(&v["envelope"]), "{name}");
        assert_eq!(envelope::open(&sk, &env, &ad).unwrap(), pt, "{name}");
    }
}
