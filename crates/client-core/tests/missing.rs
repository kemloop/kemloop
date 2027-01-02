//! A packet that cannot be fetched does not hold back the ones after it, and is
//! read if it turns up later (ADR 0025).

use std::time::Duration;

use client_core::{Account, ChatEvent, MailboxClient};
use mailbox_node::{Node, NodeConfig};
use packet::{fragment, Fragment, FragmentParams, PrekeyKind, Receipt, SignedReceipt};
use pq_crypto::{envelope, PublicKey};
use tempfile::TempDir;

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

fn bodies(events: &[ChatEvent]) -> Vec<Vec<u8>> {
    let body = |e: &ChatEvent| match e {
        ChatEvent::Message { body, .. } => Some(body.clone()),
        _ => None,
    };
    events.iter().filter_map(body).collect()
}

/// Puts the receipt of a packet in the inbox of `to` without storing the packet.
async fn announce(
    c: &MailboxClient,
    from: &Account,
    to: &Account,
    data: &[u8],
    at: u64,
) -> (SignedReceipt, Vec<Fragment>) {
    let to = to.address();
    let taken = c.take_prekeys(&to, PrekeyKind::ReceiveKey, now()).await;
    let key = PublicKey::from_bytes(&taken.unwrap()[0].key.prekey.payload).unwrap();
    let env = envelope::seal(&key, data, b"").unwrap();
    let params = FragmentParams::default();
    let f = fragment(&env, params).unwrap();
    let me = from.identity_key();
    let receipt = Receipt::for_packet(
        me.verifying_key(),
        to,
        key.fingerprint(),
        &f,
        params,
        env.len() as u64,
        at,
    )
    .sign(me)
    .unwrap();
    assert_eq!(c.notify(&receipt).await.unwrap(), 1);
    (receipt, f.fragments)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_missing_packet_does_not_hold_back_the_others() {
    let (_node, _dir, c) = network().await;
    let (_a, alice) = person();
    let (_b, bob) = person();
    bob.sync(&c, now()).await.unwrap();
    let id = alice
        .start_conversation(&c, &[bob.address()], now())
        .await
        .unwrap();
    bob.sync(&c, now()).await.unwrap();

    announce(&c, &alice, &bob, b"never", now()).await;
    let late = alice.encrypt_message(&id, b"late").unwrap();
    let (receipt, fragments) = announce(&c, &alice, &bob, &late, now() + 1).await;
    // More than the five that MLS waits for if nothing else is said.
    for i in 0..9u8 {
        let at = now() + 2 + u64::from(i);
        alice.send_message(&c, &id, &[i], at).await.unwrap();
    }

    let run = bob.sync(&c, now()).await.unwrap();
    let sent: Vec<_> = (0..9u8).map(|i| vec![i]).collect();
    assert_eq!((bodies(&run.events), run.missing), (sent, 2));

    // The node that had it is back.
    c.send(&receipt, &fragments).await.unwrap();
    let run = bob.sync(&c, now() + 60).await.unwrap();
    assert_eq!(
        (bodies(&run.events), run.missing),
        (vec![b"late".to_vec()], 1)
    );
    let run = bob.sync(&c, now() + 120).await.unwrap();
    assert!(run.events.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn messages_wait_for_the_start_of_their_chat() {
    let (_node, _dir, c) = network().await;
    let (_a, alice) = person();
    let (home, bob) = person();
    bob.sync(&c, now()).await.unwrap();
    let (id, welcome) = alice
        .create_conversation(&c, &[bob.address()], now())
        .await
        .unwrap();
    let (receipt, fragments) = announce(&c, &alice, &bob, &welcome, now()).await;
    alice.send_message(&c, &id, b"1", now() + 1).await.unwrap();
    alice.send_message(&c, &id, b"2", now() + 2).await.unwrap();

    let run = bob.sync(&c, now()).await.unwrap();
    assert_eq!((run.events.len(), run.ignored, run.missing), (0, 0, 1));
    drop(bob);

    let bob = Account::open(home.path()).unwrap();
    c.send(&receipt, &fragments).await.unwrap();
    let run = bob.sync(&c, now() + 60).await.unwrap();
    assert!(matches!(run.events[0], ChatEvent::Joined { .. }));
    assert_eq!(bodies(&run.events), [b"1", b"2"]);
    assert_eq!(run.missing, 0);
}
