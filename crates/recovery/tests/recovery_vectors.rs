//! Known-answer tests for `spec/test-vectors/kemloop/recovery-v1.json` (spec/09).
//!
//! Everything is deterministic: identity keys from the seeds of
//! `identity-v1.json`, fixed salts and nonces for backups, a seeded ChaCha20
//! stream for the share coefficients, and fixed ML-KEM randomness for the
//! transfer. The backups and shares are also checked from the spec alone by
//! `spec/test-vectors/tools/check_recovery.py` (Argon2id and AES-256-GCM from
//! the `cryptography` package, GF(2^8) interpolation written from the spec).
//!
//! Regenerate with `KEMLOOP_REGEN_VECTORS=1 cargo test -p recovery --test recovery_vectors`
//! (only when the format changes on purpose; record why in the changelog).

use pq_crypto::{hazmat as pq_hazmat, IdentityKey, SecretKey};
use rand_chacha::rand_core::{RngCore, SeedableRng};
use recovery::backup::{self, Cost};
use recovery::{hazmat, shares, transfer};
use serde_json::{json, Value};

const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/test-vectors/kemloop/recovery-v1.json"
);

const PASSPHRASE: &[u8] = b"correct horse battery staple";
/// Small costs keep the vectors fast; real backups use at least `Cost::MINIMUM`.
const COSTS: [Cost; 2] = [
    Cost {
        m_kib: 256,
        t: 2,
        p: 1,
    },
    Cost {
        m_kib: 1024,
        t: 1,
        p: 4,
    },
];

fn generate() -> Value {
    let alice = IdentityKey::from_seed(&[0xa1; 32]);
    let bob = IdentityKey::from_seed(&[0xb0; 32]);

    let backups: Vec<Value> = COSTS
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let b = hazmat::backup_seal_with(
                &alice,
                PASSPHRASE,
                c,
                [0x11 + i as u8; 16],
                [0x22 + i as u8; 12],
            )
            .unwrap();
            json!({
                "identity_seed": hex::encode(alice.seed()),
                "address_hex": hex::encode(alice.verifying_key().address().as_bytes()),
                "passphrase": String::from_utf8(PASSPHRASE.to_vec()).unwrap(),
                "m_kib": c.m_kib, "t": c.t, "p": c.p,
                "klbk": hex::encode(b),
            })
        })
        .collect();

    let mut rng = rand_chacha::ChaCha20Rng::from_seed([0x5a; 32]);
    let split = hazmat::split_with_random(&bob, 3, 5, |b| rng.fill_bytes(b)).unwrap();
    let shares_json: Vec<String> = split.iter().map(|s| hex::encode(&*s.to_bytes())).collect();

    let device = SecretKey::from_seed(&[0xd7; 64]);
    let sealed = pq_hazmat::seal_derandomized(
        &device.public_key(),
        &alice.to_bytes(),
        transfer::TRANSFER_AD,
        [0x33; 32],
    )
    .unwrap();

    json!({
        "description": "Kemloop recovery v1 (spec/09-recovery.md). backups: KLBK = \"KLBK\" || 0x01 || 0x0501 || address (20) || m_kib, t, p (u32 big endian) || salt (16) || nonce (12) || AES-256-GCM(Argon2id(passphrase, salt, m_kib, t, p, 32 bytes, version 0x13), nonce, identity seed (32), aad = all preceding bytes). shares: KLSH = \"KLSH\" || 0x01 || 0x0502 || address (20) || k || x || y (32), Shamir over GF(2^8) with x^8+x^4+x^3+x+1; any k rebuild the seed. transfer: an envelope (spec/02) of the KLIK encoding with associated data \"kemloop/identity-transfer/v1\" and fixed ML-KEM randomness. Costs here are small to keep the vectors fast; real backups use at least 19 MiB and 2 passes.",
        "generator": "crates/recovery/tests/recovery_vectors.rs",
        "backups": backups,
        "shares": {
            "identity_seed": hex::encode(bob.seed()),
            "address_hex": hex::encode(bob.verifying_key().address().as_bytes()),
            "threshold": 3,
            "klsh": shares_json,
        },
        "transfer": {
            "receive_key_seed": hex::encode([0xd7; 64]),
            "mlkem_randomness": hex::encode([0x33; 32]),
            "identity_klik": hex::encode(&*alice.to_bytes()),
            "associated_data": String::from_utf8(transfer::TRANSFER_AD.to_vec()).unwrap(),
            "klpe": hex::encode(sealed),
        },
    })
}

fn unhex(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

#[test]
fn recovery_vectors() {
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
        "recovery-v1.json differs from the code's output"
    );

    for b in stored["backups"].as_array().unwrap() {
        let id = backup::open(&unhex(&b["klbk"]), PASSPHRASE).unwrap();
        assert_eq!(hex::encode(id.seed()), b["identity_seed"]);
        assert!(backup::open(&unhex(&b["klbk"]), b"wrong").is_err());
    }
    let s = &stored["shares"];
    let all: Vec<shares::Share> = s["klsh"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| shares::Share::from_bytes(&unhex(h)).unwrap())
        .collect();
    assert_eq!(
        hex::encode(shares::combine(&all[1..4]).unwrap().seed()),
        s["identity_seed"]
    );
    let t = &stored["transfer"];
    let key = SecretKey::from_seed(&unhex(&t["receive_key_seed"]).try_into().unwrap());
    let id = transfer::open(&key, &unhex(&t["klpe"])).unwrap();
    assert_eq!(hex::encode(&*id.to_bytes()), t["identity_klik"]);
}
