//! End-to-end test on a local network of five mailbox nodes (QUIC on 127.0.0.1):
//! a packet goes from Alice to Bob while two nodes are down, the nodes prove they
//! hold their fragments, and every fragment is deleted once Bob confirms collection,
//! including on nodes he did not need to fetch from. Also: nodes and clients of one
//! local network find each other without addresses.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use mailbox_node::client::{params_for, Client};
use mailbox_node::{lan, Node, NodeConfig, NodeEvent};
use packet::{fragment, Attestation, AttestationKind, PacketReceipt, Receipt};
use pq_crypto::{envelope, IdentityKey, SecretKey};

const NODES: usize = 5;

async fn start_network(now: Arc<AtomicU64>) -> (Vec<Node>, Vec<tempfile::TempDir>) {
    let mut nodes: Vec<Node> = Vec::new();
    let mut dirs = Vec::new();
    for _ in 0..NODES {
        let dir = tempfile::tempdir().unwrap();
        let bootstrap = nodes
            .first()
            .map(|n| n.addresses().to_vec())
            .unwrap_or_default();
        let mut cfg = NodeConfig::new(
            dir.path().to_path_buf(),
            vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()],
            bootstrap,
        );
        let n2 = now.clone();
        cfg.clock = Arc::new(move || n2.load(Ordering::SeqCst));
        cfg.sweep_every = Duration::from_millis(200);
        nodes.push(Node::start(cfg).await.unwrap());
        dirs.push(dir);
    }
    (nodes, dirs)
}

async fn client_seeing(bootstrap: &[libp2p::Multiaddr], min: usize) -> Client {
    for _ in 0..5 {
        let c = Client::connect(bootstrap).await.unwrap();
        // Give identify and Kademlia a moment to fill the routing table.
        for _ in 0..20 {
            if c.nodes().await.unwrap().len() >= min {
                return c;
            }
            let _ = c.closest(vec![0; 32]).await;
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
    panic!("client never saw {min} nodes");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn send_collect_with_two_nodes_down() {
    let now = Arc::new(AtomicU64::new(1_800_000_000));
    let (mut nodes, _dirs) = start_network(now.clone()).await;
    let boot = nodes[0].addresses().to_vec();

    // Alice encrypts a file to Bob's receive key and signs the receipt.
    let alice = IdentityKey::generate().unwrap();
    let bob = IdentityKey::generate().unwrap();
    let bob_receive = SecretKey::generate().unwrap();
    let file: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    let env = envelope::seal(&bob_receive.public_key(), &file, b"").unwrap();

    let sender = client_seeing(&boot, NODES).await;
    let params = params_for(NODES);
    let f = fragment(&env, params).unwrap();
    let receipt = Receipt::for_packet(
        alice.verifying_key(),
        bob.verifying_key().address(),
        bob_receive.public_key().fingerprint(),
        &f,
        params,
        env.len() as u64,
        now.load(Ordering::SeqCst),
    )
    .sign(&alice)
    .unwrap();
    let placement = sender.send(&receipt, &f.fragments).await.unwrap();
    assert_eq!(placement.holders.len(), usize::from(params.n));
    assert_eq!(
        placement.nodes().len(),
        NODES,
        "fragments spread over every node"
    );

    // Every holder proves it still has its fragment.
    for (i, (index, peer)) in placement.holders.iter().enumerate() {
        assert!(sender
            .challenge(*peer, &receipt, *index, [i as u8; 32])
            .await
            .unwrap());
    }

    // Two nodes go down (not the bootstrap node).
    let down: Vec<Node> = nodes.drain(3..).collect();
    for n in down {
        n.stop().await;
    }

    // Bob fetches any k fragments from the three remaining nodes and opens the envelope.
    let recipient = client_seeing(&boot, nodes.len()).await;
    let (got, holders) = recipient.fetch(&receipt.info()).await.unwrap();
    assert_eq!(envelope::open(&bob_receive, &got, b"").unwrap(), file);

    // Bob confirms collection; the live nodes delete everything they held.
    let att = Attestation::sign(
        &bob,
        AttestationKind::Collected,
        receipt.receipt.packet_id,
        receipt.digest(),
        now.load(Ordering::SeqCst),
    )
    .unwrap();
    assert_eq!(
        recipient.confirm(&att, holders.iter().copied()).await,
        nodes.len()
    );
    for n in &nodes {
        let s = n.mailbox().store().stats().unwrap();
        assert_eq!((s.fragments, s.tombstones), (0, 1));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn uncollected_packets_expire() {
    let now = Arc::new(AtomicU64::new(1_800_000_000));
    let (nodes, _dirs) = start_network(now.clone()).await;
    let client = client_seeing(nodes[0].addresses(), NODES).await;
    let alice = IdentityKey::generate().unwrap();
    let env = vec![1u8; 3000];
    let params = params_for(NODES);
    let f = fragment(&env, params).unwrap();
    let receipt = Receipt::for_packet(
        alice.verifying_key(),
        alice.verifying_key().address(),
        [0; 32],
        &f,
        params,
        env.len() as u64,
        now.load(Ordering::SeqCst),
    )
    .sign(&alice)
    .unwrap();
    client.send(&receipt, &f.fragments).await.unwrap();
    let total: u64 = nodes
        .iter()
        .map(|n| n.mailbox().store().stats().unwrap().fragments)
        .sum();
    assert_eq!(total, u64::from(params.n));

    now.fetch_add(72 * 3600, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(600)).await;
    for n in &nodes {
        assert_eq!(n.mailbox().store().stats().unwrap(), Default::default());
    }
}

/// With every node up, `k` fragments come from fewer nodes than hold the packet
/// (12 of 20 fragments, 4 per node: 3 of the 5 nodes). The nodes Bob did not
/// fetch from must still learn of the collection and delete their fragments.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn collection_reaches_nodes_not_fetched_from() {
    let now = Arc::new(AtomicU64::new(1_800_000_000));
    let (nodes, _dirs) = start_network(now.clone()).await;
    let boot = nodes[0].addresses().to_vec();

    let alice = IdentityKey::generate().unwrap();
    let bob = IdentityKey::generate().unwrap();
    let bob_receive = SecretKey::generate().unwrap();
    let env = envelope::seal(&bob_receive.public_key(), &[7u8; 50_000], b"").unwrap();
    let sender = client_seeing(&boot, NODES).await;
    let params = params_for(NODES);
    let f = fragment(&env, params).unwrap();
    let receipt = Receipt::for_packet(
        alice.verifying_key(),
        bob.verifying_key().address(),
        bob_receive.public_key().fingerprint(),
        &f,
        params,
        env.len() as u64,
        now.load(Ordering::SeqCst),
    )
    .sign(&alice)
    .unwrap();
    assert_eq!(
        sender
            .send(&receipt, &f.fragments)
            .await
            .unwrap()
            .nodes()
            .len(),
        NODES
    );

    let recipient = client_seeing(&boot, NODES).await;
    let (got, holders) = recipient.fetch(&receipt.info()).await.unwrap();
    assert_eq!(got, env);
    assert_eq!(
        holders.len(),
        NODES,
        "every holder found, not only those used"
    );

    let att = Attestation::sign(
        &bob,
        AttestationKind::Collected,
        receipt.receipt.packet_id,
        receipt.digest(),
        now.load(Ordering::SeqCst),
    )
    .unwrap();
    assert_eq!(recipient.confirm(&att, holders).await, NODES);
    for n in &nodes {
        let s = n.mailbox().store().stats().unwrap();
        assert_eq!((s.fragments, s.tombstones), (0, 1));
    }
}

fn wildcard_node(dir: &tempfile::TempDir, lan: u16) -> NodeConfig {
    let listen = vec!["/ip4/0.0.0.0/udp/0/quic-v1".parse().unwrap()];
    let mut cfg = NodeConfig::new(dir.path().to_path_buf(), listen, Vec::new());
    cfg.lan = Some(lan);
    cfg
}

/// Nodes on one network join each other by themselves, a client finds them
/// without an address, and a packet still goes out when one of them is off.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn local_network_without_addresses() {
    // A free port, so that the test does not meet a real node.
    let probe = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
    let port = probe.local_addr().unwrap().port();
    drop(probe);

    let dirs = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
    let events = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = events.clone();
    let mut cfg = wildcard_node(&dirs[0], port);
    cfg.events = Some(Arc::new(move |e| sink.lock().unwrap().push(e)));
    let first = Node::start(cfg).await.unwrap();
    assert!(first.discoverable());
    // Only one node of a computer can answer, but the other finds it.
    let second = Node::start(wildcard_node(&dirs[1], port)).await.unwrap();
    assert!(!second.discoverable());

    let found = lan::find(port, lan::FIND_WAIT).await;
    assert_eq!(found.len(), 1);
    let client = client_seeing(&found, 2).await;
    assert_eq!(first.activity().nodes, 1);
    assert_eq!(first.activity().devices, 0, "this computer does not count");

    second.stop().await;
    assert_eq!(
        events.lock().unwrap().first(),
        Some(&NodeEvent::NodeConnected),
        "the client on this computer is not reported"
    );
    let alice = IdentityKey::generate().unwrap();
    let bob = IdentityKey::generate().unwrap();
    let key = SecretKey::generate().unwrap().public_key();
    let env = envelope::seal(&key, b"still delivered", b"").unwrap();
    let params = params_for(2);
    let set = fragment(&env, params).unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let receipt = Receipt::for_packet(
        alice.verifying_key(),
        bob.verifying_key().address(),
        key.fingerprint(),
        &set,
        params,
        env.len() as u64,
        now,
    )
    .sign(&alice)
    .unwrap();
    let placement = client.send(&receipt, &set.fragments).await.unwrap();
    assert_eq!(placement.nodes().len(), 1);
    assert_eq!(client.fetch(&receipt.info()).await.unwrap().0, env);
}
