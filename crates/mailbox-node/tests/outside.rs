//! Nodes and clients of different homes meet knowing only a peer id, through a
//! bridge. The bridge and the directory of the test run on this computer.

mod common;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use common::bridges;
use mailbox_node::client::{params_for, Client};
use mailbox_node::{outside, Bridges, Node, NodeConfig};
use packet::{fragment, PacketReceipt, Receipt};
use pq_crypto::{envelope, IdentityKey, SecretKey};

async fn home(dir: &tempfile::TempDir, bridges: &Bridges) -> Node {
    let mut cfg = NodeConfig::new(
        dir.path().to_path_buf(),
        vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()],
        Vec::new(),
    );
    cfg.keypair = mailbox_node::load_or_create_key(dir.path()).unwrap();
    cfg.outside = Some(bridges.clone());
    let node = Node::start(cfg).await.unwrap();
    until("the node reaches the bridge", || {
        node.outside() == Some(true)
    })
    .await;
    node
}

async fn until(what: &str, done: impl Fn() -> bool) {
    for _ in 0..150 {
        if done() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("not in time: {what}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn homes_join_one_network() {
    let (bridges, _relay) = bridges().await;
    let dirs: Vec<_> = (0..3).map(|_| tempfile::tempdir().unwrap()).collect();
    let mut nodes = Vec::new();
    for d in &dirs {
        nodes.push(home(d, &bridges).await);
    }
    let ids: Vec<_> = nodes.iter().map(Node::peer_id).collect();
    let at = |i: usize| outside::address(ids[i]);

    // Someone who knows two homes introduces them. Someone else, who knows only
    // the second and the third, joins the rest.
    let one = Client::connect_outside(&[at(0), at(1)], &bridges)
        .await
        .unwrap();
    assert_eq!(one.outside_nodes().await.unwrap().len(), 2);
    one.introduce().await.unwrap();
    let two = Client::connect_outside(&[at(1), at(2)], &bridges)
        .await
        .unwrap();
    two.introduce().await.unwrap();
    until("every node knows another", || {
        nodes.iter().all(|n| n.activity().nodes >= 1)
    })
    .await;

    // A third person knows only the first home, and a message left by the
    // second reaches them.
    let three = Client::connect_outside(&[at(0)], &bridges).await.unwrap();
    for c in [&two, &three] {
        for _ in 0..50 {
            if c.nodes().await.unwrap().len() == 3 {
                break;
            }
            let _ = c.closest(vec![0; 32]).await;
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert_eq!(c.nodes().await.unwrap().len(), 3);
    }
    let alice = IdentityKey::generate().unwrap();
    let bob = IdentityKey::generate().unwrap();
    let key = SecretKey::generate().unwrap().public_key();
    let env = envelope::seal(&key, &[7; 100_000], b"").unwrap();
    let params = params_for(3);
    let set = fragment(&env, params).unwrap();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let receipt = Receipt::for_packet(
        alice.verifying_key(),
        bob.verifying_key().address(),
        key.fingerprint(),
        &set,
        params,
        env.len() as u64,
        now.as_secs(),
    )
    .sign(&alice)
    .unwrap();
    let placement = two.send(&receipt, &set.fragments).await.unwrap();
    assert_eq!(placement.nodes().len(), 3);
    assert_eq!(three.fetch(&receipt.info()).await.unwrap().0, env);

    // One home turns its computer off. Nobody waits for it more than once.
    let off = nodes.pop().unwrap();
    let gone = off.peer_id();
    off.stop().await;
    let began = std::time::Instant::now();
    let four = Client::connect_outside(&[at(0), at(1), outside::address(gone)], &bridges)
        .await
        .unwrap();
    assert!(
        began.elapsed() < Duration::from_secs(5),
        "{:?}",
        began.elapsed()
    );
    assert_eq!(four.connected_nodes().await.unwrap(), 2);
    assert_eq!(four.fetch(&receipt.info()).await.unwrap().0, env);
    assert!(
        began.elapsed() < Duration::from_secs(15),
        "{:?}",
        began.elapsed()
    );

    // After a restart the node finds the others by itself.
    nodes.remove(0).stop().await;
    let again = home(&dirs[0], &bridges).await;
    until("the node is back in the network", || {
        again.activity().nodes >= 1
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_local_node_stays_local() {
    let (bridges, _relay) = bridges().await;
    let dir = tempfile::tempdir().unwrap();
    let listen = vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()];
    let node = Node::start(NodeConfig::new(
        dir.path().to_path_buf(),
        listen,
        Vec::new(),
    ))
    .await
    .unwrap();
    assert_eq!(node.outside(), None);
    let client = Client::connect_outside(&[outside::address(node.peer_id())], &bridges)
        .await
        .unwrap();
    assert!(client.closest(vec![0; 32]).await.unwrap().is_empty());
}
