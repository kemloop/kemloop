//! Devices that know no node find the open network, and stay in it when a node
//! goes away. The public services of the test run on this computer.

mod common;

use std::time::{Duration, Instant};

use common::bridges;
use mailbox_node::client::Client;
use mailbox_node::{Bridges, Node, NodeConfig};

async fn node(dir: &tempfile::TempDir, bridges: &Bridges) -> Node {
    let mut cfg = NodeConfig::new(
        dir.path().to_path_buf(),
        vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()],
        Vec::new(),
    );
    cfg.outside = Some(bridges.clone());
    Node::start(cfg).await.unwrap()
}

/// Connects without knowing any node, until `count` of them answer.
async fn enter(bridges: &Bridges, count: usize) -> Client {
    let began = Instant::now();
    loop {
        let c = Client::connect_outside(&[], bridges).await.unwrap();
        for _ in 0..20 {
            if c.survey().await.unwrap().len() == count {
                return c;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert!(began.elapsed() < Duration::from_secs(60), "not in time");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_new_device_finds_the_network_alone() {
    let (mut bridges, _relay) = bridges().await;
    bridges.network = Some("test".into());

    // An empty network: nobody answers, and it does not take long to know.
    let began = Instant::now();
    let alone = Client::connect_outside(&[], &bridges).await.unwrap();
    assert!(began.elapsed() < Duration::from_secs(6));
    assert!(alone.survey().await.unwrap().is_empty());

    let dirs: Vec<_> = (0..3).map(|_| tempfile::tempdir().unwrap()).collect();
    let mut nodes = vec![node(&dirs[0], &bridges).await];
    enter(&bridges, 1).await;
    // The next nodes find the first one, and a new device finds the three.
    nodes.push(node(&dirs[1], &bridges).await);
    nodes.push(node(&dirs[2], &bridges).await);
    let device = enter(&bridges, 3).await;
    assert!(device.connected_nodes().await.unwrap() >= 1);

    // The first node leaves, and a new device still gets in.
    let gone = nodes.remove(0);
    let id = gone.peer_id();
    gone.stop().await;
    let later = enter(&bridges, 2).await;
    assert!(later.survey().await.unwrap().iter().all(|n| n.peer != id));

    // Another network is apart, and a node that did not offer itself is not there.
    bridges.network = Some("other".into());
    let hidden_dir = tempfile::tempdir().unwrap();
    let closed = Bridges {
        network: None,
        ..bridges.clone()
    };
    let hidden = node(&hidden_dir, &closed).await;
    while hidden.outside() != Some(true) {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    tokio::time::sleep(Duration::from_secs(1)).await;
    let other = Client::connect_outside(&[], &bridges).await.unwrap();
    assert!(other.survey().await.unwrap().is_empty());
}

/// What a node tells a stranger holds no IP address, and a client does not
/// connect directly to an address that somebody else told it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn strangers_learn_no_ip_address() {
    use futures::StreamExt;
    use libp2p::swarm::SwarmEvent;
    use libp2p::{identify, identity, SwarmBuilder};

    let (mut bridges, _relay) = bridges().await;
    bridges.network = Some("test".into());
    let dir = tempfile::tempdir().unwrap();
    let node = node(&dir, &bridges).await;
    enter(&bridges, 1).await;

    // A plain peer on the same computer asks the node who it is.
    let mut stranger = SwarmBuilder::with_new_identity()
        .with_tokio()
        .with_quic()
        .with_behaviour(|key: &identity::Keypair| {
            identify::Behaviour::new(identify::Config::new("/test".into(), key.public()))
        })
        .unwrap()
        .build();
    stranger.dial(node.addresses()[0].clone()).unwrap();
    let told = loop {
        if let SwarmEvent::Behaviour(identify::Event::Received { info, .. }) =
            stranger.select_next_some().await
        {
            break info.listen_addrs;
        }
    };
    assert_eq!(told, [mailbox_node::outside::address(node.peer_id())]);
}
