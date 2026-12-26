//! Nodes and clients of different homes meet knowing only a peer id, through a
//! bridge. The bridge and the directory of the test run on this computer.

use std::collections::HashMap;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use iroh_relay::server::{RelayConfig, Server, ServerConfig};
use mailbox_node::client::{params_for, Client};
use mailbox_node::{outside, Bridges, Node, NodeConfig};
use packet::{fragment, Receipt};
use pq_crypto::{envelope, IdentityKey, SecretKey};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

type Records = Arc<Mutex<HashMap<String, Vec<u8>>>>;

/// A minimal pkarr relay: keeps the last record PUT under each path.
async fn serve_directory(mut s: TcpStream, records: Records) -> std::io::Result<()> {
    loop {
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(s.read_u8().await?);
        }
        let head = String::from_utf8_lossy(&head).to_lowercase();
        let mut words = head.split_whitespace();
        let (method, path) = (words.next().unwrap(), words.next().unwrap().to_owned());
        let len = head
            .lines()
            .find_map(|l| l.strip_prefix("content-length:"))
            .map_or(0, |v| v.trim().parse().unwrap());
        let mut body = vec![0; len];
        s.read_exact(&mut body).await?;
        let (status, answer) = if method == "put" {
            records.lock().unwrap().insert(path, body);
            ("204 No Content", Vec::new())
        } else {
            match records.lock().unwrap().get(&path) {
                Some(r) => ("200 OK", r.clone()),
                None => ("404 Not Found", Vec::new()),
            }
        };
        let head = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\n\r\n",
            answer.len()
        );
        s.write_all(head.as_bytes()).await?;
        s.write_all(&answer).await?;
    }
}

async fn bridges() -> (Bridges, Server) {
    let mut config = ServerConfig::default();
    config.relay = Some(RelayConfig::new((Ipv4Addr::LOCALHOST, 0)));
    let relay = Server::spawn(config).await.unwrap();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let directory = format!("http://{}/pkarr", listener.local_addr().unwrap());
    let records = Records::default();
    tokio::spawn(async move {
        while let Ok((s, _)) = listener.accept().await {
            tokio::spawn(serve_directory(s, records.clone()));
        }
    });
    let relays = vec![format!("http://{}", relay.http_addr().unwrap())];
    (Bridges { relays, directory }, relay)
}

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
    assert_eq!(three.fetch(&receipt).await.unwrap().0, env);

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
    assert_eq!(four.fetch(&receipt).await.unwrap().0, env);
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
