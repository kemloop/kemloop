//! Vectors for `spec/test-vectors/kemloop/conversations-v1.json` (spec/06).
//!
//! The file holds:
//!
//! - `frames`: `KLCM` frame headers that must be accepted or refused;
//! - `key_packages`: key packages of the identities of `identity-v1.json`, as
//!   produced by this crate, plus one forged key package whose credential claims
//!   an address that is not derived from its signature key;
//! - `transcript`: a two-person conversation (Alice creates it, adds Bob, both
//!   send a message), frame by frame.
//!
//! MLS uses fresh randomness (HPKE, ML-DSA hedged signatures, group secrets), so
//! the file cannot be reproduced byte for byte. This test therefore checks the
//! file as an independent implementation would: frames decode as stated, key
//! packages validate under the suite and carry the expected identity binding,
//! the forged one is refused, and every transcript frame has the stated type,
//! group id and epoch. The same file is checked by the chain (ML-DSA-65
//! signatures with Cloudflare CIRCL) and by `tools/check_conversations.py`.
//!
//! Regenerate with `KEMLOOP_REGEN_VECTORS=1 cargo test -p conversations --test conversation_vectors`
//! (only when the format changes on purpose; record why in the changelog).

use conversations::{Error, Event, Frame, FrameKind, Participant, CIPHERSUITE};
use openmls::prelude::tls_codec::{Deserialize as _, Serialize as _};
use openmls::prelude::*;
use openmls_traits::signatures::{Signer, SignerError};
use openmls_traits::OpenMlsProvider;
use pq_crypto::{hazmat, DeviceCertificate, IdentityKey};
use serde_json::{json, Value};

const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/test-vectors/kemloop/conversations-v1.json"
);
const IDENTITIES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/test-vectors/kemloop/identity-v1.json"
);

const ALICE_SEED: [u8; 32] = [0xa1; 32];
const BOB_SEED: [u8; 32] = [0xb0; 32];
/// Seed of the key that signs the forged key package (not in identity-v1.json).
const MALLORY_SEED: [u8; 32] = [0xc3; 32];

fn unhex(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn frame_cases() -> Vec<Value> {
    let mut cases = Vec::new();
    let mut case = |name: &str, bytes: Vec<u8>, kind: Option<u8>| {
        cases.push(json!({
            "name": name,
            "bytes": hex::encode(bytes),
            "valid": kind.is_some(),
            "kind": kind,
        }));
    };
    let body = [0x00, 0x01, 0x02];
    for (name, kind) in [
        ("key package", 1u8),
        ("welcome", 2),
        ("message", 3),
        ("acknowledgements", 4),
        ("file", 5),
        ("change", 6),
    ] {
        let mut b = b"KLCM\x01\x04\x01".to_vec();
        b.push(kind);
        b.extend_from_slice(&body);
        case(name, b, Some(kind));
    }
    let bad: [(&str, &[u8]); 7] = [
        ("wrong magic", b"KLCX\x01\x04\x01\x03\x00"),
        ("unknown version", b"KLCM\x02\x04\x01\x03\x00"),
        ("unknown suite", b"KLCM\x01\x00\x01\x03\x00"),
        ("kind 0", b"KLCM\x01\x04\x01\x00\x00"),
        ("unknown kind", b"KLCM\x01\x04\x01\x07\x00"),
        ("no kind", b"KLCM\x01\x04\x01"),
        ("empty", b""),
    ];
    for (name, bytes) in bad {
        case(name, bytes.to_vec(), None);
    }
    cases
}

/// Signs with a raw identity key, for the forged key package.
struct RawSigner(IdentityKey);

impl Signer for RawSigner {
    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignerError> {
        Ok(self.0.sign(payload, b"").unwrap().as_bytes().to_vec())
    }
    fn signature_scheme(&self) -> SignatureScheme {
        SignatureScheme::MLDSA65
    }
}

/// Seed of Alice's laptop key, certified in `device-v1.json` (issued at 1 800 000 000).
const LAPTOP_SEED: [u8; 32] = [0xd1; 32];
const DEVICES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/test-vectors/kemloop/device-v1.json"
);

fn laptop_certificate() -> DeviceCertificate {
    hazmat::device_certificate_derandomized(
        &IdentityKey::from_seed(&ALICE_SEED),
        &IdentityKey::from_seed(&LAPTOP_SEED).verifying_key(),
        1_800_000_000,
        [0; 32],
    )
    .unwrap()
}

/// A key package signed by Mallory's key whose credential is `claim` (an
/// address or a device certificate that is not Mallory's).
fn forged_key_package(claim: &[u8]) -> Vec<u8> {
    let mallory = RawSigner(IdentityKey::from_seed(&MALLORY_SEED));
    let provider = openmls_libcrux_crypto::Provider::new().unwrap();
    let forged = CredentialWithKey {
        credential: BasicCredential::new(claim.to_vec()).into(),
        signature_key: mallory.0.verifying_key().as_raw().to_vec().into(),
    };
    let bundle = KeyPackage::builder()
        .build(CIPHERSUITE, &provider, &mallory, forged)
        .unwrap();
    Frame {
        kind: FrameKind::KeyPackage,
        mls: MlsMessageOut::from(bundle.key_package().clone())
            .tls_serialize_detached()
            .unwrap(),
    }
    .to_bytes()
}

fn generate() -> Value {
    let alice_key = IdentityKey::from_seed(&ALICE_SEED);
    let bob_key = IdentityKey::from_seed(&BOB_SEED);
    let alice = Participant::new(&alice_key).unwrap();
    let bob = Participant::new(&bob_key).unwrap();

    let alice_kp = alice.key_package().unwrap();
    let bob_kp = bob.key_package().unwrap();
    let forged = forged_key_package(alice.address().as_bytes());
    let laptop_key = IdentityKey::from_seed(&LAPTOP_SEED);
    let cert = laptop_certificate();
    let laptop_kp = Participant::new_device(&laptop_key, &cert)
        .unwrap()
        .key_package()
        .unwrap();
    let forged_device = forged_key_package(&cert.to_bytes());

    let mut a = alice.create().unwrap();
    let (commit, welcome) = a.add(&alice, std::slice::from_ref(&bob_kp)).unwrap();
    let mut b = bob.join(&welcome).unwrap();
    let hello = b"hello Bob".to_vec();
    let m1 = a.send(&alice, &hello).unwrap();
    assert_eq!(
        b.receive(&bob, &m1).unwrap(),
        Event::Message {
            from: alice.address(),
            body: hello.clone()
        }
    );
    let reply = b"hi Alice".to_vec();
    let m2 = b.send(&bob, &reply).unwrap();
    assert_eq!(
        a.receive(&alice, &m2).unwrap(),
        Event::Message {
            from: bob.address(),
            body: reply.clone()
        }
    );

    let kp = |name: &str, seed: &[u8], key: &IdentityKey, frame: &[u8]| {
        json!({
            "name": name,
            "identity_seed": hex::encode(seed),
            "address_hex": hex::encode(key.verifying_key().address().as_bytes()),
            "credential": hex::encode(key.verifying_key().address().as_bytes()),
            "signature_key": hex::encode(key.verifying_key().as_raw()),
            "frame": hex::encode(frame),
            "valid": true,
        })
    };
    let mallory = IdentityKey::from_seed(&MALLORY_SEED);
    let mut forged_entry = kp(
        "forged: signed by mallory, claims alice",
        &MALLORY_SEED,
        &mallory,
        &forged,
    );
    forged_entry["address_hex"] = json!(hex::encode(alice.address().as_bytes()));
    forged_entry["credential"] = json!(hex::encode(alice.address().as_bytes()));
    forged_entry["valid"] = json!(false);
    let device_entry = |name: &str, seed: &[u8; 32], frame: &[u8], valid: bool| {
        let key = IdentityKey::from_seed(seed);
        let mut v = kp(name, seed, &key, frame);
        v["address_hex"] = json!(hex::encode(alice.address().as_bytes()));
        v["credential"] = json!(hex::encode(cert.to_bytes()));
        v["valid"] = json!(valid);
        v
    };
    let laptop_entry = device_entry(
        "alice's laptop: device key d1, credential = its certificate from device-v1.json",
        &LAPTOP_SEED,
        &laptop_kp,
        true,
    );
    let forged_device_entry = device_entry(
        "forged: signed by mallory, carries alice's laptop certificate",
        &MALLORY_SEED,
        &forged_device,
        false,
    );
    json!({
        "description": "Kemloop conversations v1 (spec/06-conversations.md): KLCM frames, MLS key packages under suite 0x0401 (MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65, MLS code point 0x0021) whose basic credential is the member's address or, for a linked device, its device certificate (KLDC, device-v1.json), forged key packages that must be refused, and a two-person transcript. MLS output is randomised, so the key packages and the transcript are checked for validity and structure, not reproduced.",
        "generator": "crates/conversations/tests/conversation_vectors.rs",
        "generated_at": now(),
        "mls_ciphersuite": u16::from(CIPHERSUITE),
        "frames": frame_cases(),
        "key_packages": [
            kp("alice", &ALICE_SEED, &alice_key, &alice_kp),
            kp("bob (used in the transcript)", &BOB_SEED, &bob_key, &bob_kp),
            forged_entry,
            laptop_entry,
            forged_device_entry,
        ],
        "transcript": {
            "group_id": hex::encode(a.id()),
            "steps": [
                { "step": "alice adds bob: commit, for members before the add (none besides alice)", "from": "alice", "kind": 3, "content_type": "commit", "epoch": 0, "frame": hex::encode(&commit) },
                { "step": "alice adds bob: welcome, for bob", "from": "alice", "kind": 2, "frame": hex::encode(&welcome) },
                { "step": "alice to bob", "from": "alice", "kind": 3, "content_type": "application", "epoch": 1, "plaintext": hex::encode(&hello), "frame": hex::encode(&m1) },
                { "step": "bob to alice", "from": "bob", "kind": 3, "content_type": "application", "epoch": 1, "plaintext": hex::encode(&reply), "frame": hex::encode(&m2) },
            ],
        },
    })
}

fn mls_in(frame: &[u8], kind: FrameKind) -> MlsMessageIn {
    let f = Frame::from_bytes(frame).unwrap();
    assert_eq!(f.kind, kind);
    let mut rest = f.mls.as_slice();
    let m = MlsMessageIn::tls_deserialize(&mut rest).unwrap();
    assert!(rest.is_empty(), "trailing bytes after the MLS message");
    m
}

/// Checks a vector file as an independent implementation would.
fn check(v: &Value) {
    let at = v["generated_at"].as_u64().unwrap();
    assert_eq!(v["mls_ciphersuite"], u16::from(CIPHERSUITE));

    for c in v["frames"].as_array().unwrap() {
        let got = Frame::from_bytes(&unhex(&c["bytes"]));
        match c["kind"].as_u64() {
            Some(kind) => assert_eq!(got.unwrap().kind as u64, kind, "{}", c["name"]),
            None => assert!(matches!(got, Err(Error::BadFrame)), "{}", c["name"]),
        }
    }

    let provider = openmls_libcrux_crypto::Provider::new().unwrap();
    let alice = Participant::new(&IdentityKey::from_seed(&ALICE_SEED)).unwrap();
    for c in v["key_packages"].as_array().unwrap() {
        let frame = unhex(&c["frame"]);
        let seed: [u8; 32] = unhex(&c["identity_seed"]).try_into().unwrap();
        let key = IdentityKey::from_seed(&seed);
        assert_eq!(unhex(&c["signature_key"]), key.verifying_key().as_raw());
        let kp = match mls_in(&frame, FrameKind::KeyPackage).extract() {
            MlsMessageBodyIn::KeyPackage(kp) => kp,
            _ => panic!("not a key package"),
        };
        // MLS-level validity: signatures, suite, lifetime at generation time.
        let kp = kp
            .validate_with_lifetime_policy(
                provider.crypto(),
                ProtocolVersion::Mls10,
                LeafNodeLifetimePolicy::VerifyAt(at),
            )
            .unwrap();
        assert_eq!(kp.ciphersuite(), CIPHERSUITE);
        let leaf = kp.leaf_node();
        assert_eq!(
            leaf.signature_key().as_slice(),
            key.verifying_key().as_raw()
        );
        let basic = BasicCredential::try_from(leaf.credential().clone()).unwrap();
        assert_eq!(basic.identity(), unhex(&c["credential"]));
        // Kemloop-level validity (spec/06 §2): the credential is the address of
        // the signature key, or a certificate for the signature key.
        let vk = key.verifying_key();
        let bound = if basic.identity().len() == 20 {
            basic.identity() == vk.address().as_bytes()
        } else {
            let cert = DeviceCertificate::from_bytes(basic.identity()).unwrap();
            assert_eq!(cert.account().as_bytes().to_vec(), unhex(&c["address_hex"]));
            cert.device_key() == &vk
        };
        assert_eq!(bound, c["valid"].as_bool().unwrap(), "{}", c["name"]);
        if !bound {
            let mut g = alice.create().unwrap();
            assert!(matches!(g.add(&alice, &[frame]), Err(Error::BadCredential)));
        }
    }

    let t = &v["transcript"];
    let group_id = unhex(&t["group_id"]);
    for s in t["steps"].as_array().unwrap() {
        let frame = unhex(&s["frame"]);
        match s["kind"].as_u64().unwrap() {
            2 => match mls_in(&frame, FrameKind::Welcome).extract() {
                MlsMessageBodyIn::Welcome(w) => assert_eq!(w.ciphersuite(), CIPHERSUITE),
                _ => panic!("not a welcome"),
            },
            3 => {
                let m = mls_in(&frame, FrameKind::Message)
                    .try_into_protocol_message()
                    .unwrap();
                assert_eq!(m.wire_format(), WireFormat::PrivateMessage, "{}", s["step"]);
                assert_eq!(m.group_id().as_slice(), group_id);
                assert_eq!(m.epoch().as_u64(), s["epoch"].as_u64().unwrap());
                let ct = match m.content_type() {
                    ContentType::Application => "application",
                    ContentType::Commit => "commit",
                    ContentType::Proposal => "proposal",
                };
                assert_eq!(ct, s["content_type"], "{}", s["step"]);
            }
            k => panic!("unexpected kind {k}"),
        }
    }
}

#[test]
fn conversation_vectors() {
    let fresh = generate();
    check(&fresh);
    if std::env::var_os("KEMLOOP_REGEN_VECTORS").is_some() {
        std::fs::write(PATH, serde_json::to_string_pretty(&fresh).unwrap() + "\n").unwrap();
    }
    let stored: Value = serde_json::from_str(
        &std::fs::read_to_string(PATH).expect("vector file missing; regenerate it"),
    )
    .unwrap();
    assert_eq!(stored["frames"], fresh["frames"], "frame cases changed");
    check(&stored);
}

#[test]
fn signature_keys_match_identity_vectors() {
    let ids: Value = serde_json::from_str(&std::fs::read_to_string(IDENTITIES).unwrap()).unwrap();
    let stored: Value = serde_json::from_str(&std::fs::read_to_string(PATH).unwrap()).unwrap();
    for c in stored["key_packages"].as_array().unwrap() {
        if let Some(id) = ids["keys"]
            .as_array()
            .unwrap()
            .iter()
            .find(|k| k["seed"] == c["identity_seed"])
        {
            // KLVK = 7-byte prefix followed by the raw key.
            assert_eq!(&unhex(&id["klvk"])[7..], unhex(&c["signature_key"]));
            if c["valid"].as_bool().unwrap() {
                assert_eq!(id["address_hex"], c["address_hex"]);
            }
        }
    }
}

#[test]
fn device_credential_matches_device_vectors() {
    let devices: Value = serde_json::from_str(&std::fs::read_to_string(DEVICES).unwrap()).unwrap();
    assert_eq!(
        devices["valid"][0]["kldc"].as_str().unwrap(),
        hex::encode(laptop_certificate().to_bytes())
    );
    let stored: Value = serde_json::from_str(&std::fs::read_to_string(PATH).unwrap()).unwrap();
    let laptop = stored["key_packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["identity_seed"] == hex::encode(LAPTOP_SEED))
        .unwrap();
    assert_eq!(laptop["credential"], devices["valid"][0]["kldc"]);
}
