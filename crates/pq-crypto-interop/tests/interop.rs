//! Cross-implementation tests: pq-crypto (libcrux) against liboqs and RustCrypto `ml-kem`.
//!
//! If two independent implementations agree on random keys and on the published
//! vectors, a bug in one of them is very unlikely to go unnoticed.

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::Aes256Gcm;
use hkdf::Hkdf;
use ml_kem::{DecapsulationKey, MlKem768};
use oqs::kem::{Algorithm, Kem};
use oqs::sig::{Algorithm as SigAlgorithm, Sig};
use pq_crypto::{envelope, hazmat, IdentityKey, PublicKey, SecretKey, Signature, VerifyingKey};
use serde_json::Value;
use sha2::Sha256;
use sha3::{Digest, Sha3_256};

const ROUNDS: usize = 50;

fn liboqs() -> Kem {
    oqs::init();
    Kem::new(Algorithm::MlKem768).expect("liboqs built without ML-KEM-768")
}

/// liboqs generates the key and encapsulates; pq-crypto decapsulates.
#[test]
fn liboqs_encapsulates_pq_crypto_decapsulates() {
    let kem = liboqs();
    for _ in 0..ROUNDS {
        let sk = SecretKey::generate().unwrap();
        let pk = sk.public_key();
        let ek = kem.public_key_from_bytes(pk.as_raw()).unwrap();
        let (ct, ss_oqs) = kem.encapsulate(ek).unwrap();
        let ss = hazmat::mlkem768_decapsulate(&sk, ct.as_ref()).unwrap();
        assert_eq!(ss.as_slice(), ss_oqs.as_ref());
    }
}

/// pq-crypto encapsulates to a liboqs key; liboqs decapsulates.
#[test]
fn pq_crypto_encapsulates_liboqs_decapsulates() {
    let kem = liboqs();
    for i in 0..ROUNDS {
        let (pk_oqs, sk_oqs) = kem.keypair().unwrap();
        let pk = PublicKey::from_raw(pk_oqs.as_ref()).unwrap();
        let m = [i as u8; 32];
        let (ct, ss) = hazmat::mlkem768_encapsulate_derandomized(&pk, m);
        let ct_oqs = kem.ciphertext_from_bytes(&ct).unwrap();
        let ss_oqs = kem.decapsulate(&sk_oqs, ct_oqs).unwrap();
        assert_eq!(ss.as_slice(), ss_oqs.as_ref());
    }
}

/// liboqs decapsulates with the expanded key that pq-crypto derives from its seed.
#[test]
fn liboqs_accepts_pq_crypto_expanded_keys() {
    let kem = liboqs();
    for _ in 0..ROUNDS {
        let sk = SecretKey::generate().unwrap();
        let dk = hazmat::mlkem768_expanded_decapsulation_key(&sk);
        let sk_oqs = kem.secret_key_from_bytes(&dk).unwrap();
        let (ct, ss) = hazmat::mlkem768_encapsulate_derandomized(&sk.public_key(), [7u8; 32]);
        let ss_oqs = kem
            .decapsulate(sk_oqs, kem.ciphertext_from_bytes(&ct).unwrap())
            .unwrap();
        assert_eq!(ss.as_slice(), ss_oqs.as_ref());
    }
}

/// A whole envelope rebuilt from scratch with RustCrypto `ml-kem` must match the
/// published vectors byte for byte, and pq-crypto must open it.
#[test]
fn rustcrypto_rebuilds_the_published_envelopes() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../spec/test-vectors/kemloop/envelope-v1.json"
    );
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let label = doc["kdf_label"].as_str().unwrap().as_bytes().to_vec();
    let h = |v: &Value| hex::decode(v.as_str().unwrap()).unwrap();

    for v in doc["vectors"].as_array().unwrap() {
        let name = v["name"].as_str().unwrap();
        let seed: [u8; 64] = h(&v["seed"]).try_into().unwrap();
        let dk = DecapsulationKey::<MlKem768>::from_seed(seed.into());
        let ek = dk.encapsulation_key();
        let ek_bytes = ml_kem::kem::KeyExport::to_bytes(ek);
        assert_eq!(ek_bytes.as_slice(), h(&v["ek"]), "{name}");

        let m: [u8; 32] = h(&v["m"]).try_into().unwrap();
        let (ct, ss) = ek.encapsulate_deterministic(&m.into());
        assert_eq!(ct.as_slice(), h(&v["kem_ciphertext"]), "{name}");

        let mut info = label.clone();
        info.push(0);
        info.extend_from_slice(&Sha3_256::digest(ek_bytes.as_slice()));
        let mut okm = [0u8; 44];
        Hkdf::<Sha256>::new(None, ss.as_slice())
            .expand(&info, &mut okm)
            .unwrap();

        let mut header = b"KLPE\x01\x00\x01".to_vec();
        header.extend_from_slice(ct.as_slice());
        let ad = h(&v["associated_data"]);
        let pt = h(&v["plaintext"]);
        let cipher = Aes256Gcm::new_from_slice(&okm[..32]).unwrap();
        let body = cipher
            .encrypt(
                okm[32..].try_into().unwrap(),
                Payload {
                    msg: &pt,
                    aad: &[header.as_slice(), &ad].concat(),
                },
            )
            .unwrap();
        let env = [header, body].concat();
        assert_eq!(env, h(&v["envelope"]), "{name}");

        let sk = SecretKey::from_seed(&seed);
        assert_eq!(envelope::open(&sk, &env, &ad).unwrap(), pt, "{name}");
    }
}

fn liboqs_sig() -> Sig {
    oqs::init();
    Sig::new(SigAlgorithm::MlDsa65).expect("liboqs built without ML-DSA-65")
}

/// pq-crypto signs; liboqs verifies (empty context, as on the chain).
#[test]
fn liboqs_verifies_pq_crypto_signatures() {
    let sig = liboqs_sig();
    for i in 0..ROUNDS {
        let id = IdentityKey::generate().unwrap();
        let msg = vec![i as u8; i * 7];
        let s = id.sign(&msg, b"").unwrap();
        let vk = id.verifying_key();
        let pk = sig.public_key_from_bytes(vk.as_raw()).unwrap();
        let so = sig.signature_from_bytes(s.as_bytes()).unwrap();
        sig.verify(&msg, so, pk).unwrap();
    }
}

/// liboqs signs; pq-crypto verifies.
#[test]
fn pq_crypto_verifies_liboqs_signatures() {
    let sig = liboqs_sig();
    for i in 0..ROUNDS {
        let (pk, sk) = sig.keypair().unwrap();
        let msg = vec![i as u8; i * 5 + 1];
        let s = sig.sign(&msg, &sk).unwrap();
        let vk = VerifyingKey::from_raw(pk.as_ref()).unwrap();
        vk.verify(&msg, b"", &Signature::from_bytes(s.as_ref()).unwrap())
            .unwrap();
    }
}
