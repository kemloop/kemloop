//! Questions about the test chain travel through a node (spec/05 §11).

use std::sync::Arc;
use std::time::Duration;

use mailbox_node::{Client, Node, NodeConfig};

#[tokio::test(flavor = "multi_thread")]
async fn the_node_that_keeps_the_chain_answers() {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let listen = || vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()];
    let mut cfg = NodeConfig::new(a.path().into(), listen(), vec![]);
    cfg.chain = Some(Arc::new(|q| {
        Box::pin(async move {
            // The node goes on with other requests while the chain works.
            tokio::time::sleep(Duration::from_millis(200)).await;
            (q != b"off").then(|| [b"re: ", q.as_slice()].concat())
        })
    }));
    let keeper = Node::start(cfg).await.unwrap();
    let boot = keeper.addresses().to_vec();
    let other = Node::start(NodeConfig::new(b.path().into(), listen(), boot.clone()))
        .await
        .unwrap();
    let client = Client::connect(&[boot, other.addresses().to_vec()].concat())
        .await
        .unwrap();

    let ask = |peer, q: &str| client.ask_chain(peer, q.as_bytes().to_vec());
    let (one, two) = tokio::join!(ask(keeper.peer_id(), "1"), ask(keeper.peer_id(), "2"));
    assert_eq!(one.unwrap().unwrap(), b"re: 1");
    assert_eq!(two.unwrap().unwrap(), b"re: 2");
    assert_eq!(ask(keeper.peer_id(), "off").await.unwrap(), None);
    assert_eq!(ask(other.peer_id(), "1").await.unwrap(), None);
    keeper.stop().await;
    other.stop().await;
}
