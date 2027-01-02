//! Messages that the network dropped before the contact came back: they are
//! shown as such and can be sent again, with what the contact needs to read them.

use kemloop_bridge::api::account::create_account;
use kemloop_bridge::api::chats::{
    chat_lines, list_chats, queue_text, send_again, set_network, sync_chats, LineKind, LineState,
    SendStep,
};
use kemloop_bridge::api::contacts::add_contact;
use mailbox_node::{Node, NodeConfig};
use tempfile::TempDir;

mod sending;
use sending::deliver;

async fn call<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.unwrap()
}

/// A network of one node, with the app connected to it.
async fn network(app: &str) -> (Node, TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let listen = vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()];
    let node = Node::start(NodeConfig::new(dir.path().to_path_buf(), listen, vec![]))
        .await
        .unwrap();
    let boot = node.addresses().iter().map(|a| a.to_string()).collect();
    let app = app.to_owned();
    call(move || set_network(app, boot, false)).await.unwrap();
    (node, dir)
}

/// As if everything had been sent three days ago.
fn three_days_pass(dir: &TempDir) {
    fn back(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(o) => {
                for (k, v) in o {
                    match v.as_u64() {
                        Some(at) if k == "sent" => *v = (at - 73 * 3600).into(),
                        _ => back(v),
                    }
                }
            }
            serde_json::Value::Array(a) => a.iter_mut().for_each(back),
            _ => {}
        }
    }
    let path = dir.path().join("history.json");
    let mut history = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    back(&mut history);
    std::fs::write(&path, history.to_string()).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_expired_can_be_sent_again() {
    let phones: Vec<_> = (0..2).map(|_| tempfile::tempdir().unwrap()).collect();
    let a = phones[0].path().to_string_lossy().into_owned();
    let b = phones[1].path().to_string_lossy().into_owned();
    let bob = create_account(b.clone()).unwrap();
    let alice = create_account(a.clone()).unwrap();
    let send = |dir: &str| {
        let dir = dir.to_owned();
        call(move || assert_eq!(deliver(&dir), SendStep::Idle))
    };
    let sync = |dir: &str| {
        let dir = dir.to_owned();
        call(move || sync_chats(dir).unwrap().new_messages)
    };
    let lines = |dir: &str| {
        let chat = list_chats(dir.into()).unwrap()[0].id.clone();
        chat_lines(dir.into(), chat).unwrap()
    };
    let states = |dir: &str| -> Vec<_> { lines(dir).iter().filter_map(|l| l.state).collect() };

    let old = network(&a).await;
    sync(&b).await;
    for text in ["one", "two"] {
        queue_text(a.clone(), bob.address.clone(), None, text.into()).unwrap();
    }
    send(&a).await;
    assert_eq!(states(&a), [LineState::Sent; 2]);
    let chat = list_chats(a.clone()).unwrap()[0].id.clone();
    send_again(a.clone(), chat.clone()).unwrap();
    assert_eq!(
        states(&a),
        [LineState::Sent; 2],
        "the network still has them"
    );

    // Bob does not come back until the network has dropped them.
    three_days_pass(&phones[0]);
    assert_eq!(states(&a), [LineState::Expired; 2]);
    let _new = network(&a).await;
    drop(old);
    assert_eq!(sync(&b).await, 0);
    sync(&a).await;

    send_again(a.clone(), chat.clone()).unwrap();
    assert_eq!(states(&a), [LineState::Queued; 2]);
    send(&a).await;
    assert_eq!(states(&a), [LineState::Sent; 2]);
    assert_eq!(sync(&b).await, 2);
    use LineKind::{Started, Text};
    let kinds = |dir: &str| -> Vec<_> { lines(dir).iter().map(|l| l.kind).collect() };
    assert_eq!(kinds(&b), [Started, Text, Text]);

    // He has them, but Alice, whom he does not know, cannot tell. A message
    // written now also brings again what starts the chat, and nothing breaks.
    three_days_pass(&phones[0]);
    queue_text(a.clone(), bob.address.clone(), None, "three".into()).unwrap();
    send(&a).await;
    use LineState::{Delivered, Expired, Sent};
    assert_eq!(states(&a), [Expired, Expired, Sent]);
    assert_eq!(sync(&b).await, 1);
    assert_eq!(kinds(&b), [Started, Text, Text, Text]);

    // Late is not never.
    add_contact(b.clone(), "Alice".into(), alice.address).unwrap();
    send(&b).await;
    sync(&a).await;
    assert_eq!(states(&a), [Delivered; 3]);
}
