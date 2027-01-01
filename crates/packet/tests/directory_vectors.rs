//! Known-answer tests for `spec/test-vectors/kemloop/directory-v1.json`
//! (spec/05 §7): published one-time keys (`KLPR`) and inbox queries (`KLIQ`).
//!
//! Keys come from fixed seeds and signatures use the FIPS 204 deterministic
//! variant (all-zero randomness), so every value is compared byte for byte.
//! The device key and certificate are those of `device-v1.json` (account seed
//! `a1…`, device seed `d1…`), and the key package payload is the laptop's key
//! package from `conversations-v1.json`. The same file is checked by the
//! chain's Go code (Cloudflare CIRCL) and by
//! `spec/test-vectors/tools/check_directory.py`.
//!
//! Regenerate with `KEMLOOP_REGEN_VECTORS=1 cargo test -p packet --test directory_vectors`
//! (only when the format changes on purpose; record why in the changelog).

use packet::directory::{INBOX_QUERY_CONTEXT, PREKEY_CONTEXT};
use packet::{device_authorized, InboxQuery, Prekey, PrekeyKind, SignedPrekey};
use pq_crypto::{hazmat, DeviceCertificate, IdentityKey, SecretKey, Signature};
use serde_json::{json, Value};

const DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/test-vectors/kemloop/"
);
const ACCOUNT_SEED: [u8; 32] = [0xa1; 32];
const DEVICE_SEED: [u8; 32] = [0xd1; 32];
const CREATED: u64 = 1_800_000_000;
const EXPIRES: u64 = CREATED + 30 * 86400;

fn read(name: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(format!("{DIR}{name}")).unwrap()).unwrap()
}

fn unhex(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

fn sign_prekey(key: &IdentityKey, prekey: Prekey) -> SignedPrekey {
    let signature =
        hazmat::mldsa65_sign_derandomized(key, &prekey.signed_bytes(), PREKEY_CONTEXT, [0; 32])
            .unwrap();
    SignedPrekey { prekey, signature }
}

fn sign_query(key: &IdentityKey, mut q: InboxQuery) -> InboxQuery {
    q.signature =
        hazmat::mldsa65_sign_derandomized(key, &q.signed_bytes(), INBOX_QUERY_CONTEXT, [0; 32])
            .unwrap();
    q
}

/// A placeholder signature, replaced by [`sign_query`].
fn blank() -> Signature {
    Signature::from_bytes(&[0; pq_crypto::sign::MLDSA65_SIG_LEN]).unwrap()
}

fn generate() -> Value {
    let devices = read("device-v1.json");
    let certificate = unhex(&devices["valid"][0]["kldc"]);
    let cert = DeviceCertificate::from_bytes(&certificate).unwrap();
    let key_package = unhex(&read("conversations-v1.json")["key_packages"][3]["frame"]);

    let identity = IdentityKey::from_seed(&ACCOUNT_SEED);
    let device = IdentityKey::from_seed(&DEVICE_SEED);
    let account = identity.verifying_key().address();
    assert_eq!(cert.account(), account);
    assert_eq!(*cert.device_key(), device.verifying_key());
    let receive = SecretKey::from_seed(&[0x5e; 64]).public_key();

    // (name, signer, prekey, certificate, speaks for the account)
    let cases = [
        (
            "receive key of the device holding the identity key",
            &identity,
            Prekey {
                kind: PrekeyKind::ReceiveKey,
                account,
                device_key: identity.verifying_key(),
                created_at: CREATED,
                expires_at: EXPIRES,
                payload: receive.to_bytes(),
            },
            Vec::new(),
            true,
        ),
        (
            "key package of a linked device, with its certificate",
            &device,
            Prekey {
                kind: PrekeyKind::KeyPackage,
                account,
                device_key: device.verifying_key(),
                created_at: CREATED,
                expires_at: EXPIRES,
                payload: key_package,
            },
            certificate.clone(),
            true,
        ),
        (
            "linked device without its certificate: valid key, refused by nodes",
            &device,
            Prekey {
                kind: PrekeyKind::ReceiveKey,
                account,
                device_key: device.verifying_key(),
                created_at: CREATED,
                expires_at: EXPIRES,
                payload: receive.to_bytes(),
            },
            Vec::new(),
            false,
        ),
        (
            "last-resort receive key",
            &identity,
            Prekey {
                kind: PrekeyKind::LastReceiveKey,
                account,
                device_key: identity.verifying_key(),
                created_at: CREATED,
                expires_at: EXPIRES,
                payload: receive.to_bytes(),
            },
            Vec::new(),
            true,
        ),
    ];
    let prekeys: Vec<Value> = cases
        .into_iter()
        .map(|(name, signer, prekey, certificate, authorized)| {
            let signed = sign_prekey(signer, prekey);
            let cert = (!certificate.is_empty())
                .then(|| DeviceCertificate::from_bytes(&certificate).unwrap());
            let p = &signed.prekey;
            assert_eq!(
                device_authorized(&p.account, &p.device_key, cert.as_ref()),
                authorized
            );
            json!({
                "name": name,
                "kind": p.kind as u8,
                "account_address_hex": hex::encode(p.account.as_bytes()),
                "account_address": p.account.to_string(),
                "device_key": hex::encode(p.device_key.as_raw()),
                "created_at": p.created_at,
                "expires_at": p.expires_at,
                "payload": hex::encode(&p.payload),
                "certificate": hex::encode(&certificate),
                "speaks_for_account": authorized,
                "id": hex::encode(signed.id()),
                "klpr": hex::encode(signed.to_bytes()),
            })
        })
        .collect();

    let query = sign_query(
        &device,
        InboxQuery {
            account,
            device_key: device.verifying_key(),
            after: (CREATED + 100, [0x42; 32]),
            time: CREATED + 200,
            signature: blank(),
        },
    );
    let first = sign_query(
        &identity,
        InboxQuery {
            account,
            device_key: identity.verifying_key(),
            after: (0, [0; 32]),
            time: CREATED + 300,
            signature: blank(),
        },
    );
    let queries: Vec<Value> = [
        (
            "linked device, after a position",
            &query,
            certificate.clone(),
        ),
        ("identity device, from the start", &first, Vec::new()),
    ]
    .into_iter()
    .map(|(name, q, certificate)| {
        json!({
            "name": name,
            "account_address_hex": hex::encode(q.account.as_bytes()),
            "device_key": hex::encode(q.device_key.as_raw()),
            "after_created": q.after.0,
            "after_packet": hex::encode(q.after.1),
            "time": q.time,
            "certificate": hex::encode(certificate),
            "kliq": hex::encode(q.to_bytes()),
        })
    })
    .collect();

    // Encodings that must be refused.
    let good_key = unhex(&prekeys[0]["klpr"]);
    let good_query = query.to_bytes();
    let mut invalid = Vec::new();
    let mut bad = |object: &str, why: &str, bytes: Vec<u8>| {
        invalid.push(json!({ "object": object, "why": why, "bytes": hex::encode(bytes) }));
    };
    let mut b = good_key.clone();
    b[7 + 1 + 20 + 1952 + 15] ^= 1;
    bad("KLPR", "expires_at changed after signing", b);
    let mut b = good_key.clone();
    b[8] ^= 1;
    bad("KLPR", "account changed after signing", b);
    let mut b = good_key.clone();
    b[7] = 5;
    bad("KLPR", "unknown kind", b);
    let mut b = good_key.clone();
    b[4] = 2;
    bad("KLPR", "unknown format version", b);
    bad("KLPR", "truncated", good_key[..good_key.len() - 1].to_vec());
    let mut p = cases_receive(&identity, account);
    p.expires_at = p.created_at;
    bad(
        "KLPR",
        "expires_at not after created_at",
        sign_prekey(&identity, p).to_bytes(),
    );
    let mut p = cases_receive(&identity, account);
    p.payload = vec![0x4b; 100];
    bad(
        "KLPR",
        "receive key payload is not a KLPK key",
        sign_prekey(&identity, p).to_bytes(),
    );
    let mut b = good_query.clone();
    b[7 + 20 + 1952 + 7] ^= 1;
    bad("KLIQ", "after_created changed after signing", b);
    let mut b = good_query.clone();
    b[7 + 20 + 1952 + 8 + 32 + 7] ^= 1;
    bad("KLIQ", "time changed after signing", b);
    bad(
        "KLIQ",
        "truncated",
        good_query[..good_query.len() - 1].to_vec(),
    );

    json!({
        "description": "Kemloop directory objects v1 (spec/05-mailbox-protocol.md §7). KLPR = \"KLPR\" || 0x01 || 0x0101 || kind u8 || account (20) || device key (1952) || created_at u64 || expires_at u64 || var(payload) || ML-DSA-65 signature (3309) by the device key over all preceding bytes, context \"kemloop/prekey/v1\"; kind 1 = receive key (payload KLPK), 2 = MLS key package (payload KLCM), 3 = last-resort receive key (payload KLPK), 4 = last-resort key package (payload KLCM). KLIQ = \"KLIQ\" || 0x01 || 0x0101 || account (20) || device key (1952) || after_created u64 || after_packet (32) || time u64 || signature (3309), context \"kemloop/inbox/v1\". var is length u32 || bytes; integers are big endian. Keys come from the seeds of device-v1.json (account a1.., device d1..) and the receive key from ML-KEM-768 seed 5e.. (64 bytes); signatures use the deterministic variant (all-zero randomness). A key or query speaks for the account when the device key's address is the account, or the certificate (device-v1.json) certifies the device key for the account. id = SHA3-256(klpr). Invalid encodings must be refused.",
        "generator": "crates/packet/tests/directory_vectors.rs",
        "prekey_context": String::from_utf8(PREKEY_CONTEXT.to_vec()).unwrap(),
        "inbox_context": String::from_utf8(INBOX_QUERY_CONTEXT.to_vec()).unwrap(),
        "account_seed": hex::encode(ACCOUNT_SEED),
        "device_seed": hex::encode(DEVICE_SEED),
        "receive_key_seed": hex::encode([0x5e; 64]),
        "prekeys": prekeys,
        "inbox_queries": queries,
        "invalid": invalid,
    })
}

fn cases_receive(identity: &IdentityKey, account: pq_crypto::Address) -> Prekey {
    Prekey {
        kind: PrekeyKind::ReceiveKey,
        account,
        device_key: identity.verifying_key(),
        created_at: CREATED,
        expires_at: EXPIRES,
        payload: SecretKey::from_seed(&[0x5e; 64]).public_key().to_bytes(),
    }
}

#[test]
fn directory_vectors() {
    let expected = generate();
    if std::env::var_os("KEMLOOP_REGEN_VECTORS").is_some() {
        let s = serde_json::to_string_pretty(&expected).unwrap() + "\n";
        std::fs::write(format!("{DIR}directory-v1.json"), s).unwrap();
    }
    let v = read("directory-v1.json");
    assert_eq!(v, expected, "directory-v1.json does not match the code");

    for k in v["prekeys"].as_array().unwrap() {
        let parsed = SignedPrekey::from_bytes(&unhex(&k["klpr"])).unwrap();
        assert_eq!(parsed.to_bytes(), unhex(&k["klpr"]));
    }
    for q in v["inbox_queries"].as_array().unwrap() {
        let parsed = InboxQuery::from_bytes(&unhex(&q["kliq"])).unwrap();
        assert_eq!(parsed.to_bytes(), unhex(&q["kliq"]));
    }
    for i in v["invalid"].as_array().unwrap() {
        let b = unhex(&i["bytes"]);
        let refused = match i["object"].as_str().unwrap() {
            "KLPR" => SignedPrekey::from_bytes(&b).is_err(),
            _ => InboxQuery::from_bytes(&b).is_err(),
        };
        assert!(refused, "accepted: {}", i["why"]);
    }
}
