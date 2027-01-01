//! Nothing is lost when the app stops while it reads, and a device that is off
//! stays reachable after its one-time keys run out (ADR 0022).

use std::time::Duration;

use client_core::{
    Account, ChatEvent, MailboxClient, KEY_PACKAGES_PER_NODE, RECEIVE_KEYS_PER_NODE,
};
use mailbox_node::{Node, NodeConfig};
use tempfile::TempDir;

/// One node, as in a network that is starting, and a client connected to it.
async fn network() -> (Node, TempDir, MailboxClient) {
    let dir = tempfile::tempdir().unwrap();
    let listen = vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()];
    let cfg = NodeConfig::new(dir.path().to_path_buf(), listen, vec![]);
    let node = Node::start(cfg).await.unwrap();
    let c = MailboxClient::connect(node.addresses()).await.unwrap();
    for _ in 0..50 {
        if !c.nodes().await.unwrap().is_empty() {
            return (node, dir, c);
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("client never saw the node");
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn person() -> (TempDir, Account) {
    let home = tempfile::tempdir().unwrap();
    let account = Account::create(home.path()).unwrap();
    (home, account)
}

fn bodies<'a>(events: impl IntoIterator<Item = &'a ChatEvent>) -> Vec<Vec<u8>> {
    events
        .into_iter()
        .filter_map(|e| match e {
            ChatEvent::Message { body, .. } => Some(body.clone()),
            _ => None,
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_was_read_comes_back_until_it_is_stored() {
    let (_node, _dir, c) = network().await;
    let (_a, alice) = person();
    let (home, bob) = person();
    bob.sync(&c, now()).await.unwrap();
    let id = alice
        .start_conversation(&c, &[bob.address()], now())
        .await
        .unwrap();
    for i in 0..3u8 {
        let at = now() + u64::from(i) + 1;
        alice.send_message(&c, &id, &[i], at).await.unwrap();
    }

    // The app is closed after reading, before storing anything; twice.
    let first = bob.receive(&c, now(), false).await.unwrap().events;
    assert_eq!(first.len(), 4, "the chat and its messages");
    drop(bob);
    let bob = Account::open(home.path()).unwrap();
    assert_eq!(bob.receive(&c, now(), false).await.unwrap().events, first);

    // Another message arrives before it is opened again.
    alice.send_message(&c, &id, &[3], now() + 4).await.unwrap();
    let run = bob.receive(&c, now(), false).await.unwrap();
    assert_eq!(run.events[..4], first);
    assert_eq!(
        bodies(run.events.iter().map(|(_, e)| e)),
        (0..4u8).map(|i| vec![i]).collect::<Vec<_>>()
    );
    bob.received(&c, run, now()).await.unwrap();

    // Stored: it does not come again, and the chat goes on.
    assert!(bob.sync(&c, now()).await.unwrap().events.is_empty());
    alice.send_message(&c, &id, b"x", now() + 5).await.unwrap();
    let run = bob.sync(&c, now()).await.unwrap();
    assert_eq!(bodies(&run.events), [b"x"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_device_that_is_off_stays_reachable() {
    let (_node, _dir, c) = network().await;
    let (_a, alice) = person();
    let (_b, bob) = person();
    bob.sync(&c, now()).await.unwrap();

    // More chats than key packages, and more messages than receive keys.
    let chats = KEY_PACKAGES_PER_NODE + 3;
    let mut ids = Vec::new();
    for _ in 0..chats {
        let started = alice.start_conversation(&c, &[bob.address()], now()).await;
        ids.push(started.unwrap());
    }
    let messages = RECEIVE_KEYS_PER_NODE + 5;
    for i in 0..messages {
        let chat = &ids[usize::from(i % chats)];
        alice
            .send_message(&c, chat, &i.to_be_bytes(), now() + u64::from(i) + 1)
            .await
            .unwrap();
    }

    let run = bob.sync(&c, now()).await.unwrap();
    assert_eq!(run.ignored, 0);
    let mut got = bodies(&run.events);
    got.sort();
    let sent: Vec<_> = (0..messages).map(|i| i.to_be_bytes().to_vec()).collect();
    assert_eq!(got, sent);
    assert_eq!(run.events.len(), usize::from(chats + messages));
    // The key is still there, and what it opened is not read twice.
    let again = bob.sync(&c, now()).await.unwrap();
    assert_eq!((again.events.len(), again.ignored), (0, 0));
}
