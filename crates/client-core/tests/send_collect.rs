//! Two accounts exchange a file through three local mailbox nodes.

use std::time::Duration;

use client_core::{Account, AccountError, MailboxClient};
use mailbox_node::{Node, NodeConfig};

async fn client(boot: &[libp2p::Multiaddr], min: usize) -> MailboxClient {
    let c = MailboxClient::connect(boot).await.unwrap();
    for _ in 0..50 {
        if c.nodes().await.unwrap().len() >= min {
            return c;
        }
        let _ = c.closest(vec![0; 32]).await;
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("client never saw {min} nodes");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn alice_sends_bob_collects() {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let mut nodes = Vec::new();
    let mut dirs = Vec::new();
    for _ in 0..3 {
        let dir = tempfile::tempdir().unwrap();
        let boot = nodes
            .first()
            .map(|n: &Node| n.addresses().to_vec())
            .unwrap_or_default();
        let cfg = NodeConfig::new(
            dir.path().to_path_buf(),
            vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()],
            boot,
        );
        nodes.push(Node::start(cfg).await.unwrap());
        dirs.push(dir);
    }
    let boot = nodes[0].addresses().to_vec();

    let homes = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let alice = Account::create(homes.0.path()).unwrap();
    let bob = Account::create(homes.1.path()).unwrap();
    assert!(matches!(
        Account::create(homes.1.path()),
        Err(AccountError::Exists(_))
    ));
    let bob_key = bob.new_receive_key().unwrap();

    let photo: Vec<u8> = (0..300_000u32).map(|i| (i * 7 % 256) as u8).collect();
    let c = client(&boot, 3).await;
    let sent = alice
        .send(&c, bob.address(), &bob_key, &photo, now)
        .await
        .unwrap();
    assert_eq!(sent.placement.nodes().len(), 3);

    // Alice cannot collect a packet addressed to Bob.
    assert!(matches!(
        alice.collect(&c, &sent.receipt, now).await,
        Err(AccountError::NotForMe(_))
    ));

    let bob = Account::open(homes.1.path()).unwrap();
    let got = bob.collect(&c, &sent.receipt, now + 60).await.unwrap();
    assert_eq!(got.data, photo);
    assert_eq!(got.nodes_confirmed, 3);
    for n in &nodes {
        assert_eq!(n.mailbox().store().stats().unwrap().fragments, 0);
    }
    // The receive key was used once and deleted.
    assert!(matches!(
        bob.collect(&c, &sent.receipt, now + 120).await,
        Err(AccountError::UnknownReceiveKey(_))
    ));
}
