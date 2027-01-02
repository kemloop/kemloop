//! Known-answer tests for `spec/test-vectors/kemloop/sealed-v1.json` (spec/02 §8,
//! spec/05 §12): what the secret of a conversation derives, and every object of
//! sealed delivery.
//!
//! Secrets, salts and keys are fixed and signatures use the FIPS 204 deterministic
//! variant, so every value is compared byte for byte. The same file is checked by
//! `spec/test-vectors/tools/check_sealed.py` and, for the signature of the hello,
//! by the chain's Go code (Cloudflare CIRCL).
//!
//! Regenerate with `KEMLOOP_REGEN_VECTORS=1 cargo test -p packet --test sealed_vectors`
//! (only when the format changes on purpose; record why in the changelog).

use packet::sealed::{
    account_inbox, claim_hash, first_contact, open_first_contact, pad, padded_len, period, unpad,
    ConversationSecret, Hello, InboxKind, SealedQuery, SealedReceipt, ACCOUNT_ENVELOPE_CONTEXT,
    HELLO_CONTEXT,
};
use packet::{fragment, AnyReceipt, Claim, FragmentParams, PacketInfo, SealedNotice};
use pq_crypto::{envelope, hazmat, IdentityKey, SecretKey, VerifyingKey};
use serde_json::{json, Value};

const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../spec/test-vectors/kemloop/sealed-v1.json"
);
const CREATED: u64 = 1_800_000_000;
const SECRET: [u8; 32] = [0x5c; 32];
const SALT: [u8; 32] = [0x5a; 32];
const CLAIM: [u8; 32] = [0xc1; 32];
const KEM_RANDOMNESS: [u8; 32] = [0x3e; 32];
const RECEIVE_SEED: [u8; 64] = [0x5e; 64];
/// The identity of `a1…` in `identity-v1.json`, as the recipient and as a device.
const ACCOUNT_SEED: [u8; 32] = [0xa1; 32];
const PARAMS: FragmentParams = FragmentParams { k: 10, n: 16 };

fn describe(env: &[u8]) -> PacketInfo {
    let f = fragment(env, PARAMS).unwrap();
    PacketInfo::for_packet(&f, PARAMS, env.len() as u64, CREATED)
}

fn info_json(i: &PacketInfo) -> Value {
    json!({
        "packet_id": hex::encode(i.packet_id),
        "fragment_root": hex::encode(i.fragment_root),
        "envelope_len": i.envelope_len,
        "k": i.params.k,
        "n": i.params.n,
        "created_at": i.created_at,
        "expires_at": i.expires_at,
        "bytes": hex::encode(i.to_bytes()),
    })
}

fn conversation() -> Value {
    let secret = ConversationSecret(SECRET);
    let day = period(CREATED);
    let data = b"dinner at eight";
    let key = secret.envelope_secret(day);
    let env = hazmat::seal_shared_derandomized(&key, &pad(data).unwrap(), b"", SALT).unwrap();
    let info = describe(&env);
    let notice = secret.notice(info);
    let claim = Claim {
        packet_id: info.packet_id,
        claim: secret.claim(&info),
    };
    assert!(claim.matches(&notice.receipt));
    let first = (secret.inbox(day), (0, [0; 32]));
    let after = (secret.inbox(day - 1), (CREATED - 5, [0x11; 32]));
    let inboxes = vec![first, after];
    json!({
        "secret": hex::encode(SECRET),
        "data": hex::encode(data),
        "period": day,
        "inbox": hex::encode(secret.inbox(day)),
        "inbox_before": hex::encode(secret.inbox(day - 1)),
        "envelope_secret": hex::encode(key),
        "salt": hex::encode(SALT),
        "envelope": hex::encode(&env),
        "info": info_json(&info),
        "claim": hex::encode(claim.claim),
        "klsr": hex::encode(notice.receipt.to_bytes()),
        "klsn": hex::encode(notice.to_bytes()),
        "klsc": hex::encode(claim.to_bytes()),
        "klsq": hex::encode(SealedQuery { inboxes }.to_bytes()),
    })
}

fn account() -> Value {
    let address = IdentityKey::from_seed(&ACCOUNT_SEED)
        .verifying_key()
        .address();
    let receive = SecretKey::from_seed(&RECEIVE_SEED).public_key();
    let data = b"the first frame";
    let content = pad(&first_contact(&CLAIM, CREATED, data)).unwrap();
    let env =
        hazmat::seal_derandomized(&receive, &content, ACCOUNT_ENVELOPE_CONTEXT, KEM_RANDOMNESS)
            .unwrap();
    let (_, shared) = hazmat::mlkem768_encapsulate_derandomized(&receive, KEM_RANDOMNESS);
    let info = describe(&env);
    let notice = SealedNotice {
        kind: InboxKind::Account,
        inbox: account_inbox(&address),
        receive_key: receive.fingerprint(),
        receipt: SealedReceipt {
            claim_hash: claim_hash(&CLAIM),
            info,
        },
    };
    json!({
        "address": hex::encode(address.as_bytes()),
        "receive_key_seed": hex::encode(RECEIVE_SEED),
        "receive_key": hex::encode(receive.fingerprint()),
        "shared_secret": hex::encode(*shared),
        "claim": hex::encode(CLAIM),
        "data": hex::encode(data),
        "envelope": hex::encode(&env),
        "info": info_json(&info),
        "klsn": hex::encode(notice.to_bytes()),
    })
}

fn hello(knows_you: bool) -> Value {
    let key = IdentityKey::from_seed(&ACCOUNT_SEED);
    let conversation = [0x77; 16];
    let signed = Hello::sign(&key, knows_you, &conversation).unwrap();
    let head = &signed[..40];
    let message = [head, &conversation].concat();
    let signature =
        hazmat::mldsa65_sign_derandomized(&key, &message, HELLO_CONTEXT, [0; 32]).unwrap();
    json!({
        "device_seed": hex::encode(ACCOUNT_SEED),
        "device_key": hex::encode(key.verifying_key().as_raw()),
        "conversation": hex::encode(conversation),
        "knows_you": knows_you,
        "klhi": hex::encode([head, signature.as_bytes()].concat()),
    })
}

fn invalid(conversation: &Value) -> Value {
    let notice = unhex(&conversation["klsn"]);
    let query = unhex(&conversation["klsq"]);
    let change = |bytes: &[u8], at: usize, to: u8| {
        let mut b = bytes.to_vec();
        b[at] = to;
        hex::encode(b)
    };
    let end = notice.len();
    let same_time = {
        let mut b = notice.clone();
        b.copy_within(end - 16..end - 8, end - 8);
        hex::encode(b)
    };
    json!([
        {"why": "unknown suite", "object": "KLSN", "bytes": change(&notice, 6, 0x02)},
        {"why": "unknown version", "object": "KLSN", "bytes": change(&notice, 4, 2)},
        {"why": "unknown kind", "object": "KLSN", "bytes": change(&notice, 7, 3)},
        {"why": "a receive key in a conversation", "object": "KLSN", "bytes": change(&notice, 40, 1)},
        {"why": "k = 0", "object": "KLSN", "bytes": change(&notice, end - 18, 0)},
        {"why": "expires when created", "object": "KLSN", "bytes": same_time},
        {"why": "cut short", "object": "KLSN", "bytes": hex::encode(&notice[..end - 1])},
        {"why": "bytes after the end", "object": "KLSN", "bytes": hex::encode([&notice[..], &[0]].concat())},
        {"why": "no inboxes", "object": "KLSQ", "bytes": hex::encode([&query[..7], &[0, 0]].concat())},
        {"why": "more inboxes than it says", "object": "KLSQ", "bytes": change(&query, 8, 1)},
    ])
}

fn generate() -> Value {
    let sizes = [1, 8 << 10, (8 << 10) + 1, 100_000, 524_289, 3_000_000];
    let sizes: Vec<Value> = sizes
        .map(|len| json!({"len": len, "padded": padded_len(len)}))
        .into();
    let conversation = conversation();
    let invalid = invalid(&conversation);
    json!({
        "description": "Sealed delivery (spec/05 §12)",
        "padding": sizes,
        "conversation": conversation,
        "account": account(),
        "hellos": [hello(false), hello(true)],
        "invalid": invalid,
    })
}

fn unhex(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

#[test]
fn sealed_vectors() {
    let generated = generate();
    if std::env::var_os("KEMLOOP_REGEN_VECTORS").is_some() {
        let text = serde_json::to_string_pretty(&generated).unwrap() + "\n";
        std::fs::write(PATH, text).unwrap();
    }
    let v: Value = serde_json::from_str(&std::fs::read_to_string(PATH).unwrap()).unwrap();
    assert_eq!(v, generated);

    // A member opens what the file holds.
    let c = &v["conversation"];
    let secret = ConversationSecret(unhex(&c["secret"]).try_into().unwrap());
    let notice = SealedNotice::from_bytes(&unhex(&c["klsn"])).unwrap();
    assert!(secret.checks(&notice));
    assert!(AnyReceipt::from_bytes(&unhex(&c["klsr"])).is_ok());
    let key = secret.envelope_secret(period(notice.receipt.info.created_at));
    let content = envelope::open_shared(&key, &unhex(&c["envelope"]), b"").unwrap();
    assert_eq!(unpad(&content).unwrap(), unhex(&c["data"]));
    let claim = Claim::from_bytes(&unhex(&c["klsc"])).unwrap();
    assert!(claim.matches(&notice.receipt));
    assert_eq!(
        SealedQuery::from_bytes(&unhex(&c["klsq"]))
            .unwrap()
            .inboxes
            .len(),
        2
    );

    // And so does the account of a first contact.
    let a = &v["account"];
    let notice = SealedNotice::from_bytes(&unhex(&a["klsn"])).unwrap();
    let key = SecretKey::from_seed(&RECEIVE_SEED);
    let content = envelope::open(&key, &unhex(&a["envelope"]), ACCOUNT_ENVELOPE_CONTEXT).unwrap();
    let (claim, data) = open_first_contact(unpad(&content).unwrap(), &notice.receipt).unwrap();
    assert_eq!(
        (&claim[..], data),
        (&unhex(&a["claim"])[..], &unhex(&a["data"])[..])
    );

    for h in v["hellos"].as_array().unwrap() {
        let bytes = unhex(&h["klhi"]);
        let conversation = unhex(&h["conversation"]);
        let keys = [VerifyingKey::from_raw(&unhex(&h["device_key"])).unwrap()];
        let hello = Hello::verify(&bytes, &conversation, &keys).unwrap();
        assert_eq!(h["knows_you"], hello.knows_you);
        assert!(Hello::verify(&bytes, b"another", &keys).is_err());
        assert!(Hello::verify(&bytes, &conversation, &[]).is_err());
    }
    for i in v["invalid"].as_array().unwrap() {
        let bytes = unhex(&i["bytes"]);
        let refused = match i["object"].as_str().unwrap() {
            "KLSN" => SealedNotice::from_bytes(&bytes).is_err(),
            _ => SealedQuery::from_bytes(&bytes).is_err(),
        };
        assert!(refused, "{}", i["why"]);
    }
}
