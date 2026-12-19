//! Automatic delivery (spec/05 §7): published keys, one packet per device, inboxes.

use std::time::Duration;

use client_core::{Account, MailboxClient, RECEIVE_KEYS_PER_NODE};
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
async fn send_to_every_device_and_read_the_inbox() {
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
    let c = client(&boot, 3).await;

    let homes: Vec<_> = (0..4).map(|_| tempfile::tempdir().unwrap()).collect();
    let alice = Account::create(homes[0].path()).unwrap();
    let bob = Account::create(homes[1].path()).unwrap();
    // Bob's laptop is a linked device with its own key.
    let laptop_key = Account::create_device(homes[2].path()).unwrap();
    let cert = bob.certify_device(&laptop_key, now).unwrap();
    Account::install_certificate(homes[2].path(), &cert).unwrap();
    let laptop = Account::open(homes[2].path()).unwrap();
    let carol = Account::create(homes[3].path()).unwrap();

    // Nobody has published keys yet: nothing can be sent.
    assert!(alice
        .send_to(&c, bob.address(), b"hi", now)
        .await
        .unwrap()
        .is_empty());

    let per_device = 3 * RECEIVE_KEYS_PER_NODE as usize;
    assert_eq!(bob.publish_receive_keys(&c, now).await.unwrap(), per_device);
    assert_eq!(
        laptop.publish_receive_keys(&c, now).await.unwrap(),
        per_device
    );

    // One packet per device of Bob's account, each with its receipt in Bob's inbox.
    let sent = alice
        .send_to(&c, bob.address(), b"dinner at eight", now)
        .await
        .unwrap();
    assert_eq!(sent.len(), 2);
    assert!(sent.iter().all(|d| d.notified == 3));

    // Each device collects its own packet and skips the other's.
    let phone_run = bob.check_inbox(&c, now).await.unwrap();
    assert_eq!(phone_run.collected.len(), 1);
    assert_eq!(phone_run.collected[0].data, b"dinner at eight");
    assert_eq!(phone_run.skipped, 1);
    let laptop_run = laptop.check_inbox(&c, now).await.unwrap();
    assert_eq!(laptop_run.collected.len(), 1);
    assert_eq!(laptop_run.collected[0].data, b"dinner at eight");
    assert_eq!(laptop_run.skipped, 1);

    // The saved position means nothing is handled twice.
    let again = bob.check_inbox(&c, now).await.unwrap();
    assert!(again.collected.is_empty() && again.skipped == 0);

    // A reply in the other direction, and nothing for an account without keys.
    alice.publish_receive_keys(&c, now).await.unwrap();
    assert_eq!(
        bob.send_to(&c, alice.address(), b"ok!", now)
            .await
            .unwrap()
            .len(),
        1
    );
    let run = alice.check_inbox(&c, now).await.unwrap();
    assert_eq!(run.collected.len(), 1);
    assert_eq!(run.collected[0].data, b"ok!");
    let nothing = alice.send_to(&c, carol.address(), b"?", now).await.unwrap();
    assert!(nothing.is_empty());
    // Carol's first inbox check publishes her keys, so she can be reached after it.
    let first = carol.check_inbox(&c, now).await.unwrap();
    assert!(first.collected.is_empty());
    assert_eq!(first.published, 3 * RECEIVE_KEYS_PER_NODE as usize);
    let hello = alice
        .send_to(&c, carol.address(), b"hello", now)
        .await
        .unwrap();
    assert_eq!(hello.len(), 1);

    // Taking keys until a node runs low makes the next inbox check top it up.
    for _ in 0..(RECEIVE_KEYS_PER_NODE - 1) {
        alice.send_to(&c, bob.address(), b"x", now).await.unwrap();
    }
    let run = bob.check_inbox(&c, now).await.unwrap();
    assert!(run.published > 0, "no keys were topped up");
}
