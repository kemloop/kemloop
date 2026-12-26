//! Known-answer tests for `spec/test-vectors/kemloop/mailbox-v1.json` (spec/05).
//!
//! The file covers the code parameters for each network size, placement keys,
//! retention challenges with their proofs, and the wire encoding of every
//! request and response. Its test packets follow the envelope rule of
//! `packet-v1.json`, and the messages reuse that file's fragments, receipt and
//! attestation, so both files describe the same packets. Everything is
//! deterministic and compared byte for byte; the file is also checked from the
//! spec alone by `spec/test-vectors/tools/check_mailbox.py`.
//!
//! Regenerate with `KEMLOOP_REGEN_VECTORS=1 cargo test -p mailbox-node --test mailbox_vectors`
//! (only when the format changes on purpose; record why in the changelog).

use mailbox_node::client::{params_for, placement_key};
use mailbox_node::protocol::ErrorCode;
use mailbox_node::{Request, Response};
use packet::{fragment, Challenge, FragmentParams, RetentionProof};
use serde_json::{json, Value};

const DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/test-vectors/kemloop/"
);

fn read(name: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(format!("{DIR}{name}")).unwrap()).unwrap()
}

fn unhex(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

fn digest(v: &Value) -> [u8; 32] {
    unhex(v).try_into().unwrap()
}

/// The fragment case of packet-v1.json with this envelope length.
fn case(packets: &Value, envelope_len: u64) -> &Value {
    packets["fragments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["envelope_len"] == envelope_len)
        .unwrap()
}

/// The libp2p peer id of the Ed25519 public key `[key; 32]` (a byte pattern, not
/// a real key): the identity multihash of the key's protobuf encoding.
fn node_id(key: u8) -> Vec<u8> {
    [&[0x00, 0x24, 0x08, 0x01, 0x12, 0x20][..], &[key; 32]].concat()
}

/// The test envelope of packet-v1.json: BLAKE3 XOF of "kemloop test vector" || seed.
fn envelope(len: usize, seed: u8) -> Vec<u8> {
    let mut v = vec![0u8; len];
    let mut h = blake3::Hasher::new();
    h.update(b"kemloop test vector");
    h.update(&[seed]);
    h.finalize_xof().fill(&mut v);
    v
}

/// Packet used for the retention challenges: 100 000 bytes with the parameters
/// of a five-node network (k = 12, n = 20), so each fragment has several blocks.
const CHALLENGE_LEN: usize = 100_000;
const CHALLENGE_PARAMS: FragmentParams = FragmentParams { k: 12, n: 20 };

fn frame(body: Vec<u8>) -> String {
    let mut out = (body.len() as u32).to_be_bytes().to_vec();
    out.extend(body);
    hex::encode(out)
}

fn generate(packets: &Value) -> Value {
    let params: Vec<Value> = (1..=20)
        .map(|nodes| {
            let p = params_for(nodes);
            json!({ "nodes": nodes, "k": p.k, "n": p.n })
        })
        .collect();

    let small = case(packets, 5000);
    let pid = digest(&small["packet_id"]);
    let placement: Vec<Value> = (0..small["n"].as_u64().unwrap() as u16)
        .map(|i| json!({ "index": i, "key": hex::encode(placement_key(&pid, i)) }))
        .collect();

    // Retention challenges: two original fragments and one recovery fragment.
    let packet = fragment(
        &envelope(CHALLENGE_LEN, CHALLENGE_PARAMS.k),
        CHALLENGE_PARAMS,
    )
    .unwrap();
    let challenges: Vec<Value> = [(0usize, 0x11u8), (5, 0x22), (19, 0x33)]
        .into_iter()
        .map(|(i, nonce)| {
            let frag = &packet.fragments[i];
            let c = Challenge {
                packet_id: frag.packet_id,
                fragment_index: frag.index,
                nonce: [nonce; 32],
            };
            let blocks = frag.params.blocks_per_fragment(frag.envelope_len);
            let proof = RetentionProof::answer(&c, frag).unwrap();
            json!({
                "fragment_index": frag.index,
                "challenge": hex::encode(c.to_bytes()),
                "block_index": c.block_index(blocks),
                "proof": hex::encode(proof.to_bytes()),
            })
        })
        .collect();
    let retention = json!({
        "envelope_len": CHALLENGE_LEN,
        "envelope_seed": CHALLENGE_PARAMS.k,
        "k": CHALLENGE_PARAMS.k,
        "n": CHALLENGE_PARAMS.n,
        "packet_id": hex::encode(packet.packet_id),
        "fragment_root": hex::encode(packet.fragment_root),
        "blocks_per_fragment": CHALLENGE_PARAMS.blocks_per_fragment(CHALLENGE_LEN as u64),
        "challenges": challenges,
    });

    // Wire messages, built from the packet with a receipt in packet-v1.json.
    let receipt = unhex(&packets["receipt"]["bytes"]);
    let mid = case(packets, 1500);
    let mid_pid = digest(&mid["packet_id"]);
    let fragment0 = unhex(&mid["fragments"][0]);
    let attestation = unhex(&packets["attestation"]["bytes"]);
    let challenge = unhex(&retention["challenges"][0]["challenge"]);
    let proof = unhex(&retention["challenges"][0]["proof"]);
    // Delivery messages (spec/05 §7), built from directory-v1.json.
    let receipt_again = receipt.clone();
    let directory = read("directory-v1.json");
    let key_package = unhex(&directory["prekeys"][1]["klpr"]);
    let certificate = unhex(&directory["prekeys"][1]["certificate"]);
    let account: [u8; 20] = unhex(&directory["prekeys"][1]["account_address_hex"])
        .try_into()
        .unwrap();
    let query = unhex(&directory["inbox_queries"][0]["kliq"]);
    let requests = [
        (
            "Store",
            Request::Store {
                receipt,
                fragment: fragment0.clone(),
            },
        ),
        (
            "Fetch",
            Request::Fetch {
                packet_id: mid_pid,
                index: 1,
            },
        ),
        ("List", Request::List { packet_id: mid_pid }),
        ("Challenge", Request::Challenge { challenge }),
        ("Collected", Request::Collected { attestation }),
        (
            "PublishPrekeys",
            Request::PublishPrekeys {
                certificate: certificate.clone(),
                prekeys: vec![key_package.clone()],
            },
        ),
        ("TakePrekeys", Request::TakePrekeys { account, kind: 2 }),
        (
            "Notify",
            Request::Notify {
                receipt: receipt_again.clone(),
            },
        ),
        (
            "Inbox",
            Request::Inbox {
                certificate: certificate.clone(),
                query,
            },
        ),
        (
            "Meet",
            Request::Meet {
                nodes: vec![node_id(1), node_id(2)],
            },
        ),
        (
            "Chain",
            Request::Chain {
                question: br#""about""#.to_vec(),
            },
        ),
    ];
    let responses = [
        ("Ok", Response::Ok),
        ("Fragment", Response::Fragment(fragment0)),
        ("Indices", Response::Indices(vec![0, 2])),
        ("Proof", Response::Proof(proof)),
        (
            "Prekeys",
            Response::Prekeys(vec![(certificate, key_package)]),
        ),
        (
            "Inbox",
            Response::Inbox {
                receipts: vec![receipt_again],
                more: false,
                prekeys_left: vec![9, 3],
            },
        ),
        ("Chain", Response::Chain(br#""not_now""#.to_vec())),
        ("Error", Response::error(ErrorCode::Gone, "collected")),
    ];
    let messages: Vec<Value> = requests
        .into_iter()
        .map(|(name, r)| json!({ "kind": "request", "name": name, "frame": frame(r.encode()) }))
        .chain(responses.into_iter().map(
            |(name, r)| json!({ "kind": "response", "name": name, "frame": frame(r.encode()) }),
        ))
        .collect();

    json!({
        "description": "Kemloop mailbox protocol v1 (spec/05-mailbox-protocol.md): erasure-code parameters for networks of 1 to 20 mailbox nodes, placement keys, retention challenges and proofs, and one frame (length u32 || body) of every request and response of /kemloop/mailbox/1. Test envelopes follow the envelope_rule of packet-v1.json; the messages reuse its fragments, receipt and attestation, and the delivery messages (spec/05 §7) reuse the key package, certificate and inbox query of directory-v1.json.",
        "generator": "crates/mailbox-node/tests/mailbox_vectors.rs",
        "params": params,
        "placement": {
            "envelope_len": 5000,
            "packet_id": hex::encode(pid),
            "keys": placement,
        },
        "retention": retention,
        "messages": messages,
    })
}

#[test]
fn mailbox_vectors() {
    let packets = read("packet-v1.json");
    let expected = generate(&packets);
    if std::env::var_os("KEMLOOP_REGEN_VECTORS").is_some() {
        let s = serde_json::to_string_pretty(&expected).unwrap() + "\n";
        std::fs::write(format!("{DIR}mailbox-v1.json"), s).unwrap();
    }
    let v = read("mailbox-v1.json");
    assert_eq!(v, expected, "mailbox-v1.json does not match the code");

    // Every proof verifies with data from the receipt only, and decodes back.
    let r = &v["retention"];
    let root = digest(&r["fragment_root"]);
    for c in r["challenges"].as_array().unwrap() {
        let challenge = Challenge::from_bytes(&unhex(&c["challenge"])).unwrap();
        let proof = RetentionProof::from_bytes(&unhex(&c["proof"])).unwrap();
        proof
            .verify(&challenge, &root, CHALLENGE_PARAMS, CHALLENGE_LEN as u64)
            .unwrap();
    }
    // Every frame decodes to a message that encodes to the same bytes.
    for m in v["messages"].as_array().unwrap() {
        let f = unhex(&m["frame"]);
        let len = u32::from_be_bytes(f[..4].try_into().unwrap()) as usize;
        assert_eq!(len, f.len() - 4);
        let body = &f[4..];
        let again = if m["kind"] == "request" {
            Request::decode(body).unwrap().encode()
        } else {
            Response::decode(body).unwrap().encode()
        };
        assert_eq!(again, body);
    }
}
