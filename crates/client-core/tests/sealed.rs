//! Sealed delivery (spec/05 §12, ADR 0028): what the nodes can tell about a
//! conversation, and what happens with devices and nodes of earlier versions.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use client_core::{Account, ChatEvent, MailboxClient};
use mailbox_node::{Limits, Node, NodeConfig};
use tempfile::TempDir;

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

/// How far ahead the clock of the nodes of one test is.
type Ahead = Arc<AtomicU64>;

/// Nodes that know sealed packets, or not, and a client connected to them.
async fn network(sealed: &[bool]) -> (Vec<(Node, TempDir)>, MailboxClient) {
    later_network(sealed, Ahead::default()).await
}

async fn later_network(sealed: &[bool], ahead: Ahead) -> (Vec<(Node, TempDir)>, MailboxClient) {
    let mut nodes: Vec<(Node, TempDir)> = Vec::new();
    for sealed in sealed {
        let dir = tempfile::tempdir().unwrap();
        let boot = nodes.first().map(|(n, _)| n.addresses().to_vec());
        let listen = vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()];
        let mut cfg = NodeConfig::new(dir.path().into(), listen, boot.unwrap_or_default());
        cfg.limits = Limits {
            sealed: *sealed,
            ..Limits::default()
        };
        let ahead = ahead.clone();
        cfg.clock = Arc::new(move || now() + ahead.load(Ordering::SeqCst));
        nodes.push((Node::start(cfg).await.unwrap(), dir));
    }
    let c = MailboxClient::connect(nodes[0].0.addresses())
        .await
        .unwrap();
    for _ in 0..50 {
        if c.nodes().await.unwrap().len() >= nodes.len() {
            return (nodes, c);
        }
        let _ = c.closest(vec![0; 32]).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("client never saw the nodes");
}

fn person() -> (TempDir, Account) {
    let home = tempfile::tempdir().unwrap();
    let account = Account::create(home.path()).unwrap();
    (home, account)
}

/// The texts that arrive in one reading.
async fn read(who: &Account, c: &MailboxClient, at: u64) -> Vec<String> {
    let run = who.sync(c, at).await.unwrap();
    assert_eq!((run.ignored, run.pending, run.missing), (0, 0, 0));
    let text = |e: ChatEvent| match e {
        ChatEvent::Message { body, .. } => Some(String::from_utf8(body).unwrap()),
        _ => None,
    };
    run.events.into_iter().filter_map(text).collect()
}

/// The tables of all nodes in which the address, the key or the fingerprint of
/// `who` appears, and how many values they have.
fn traces(nodes: &[(Node, TempDir)], who: &Account) -> Vec<&'static str> {
    let key = who.verifying_key();
    let device = who.identity_key().verifying_key();
    let marks: [Vec<u8>; 4] = [
        who.address().as_bytes().to_vec(),
        key.as_raw().to_vec(),
        device.as_raw().to_vec(),
        device.fingerprint().to_vec(),
    ];
    let has = |b: &[u8]| {
        marks
            .iter()
            .any(|m| b.windows(m.len()).any(|w| w == &m[..]))
    };
    let mut out: Vec<_> = nodes
        .iter()
        .flat_map(|(n, _)| n.mailbox().store().dump().unwrap())
        .filter(|(_, k, v)| has(k) || has(v))
        .map(|(table, ..)| table)
        .collect();
    out.sort();
    out.dedup();
    out
}

fn count(nodes: &[(Node, TempDir)], table: &str) -> usize {
    let of = |(n, _): &(Node, TempDir)| {
        let all = n.mailbox().store().dump().unwrap();
        all.iter().filter(|(t, ..)| *t == table).count()
    };
    nodes.iter().map(of).sum()
}

/// The gate of step 2 of PRP-0003.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn nodes_do_not_learn_who_writes_to_whom() {
    let (nodes, c) = network(&[true; 3]).await;
    let ((_a, alice), (_b, bob)) = (person(), person());
    let t = now();
    alice.sync(&c, t).await.unwrap();
    bob.sync(&c, t).await.unwrap();
    // Each account publishes keys: the nodes know that it exists.
    assert_eq!(traces(&nodes, &alice), ["prekeys"]);

    // First contact: something came for Bob, and nothing says from whom.
    let bobs = count(&nodes, "prekeys");
    let id = alice
        .start_conversation(&c, &[bob.address()], t)
        .await
        .unwrap();
    assert_eq!(count(&nodes, "inbox"), 0);
    assert_eq!(count(&nodes, "sealed_inbox"), 3);
    assert_eq!(count(&nodes, "prekeys"), bobs - 2);
    assert_eq!(traces(&nodes, &alice), ["prekeys"]);
    bob.sync(&c, t).await.unwrap();
    assert_eq!(count(&nodes, "sealed_inbox"), 0, "collected");

    // From then on, in both directions, while the packets are on the nodes.
    let keys = count(&nodes, "prekeys");
    for i in 0..3 {
        let (ours, theirs) = (format!("a{i}"), format!("b{i}"));
        let at = t + i;
        alice
            .send_message(&c, &id, ours.as_bytes(), at)
            .await
            .unwrap();
        bob.send_message(&c, &id, theirs.as_bytes(), at)
            .await
            .unwrap();
    }
    assert!(count(&nodes, "fragments") >= 6 * 16);
    assert_eq!(count(&nodes, "sealed_inbox"), 6 * 3);
    for who in [&alice, &bob] {
        assert_eq!(traces(&nodes, who), ["prekeys"]);
    }
    assert_eq!(
        count(&nodes, "prekeys"),
        keys,
        "no key of theirs was asked for"
    );
    // All of the same size, and only two inboxes: Alice's and Bob's of today.
    let all = nodes[0].0.mailbox().store().dump().unwrap();
    let mut inboxes: Vec<_> = all.iter().filter(|(t, ..)| *t == "sealed_inbox").collect();
    inboxes.dedup_by_key(|(_, k, _)| k[..33].to_vec());
    assert!(inboxes.len() <= 2 * 2, "{}", inboxes.len());

    assert_eq!(read(&bob, &c, t + 3).await, ["a0", "a1", "a2"]);
    assert_eq!(read(&alice, &c, t + 3).await, ["b0", "b1", "b2"]);
    for table in ["receipts", "fragments", "sealed_inbox"] {
        assert_eq!(count(&nodes, table), 0, "{table}");
    }
    assert!(read(&bob, &c, t + 10).await.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn every_device_has_its_own_inbox() {
    let (_nodes, c) = network(&[true]).await;
    let ((_a, alice), (_b, bob)) = (person(), person());
    let home = tempfile::tempdir().unwrap();
    let key = Account::create_device(home.path()).unwrap();
    let cert = bob.certify_device(&key, now()).unwrap();
    Account::install_certificate(home.path(), &cert).unwrap();
    let laptop = Account::open(home.path()).unwrap();
    for who in [&alice, &bob, &laptop] {
        who.sync(&c, now()).await.unwrap();
    }
    let id = alice
        .start_conversation(&c, &[bob.address()], now())
        .await
        .unwrap();
    let send = |text: &'static str, at| {
        let (alice, c, id) = (&alice, &c, &id);
        async move {
            alice
                .send_message(c, id, text.as_bytes(), at)
                .await
                .unwrap()
        }
    };
    let t = now();
    assert_eq!(send("one", t).await, 2);
    assert_eq!(send("two", t + 1).await, 2);
    // Bob's phone reads and deletes its own; the laptop's are still there.
    assert_eq!(read(&bob, &c, t + 2).await, ["one", "two"]);
    assert_eq!(read(&laptop, &c, t + 2).await, ["one", "two"]);
    // The reply reaches Alice once, from either.
    laptop.send_message(&c, &id, b"here", t + 3).await.unwrap();
    assert_eq!(read(&alice, &c, t + 3).await, ["here"]);
}

/// Nodes of earlier versions refuse sealed packets. Messages go around them, or
/// as before if there are no others.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn messages_arrive_with_nodes_of_earlier_versions() {
    for sealed in [&[false][..], &[false, true, false], &[true, false]] {
        let (nodes, c) = network(sealed).await;
        let ((_a, alice), (_b, bob)) = (person(), person());
        let t = now();
        alice.sync(&c, t).await.unwrap();
        bob.sync(&c, t).await.unwrap();
        let id = alice
            .start_conversation(&c, &[bob.address()], t)
            .await
            .unwrap();
        bob.sync(&c, t).await.unwrap();
        alice.send_message(&c, &id, b"hi", t + 1).await.unwrap();
        bob.send_message(&c, &id, b"hello", t + 1).await.unwrap();
        let sealed = sealed.contains(&true);
        assert_eq!(count(&nodes, "sealed_inbox") > 0, sealed);
        assert_eq!(count(&nodes, "inbox") > 0, !sealed);
        assert_eq!(read(&bob, &c, t + 2).await, ["hi"]);
        assert_eq!(read(&alice, &c, t + 2).await, ["hello"]);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_message_from_days_ago_is_found() {
    let ahead = Ahead::default();
    let (nodes, c) = later_network(&[true], ahead.clone()).await;
    let ((_a, alice), (_b, bob)) = (person(), person());
    let t = now();
    bob.sync(&c, t).await.unwrap();
    let id = alice
        .start_conversation(&c, &[bob.address()], t)
        .await
        .unwrap();
    bob.sync(&c, t).await.unwrap();
    alice.send_message(&c, &id, b"before", t).await.unwrap();
    ahead.store(2 * 86400, Ordering::SeqCst);
    // Bob's phone was off for two days: another inbox is in use by then.
    assert_eq!(read(&bob, &c, t + 2 * 86400).await, ["before"]);
    assert!(read(&bob, &c, t + 2 * 86400 + 5).await.is_empty());
    assert_eq!(count(&nodes, "sealed_inbox"), 0);
}

/// As large as a photo or a video can be (docs/adr/0026).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_large_message_arrives() {
    let (nodes, c) = network(&[true; 2]).await;
    let ((_a, alice), (_b, bob)) = (person(), person());
    let t = now();
    bob.sync(&c, t).await.unwrap();
    let id = alice
        .start_conversation(&c, &[bob.address()], t)
        .await
        .unwrap();
    bob.sync(&c, t).await.unwrap();
    let large = "x".repeat(10 * 1024 * 1024);
    alice
        .send_message(&c, &id, large.as_bytes(), t)
        .await
        .unwrap();
    assert!(count(&nodes, "sealed_inbox") > 0);
    assert!(read(&bob, &c, t).await == [large]);
}
