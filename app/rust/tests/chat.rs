//! Two phones chat through three local mailbox nodes, using only the
//! functions the app calls.

use kemloop_bridge::api::account::create_account;
use kemloop_bridge::api::chats::{
    chat_lines, list_chats, mark_read, network_ready, send_text, set_network, start_chat,
    sync_chats, LineKind,
};
use mailbox_node::{Node, NodeConfig};

/// Runs a blocking bridge call outside the test's async runtime.
async fn call<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_phones_chat() {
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
    let boot: Vec<String> = nodes[0].addresses().iter().map(|a| a.to_string()).collect();
    let any = dirs[0].path().to_string_lossy().into_owned();
    let found = call(move || set_network(any, boot, false)).await.unwrap();
    assert!(found >= 1 && network_ready());

    let phones: Vec<_> = (0..2).map(|_| tempfile::tempdir().unwrap()).collect();
    let a = phones[0].path().to_string_lossy().into_owned();
    let b = phones[1].path().to_string_lossy().into_owned();
    let bob = create_account(b.clone()).unwrap();
    create_account(a.clone()).unwrap();

    // Both phones come online.
    for d in [a.clone(), b.clone()] {
        let s = call(move || sync_chats(d)).await.unwrap();
        assert_eq!(s.new_messages, 0);
    }

    let (a2, addr) = (a.clone(), bob.address.clone());
    let id = call(move || start_chat(a2, addr)).await.unwrap();
    // Opening the chat again finds the same one.
    let (a2, addr) = (a.clone(), bob.address.clone());
    assert_eq!(call(move || start_chat(a2, addr)).await.unwrap(), id);
    let (a2, id2) = (a.clone(), id.clone());
    let sent = call(move || send_text(a2, id2, " hello Bob ".into()))
        .await
        .unwrap();
    assert_eq!(sent.text, "hello Bob");
    assert!(sent.outgoing);

    let b2 = b.clone();
    let s = call(move || sync_chats(b2)).await.unwrap();
    assert_eq!(s.new_messages, 1);
    assert_eq!(s.changed, vec![id.clone()]);
    let chats = list_chats(b.clone()).unwrap();
    assert_eq!(chats.len(), 1);
    assert_eq!(chats[0].unread, 1);
    let lines = chat_lines(b.clone(), id.clone()).unwrap();
    let kinds: Vec<_> = lines.iter().map(|l| l.kind).collect();
    assert_eq!(kinds, vec![LineKind::Started, LineKind::Text]);
    assert_eq!(lines[1].text, "hello Bob");
    assert!(!lines[1].outgoing);
    mark_read(b.clone(), id.clone()).unwrap();
    assert_eq!(list_chats(b.clone()).unwrap()[0].unread, 0);

    let (b2, id2) = (b.clone(), id.clone());
    call(move || send_text(b2, id2, "hi!".into()))
        .await
        .unwrap();
    let a2 = a.clone();
    let s = call(move || sync_chats(a2)).await.unwrap();
    assert_eq!(s.new_messages, 1);
    let lines = chat_lines(a.clone(), id).unwrap();
    assert_eq!(lines.last().unwrap().text, "hi!");
    assert_eq!(lines.last().unwrap().from, bob.address);
}
