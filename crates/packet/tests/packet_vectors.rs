//! Known-answer tests for `spec/test-vectors/kemloop/packet-v1.json`.
//!
//! Fragments, digests and roots are deterministic and compared byte for byte.
//! ML-DSA-65 signatures are hedged (randomised), so receipts and attestations are
//! stored as produced once and checked by parsing and verifying them.
//!
//! Regenerate with `KEMLOOP_REGEN_VECTORS=1 cargo test -p packet --test packet_vectors`
//! (only when the format changes on purpose; record why in the changelog).

use packet::fragment::fragment_digest;
use packet::{
    fragment, reassemble, Attestation, AttestationKind, Fragment, FragmentParams, Receipt,
    SignedReceipt,
};
use pq_crypto::IdentityKey;
use serde_json::{json, Value};

const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/test-vectors/kemloop/packet-v1.json"
);

/// (envelope_len, k, n). The envelope seed is `k`.
const CASES: [(usize, u8, u8); 4] = [(1, 2, 3), (1500, 2, 3), (5000, 3, 5), (20_000, 10, 16)];

fn envelope(len: usize, seed: u8) -> Vec<u8> {
    let mut v = vec![0u8; len];
    let mut h = blake3::Hasher::new();
    h.update(b"kemloop test vector");
    h.update(&[seed]);
    h.finalize_xof().fill(&mut v);
    v
}

fn hex32(v: &Value) -> [u8; 32] {
    hex::decode(v.as_str().unwrap())
        .unwrap()
        .try_into()
        .unwrap()
}

fn fragment_case(len: usize, k: u8, n: u8) -> Value {
    let env = envelope(len, k);
    let f = fragment(&env, FragmentParams { k, n }).unwrap();
    let digests: Vec<_> = f
        .fragments
        .iter()
        .map(|x| hex::encode(fragment_digest(&x.data)))
        .collect();
    // Full fragments only for the small cases, to keep the file readable.
    let encoded: Vec<_> = if len <= 1500 {
        f.fragments
            .iter()
            .map(|x| hex::encode(x.to_bytes()))
            .collect()
    } else {
        Vec::new()
    };
    json!({
        "envelope_len": len,
        "envelope_seed": k,
        "k": k,
        "n": n,
        "packet_id": hex::encode(f.packet_id),
        "fragment_root": hex::encode(f.fragment_root),
        "fragment_digests": digests,
        "fragments": encoded,
    })
}

fn generate() -> Value {
    let alice = IdentityKey::from_seed(&[0xa1; 32]);
    let bob = IdentityKey::from_seed(&[0xb0; 32]);
    let env = envelope(1500, 2);
    let p = FragmentParams { k: 2, n: 3 };
    let f = fragment(&env, p).unwrap();
    let receipt = Receipt::for_packet(
        alice.verifying_key(),
        bob.verifying_key().address(),
        [0x5a; 32],
        &f,
        p,
        env.len() as u64,
        1_800_000_000,
    )
    .sign(&alice)
    .unwrap();
    let att = Attestation::sign(
        &bob,
        AttestationKind::Collected,
        f.packet_id,
        receipt.digest(),
        1_800_000_600,
    )
    .unwrap();
    json!({
        "description": "Kemloop packets v1: Reed-Solomon fragments (KLFR, suite 0x0301) with BLAKE3 Merkle roots, a receipt (KLRC) and an attestation (KLAT), suite 0x0101. See spec/03-packets-and-receipts.md and spec/04-attestations.md.",
        "generator": "crates/packet/tests/packet_vectors.rs",
        "envelope_rule": "BLAKE3 XOF output of \"kemloop test vector\" || envelope_seed (one byte), first envelope_len bytes",
        "fragments": CASES.iter().map(|&(l, k, n)| fragment_case(l, k, n)).collect::<Vec<_>>(),
        "receipt": {
            "sender_seed": hex::encode([0xa1u8; 32]),
            "sender_address": alice.verifying_key().address().to_string(),
            "recipient_seed": hex::encode([0xb0u8; 32]),
            "recipient_address": bob.verifying_key().address().to_string(),
            "envelope_len": 1500,
            "envelope_seed": 2,
            "bytes": hex::encode(receipt.to_bytes()),
            "digest": hex::encode(receipt.digest()),
        },
        "attestation": {
            "bytes": hex::encode(att.to_bytes()),
        },
    })
}

#[test]
fn packet_vectors() {
    if std::env::var_os("KEMLOOP_REGEN_VECTORS").is_some() {
        let s = serde_json::to_string_pretty(&generate()).unwrap() + "\n";
        std::fs::write(PATH, s).unwrap();
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(PATH).unwrap()).unwrap();

    let cases = v["fragments"].as_array().unwrap();
    assert_eq!(cases.len(), CASES.len());
    for (case, &(l, k, n)) in cases.iter().zip(CASES.iter()) {
        assert_eq!(case, &fragment_case(l, k, n), "fragment case {l}/{k}/{n}");
        let frags: Vec<_> = case["fragments"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| Fragment::from_bytes(&hex::decode(h.as_str().unwrap()).unwrap()).unwrap())
            .collect();
        if !frags.is_empty() {
            // The last k published fragments rebuild the envelope.
            let (pid, root) = (hex32(&case["packet_id"]), hex32(&case["fragment_root"]));
            let rest = &frags[frags.len() - usize::from(k)..];
            assert_eq!(reassemble(rest, &pid, &root).unwrap(), envelope(l, k));
        }
    }

    let r = &v["receipt"];
    let receipt = SignedReceipt::from_bytes(&hex::decode(r["bytes"].as_str().unwrap()).unwrap())
        .expect("receipt parses and its signature verifies");
    assert_eq!(hex::encode(receipt.digest()), r["digest"].as_str().unwrap());
    assert_eq!(
        receipt.receipt.sender().to_string(),
        r["sender_address"].as_str().unwrap()
    );
    assert_eq!(
        receipt.receipt.recipient.to_string(),
        r["recipient_address"].as_str().unwrap()
    );
    let alice = IdentityKey::from_seed(&[0xa1; 32]);
    assert_eq!(receipt.receipt.sender_key, alice.verifying_key());

    let a =
        Attestation::from_bytes(&hex::decode(v["attestation"]["bytes"].as_str().unwrap()).unwrap())
            .expect("attestation parses and its signature verifies");
    assert_eq!(a.kind, AttestationKind::Collected);
    assert_eq!(a.receipt, receipt.digest());
    assert_eq!(a.subject, receipt.receipt.packet_id);
    assert_eq!(
        a.signer().to_string(),
        r["recipient_address"].as_str().unwrap()
    );
}
