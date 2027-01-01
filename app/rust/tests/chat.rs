//! Two phones chat through three local mailbox nodes, using only the
//! functions the app calls.

use kemloop_bridge::api::account::create_account;
use kemloop_bridge::api::chats::{
    chat_lines, list_chats, mark_read, network_ready, queue_text, send_next, set_network,
    sync_chats, LineKind, LineState, SendStep,
};
use kemloop_bridge::api::contacts::add_contact;
use mailbox_node::{Node, NodeConfig};

mod sending;
use sending::deliver;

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
    let alice = create_account(a.clone()).unwrap();

    // Both phones come online.
    for d in [a.clone(), b.clone()] {
        let s = call(move || sync_chats(d)).await.unwrap();
        assert_eq!(s.new_messages, 0);
    }

    // What a phone shows of the chat: each text with how far it got.
    let texts = |dir: &str| -> Vec<(String, Option<LineState>)> {
        let chat = list_chats(dir.into()).unwrap()[0].id.clone();
        let lines = chat_lines(dir.into(), chat).unwrap();
        let texts = lines.into_iter().filter(|l| l.kind == LineKind::Text);
        texts.map(|l| (l.text, l.state)).collect()
    };
    let send = |dir: &str| {
        let dir = dir.to_owned();
        call(move || assert_eq!(deliver(&dir), SendStep::Idle))
    };
    let sync = |dir: &str| {
        let dir = dir.to_owned();
        call(move || sync_chats(dir).unwrap())
    };
    let queued = |text: &str| (text.to_owned(), Some(LineState::Queued));

    // Messages show at once, before the network is used, also the first one.
    for text in [" hello Bob ", "how are you?", "are you there?"] {
        queue_text(a.clone(), bob.address.clone(), None, text.into()).unwrap();
    }
    let written = ["hello Bob", "how are you?", "are you there?"];
    assert_eq!(texts(&a), written.map(queued));
    send(&a).await;
    let id = list_chats(a.clone()).unwrap()[0].id.clone();
    let kinds = |dir: &str| -> Vec<LineKind> {
        let lines = chat_lines(dir.into(), id.clone()).unwrap();
        lines.iter().map(|l| l.kind).collect()
    };
    use LineKind::{Started, Text};
    assert_eq!(kinds(&a), vec![Started, Text, Text, Text]);
    let all = |state| written.map(|t| (t.to_owned(), Some(state)));
    assert_eq!(texts(&a), all(LineState::Sent));

    // They arrive in the order they were written, although in the same second.
    let s = sync(&b).await;
    assert_eq!((s.new_messages, s.changed), (3, vec![id.clone()]));
    assert_eq!(kinds(&b), vec![Started, Text, Text, Text]);
    assert_eq!(texts(&b), written.map(|t| (t.to_owned(), None)));
    assert_eq!(list_chats(b.clone()).unwrap()[0].unread, 3);

    // Alice is a stranger to Bob: nothing tells her that he is there.
    send(&b).await;
    assert_eq!(sync(&a).await.changed, Vec::<String>::new());

    // Once she is his contact she learns that they arrived, and then, when he
    // opens the chat, that he read them.
    add_contact(b.clone(), "Alice".into(), alice.address.clone()).unwrap();
    send(&b).await;
    let s = sync(&a).await;
    assert_eq!((s.new_messages, s.changed), (0, vec![id.clone()]));
    assert_eq!(texts(&a), all(LineState::Delivered));
    mark_read(b.clone(), id.clone()).unwrap();
    assert_eq!(list_chats(b.clone()).unwrap()[0].unread, 0);
    send(&b).await;
    sync(&a).await;
    assert_eq!(texts(&a), all(LineState::Read));

    // Bob answers in the same chat.
    let to = alice.address.clone();
    let chat = queue_text(b.clone(), to, Some(id.clone()), "hi!".into()).unwrap();
    assert_eq!(chat, id);
    send(&b).await;
    assert_eq!(sync(&a).await.new_messages, 1);
    let lines = chat_lines(a.clone(), id).unwrap();
    assert_eq!(lines.last().unwrap().text, "hi!");
    assert_eq!(lines.last().unwrap().from, bob.address);
    // The acknowledgement of an acknowledgement does not exist.
    send(&a).await;
    sync(&b).await;
    assert_eq!(texts(&b).last().unwrap().1, Some(LineState::Delivered));
    let quiet = b.clone();
    assert_eq!(
        call(move || send_next(quiet)).await.unwrap(),
        SendStep::Idle
    );

    // The app stops after storing a message and before the core notes it: the
    // message is not shown twice, and the chat goes on.
    let say = |text: &str| {
        queue_text(a.clone(), bob.address.clone(), None, text.into()).unwrap();
    };
    say("once");
    send(&a).await;
    let state = phones[1].path().join("conversations.klcs");
    let incoming = phones[1].path().join("incoming");
    let before = std::fs::read(&state).unwrap();
    let account = client_core::Account::open(phones[1].path()).unwrap();
    let boot = nodes[0].addresses().to_vec();
    let client = client_core::MailboxClient::connect(&boot).await.unwrap();
    let at = std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    drop(account.receive(&client, at, false).await.unwrap());
    let kept: Vec<_> = std::fs::read_dir(&incoming)
        .unwrap()
        .map(|e| e.unwrap().path())
        .map(|p| (std::fs::read(&p).unwrap(), p))
        .collect();
    assert!(!kept.is_empty());
    assert_eq!(sync(&b).await.new_messages, 1);
    std::fs::write(&state, before).unwrap();
    for (data, path) in &kept {
        std::fs::write(path, data).unwrap();
    }
    let shown = texts(&b);
    assert_eq!(sync(&b).await.new_messages, 0);
    assert_eq!(texts(&b), shown);
    assert_eq!(std::fs::read_dir(&incoming).unwrap().count(), 0);
    say("twice");
    send(&a).await;
    assert_eq!(sync(&b).await.new_messages, 1);

    // Someone who never opened the app cannot get messages yet, and that does
    // not hold back the others.
    let carol = tempfile::tempdir().unwrap();
    let carol = create_account(carol.path().to_string_lossy().into_owned()).unwrap();
    for to in [&carol.address, &bob.address] {
        queue_text(a.clone(), to.clone(), None, "news".into()).unwrap();
    }
    send(&a).await;
    let state = |who: &str| {
        let chats = list_chats(a.clone()).unwrap();
        let chat = chats.into_iter().find(|c| c.members == [who]).unwrap();
        chat.last.unwrap().state
    };
    assert_eq!(state(&carol.address), Some(LineState::Unreachable));
    assert_eq!(state(&bob.address), Some(LineState::Sent));
}
