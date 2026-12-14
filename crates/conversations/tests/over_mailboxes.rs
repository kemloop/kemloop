//! A group conversation carried by mailbox packets through five local mailbox
//! nodes: every key package, welcome, commit and message is a packet, encrypted
//! again to the recipient's one-time receive key, collected and deleted.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use client_core::{Account, MailboxClient};
use conversations::{Event, Participant};
use mailbox_node::{Node, NodeConfig};

const NODES: usize = 5;

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

async fn start_network() -> (Vec<Node>, Vec<tempfile::TempDir>) {
    let mut nodes: Vec<Node> = Vec::new();
    let mut dirs = Vec::new();
    for _ in 0..NODES {
        let dir = tempfile::tempdir().unwrap();
        let bootstrap = nodes
            .first()
            .map(|n| n.addresses().to_vec())
            .unwrap_or_default();
        let cfg = NodeConfig::new(
            dir.path().to_path_buf(),
            vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()],
            bootstrap,
        );
        nodes.push(Node::start(cfg).await.unwrap());
        dirs.push(dir);
    }
    (nodes, dirs)
}

async fn client(boot: &[libp2p::Multiaddr]) -> MailboxClient {
    for _ in 0..5 {
        let c = MailboxClient::connect(boot).await.unwrap();
        for _ in 0..20 {
            if c.nodes().await.unwrap().len() >= NODES {
                return c;
            }
            let _ = c.closest(vec![0; 32]).await;
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
    panic!("client never saw every node");
}

/// Sends `frame` from one account to another as a mailbox packet and collects it.
async fn deliver(net: &MailboxClient, from: &Account, to: &Account, frame: &[u8]) -> Vec<u8> {
    let key = to.new_receive_key().unwrap();
    let sent = from
        .send(net, to.address(), &key, frame, now())
        .await
        .unwrap();
    to.collect(net, &sent.receipt, now()).await.unwrap().data
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn group_chat_over_mailboxes() {
    let (nodes, _dirs) = start_network().await;
    let net = client(nodes[0].addresses()).await;

    let homes: Vec<_> = (0..3).map(|_| tempfile::tempdir().unwrap()).collect();
    let accounts: Vec<Account> = homes
        .iter()
        .map(|h| Account::create(h.path()).unwrap())
        .collect();
    let [alice, bob, carol] = [&accounts[0], &accounts[1], &accounts[2]];
    let pa = Participant::new(alice.identity_key()).unwrap();
    let pb = Participant::new(bob.identity_key()).unwrap();
    let pc = Participant::new(carol.identity_key()).unwrap();
    assert_eq!(pa.address(), alice.address());

    // Bob and Carol send Alice their key packages.
    let kp_b = deliver(&net, bob, alice, &pb.key_package().unwrap()).await;
    let kp_c = deliver(&net, carol, alice, &pc.key_package().unwrap()).await;

    // Alice starts the group with both and sends each the welcome.
    let mut a = pa.create().unwrap();
    let (_commit, welcome) = a.add(&pa, &[kp_b, kp_c]).unwrap();
    let mut b = pb.join(&deliver(&net, alice, bob, &welcome).await).unwrap();
    let mut c = pc
        .join(&deliver(&net, alice, carol, &welcome).await)
        .unwrap();
    assert_eq!(b.members().len(), 3);
    assert_eq!(c.members(), a.members());

    // A message from Alice reaches both.
    let m = a.send(&pa, "Hola familia".as_bytes()).unwrap();
    for (acct, conv, p) in [(bob, &mut b, &pb), (carol, &mut c, &pc)] {
        let got = deliver(&net, alice, acct, &m).await;
        assert_eq!(
            conv.receive(p, &got).unwrap(),
            Event::Message {
                from: alice.address(),
                body: "Hola familia".as_bytes().to_vec()
            }
        );
    }

    // Alice removes Carol; both learn it.
    let commit = a.remove(&pa, &[carol.address()]).unwrap();
    let got = deliver(&net, alice, bob, &commit).await;
    assert_eq!(
        b.receive(&pb, &got).unwrap(),
        Event::Membership {
            added: vec![],
            removed: vec![carol.address()]
        }
    );
    let got = deliver(&net, alice, carol, &commit).await;
    assert_eq!(c.receive(&pc, &got).unwrap(), Event::Removed);

    // Bob's next message cannot be read by Carol even if she obtains it.
    let m = b.send(&pb, b"only for Alice now").unwrap();
    let got = deliver(&net, bob, alice, &m).await;
    assert_eq!(
        a.receive(&pa, &got).unwrap(),
        Event::Message {
            from: bob.address(),
            body: b"only for Alice now".to_vec()
        }
    );
    assert!(c.receive(&pc, &m).is_err());

    // Every packet was collected, so no node holds anything.
    for n in &nodes {
        assert_eq!(n.mailbox().store().stats().unwrap().fragments, 0);
    }
}
