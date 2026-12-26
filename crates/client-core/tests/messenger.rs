//! Conversations over automatic delivery: two people chat by address alone
//! through three local mailbox nodes.

use std::time::Duration;

use client_core::{Account, AccountError, ChatEvent, MailboxClient};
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
async fn chat_by_address() {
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
    let c = client(nodes[0].addresses(), 3).await;

    let homes: Vec<_> = (0..2).map(|_| tempfile::tempdir().unwrap()).collect();
    let alice = Account::create(homes[0].path()).unwrap();
    let bob = Account::create(homes[1].path()).unwrap();

    // Bob has never been online: he cannot be reached yet.
    let err = alice
        .start_conversation(&c, &[bob.address()], now)
        .await
        .unwrap_err();
    assert!(matches!(err, AccountError::Unreachable(a) if a == bob.address()));

    // Coming online publishes receive keys and key packages.
    assert!(alice.sync(&c, now).await.unwrap().events.is_empty());
    assert!(bob.sync(&c, now).await.unwrap().events.is_empty());

    let id = alice
        .start_conversation(&c, &[bob.address()], now)
        .await
        .unwrap();
    let run = bob.sync(&c, now).await.unwrap();
    assert_eq!(run.events.len(), 1);
    match &run.events[0] {
        ChatEvent::Joined {
            conversation,
            members,
        } => {
            assert_eq!(conversation, &id);
            assert!(members.contains(&alice.address()) && members.contains(&bob.address()));
        }
        e => panic!("expected a join, got {e:?}"),
    }

    assert_eq!(
        alice.send_message(&c, &id, b"hi Bob", now).await.unwrap(),
        1
    );
    let run = bob.sync(&c, now).await.unwrap();
    assert_eq!(
        run.events,
        vec![ChatEvent::Message {
            conversation: id.clone(),
            from: alice.address(),
            body: b"hi Bob".to_vec(),
        }]
    );

    bob.send_message(&c, &id, b"hi Alice", now).await.unwrap();
    // A second later: the inbox orders by the sender's time in seconds, so two
    // messages sent in the same second may arrive in either order (spec/06 open points).
    bob.send_message(&c, &id, b"how are you?", now + 1)
        .await
        .unwrap();
    let run = alice.sync(&c, now).await.unwrap();
    let texts: Vec<_> = run
        .events
        .iter()
        .map(|e| match e {
            ChatEvent::Message { from, body, .. } => {
                assert_eq!(*from, bob.address());
                body.clone()
            }
            e => panic!("expected messages, got {e:?}"),
        })
        .collect();
    assert_eq!(texts, vec![b"hi Alice".to_vec(), b"how are you?".to_vec()]);

    // State survives reopening the account.
    let bob_again = Account::open(homes[1].path()).unwrap();
    assert_eq!(bob_again.conversations().unwrap().len(), 1);
    // Bob's key package was used: the next sync tops it up and he stays reachable.
    let id2 = alice
        .start_conversation(&c, &[bob.address()], now)
        .await
        .unwrap();
    let run = bob_again.sync(&c, now).await.unwrap();
    assert!(
        matches!(&run.events[..], [ChatEvent::Joined { conversation, .. }] if conversation == &id2)
    );

    // The first message of a new conversation, sent in the same second as the
    // welcome, may sort before it in the inbox. It must not be lost.
    let mut started = Vec::new();
    for _ in 0..6 {
        let id = alice
            .start_conversation(&c, &[bob.address()], now)
            .await
            .unwrap();
        alice.send_message(&c, &id, b"first", now).await.unwrap();
        started.push(id);
    }
    let run = bob_again.sync(&c, now).await.unwrap();
    assert_eq!(run.ignored, 0);
    for id in started {
        let of_id: Vec<_> = run
            .events
            .iter()
            .filter(|e| match e {
                ChatEvent::Joined { conversation, .. }
                | ChatEvent::Message { conversation, .. } => *conversation == id,
                _ => false,
            })
            .collect();
        assert!(
            matches!(
                of_id[..],
                [ChatEvent::Joined { .. }, ChatEvent::Message { .. }]
            ),
            "{of_id:?}"
        );
    }
}
