//! Nothing from someone blocked appears, they are not told, and the block goes
//! with the account to another phone (ADR 0021).

use kemloop_bridge::api::account::create_account;
use kemloop_bridge::api::backup::{make_backup, restore_account};
use kemloop_bridge::api::chats::{
    chat_lines, list_chats, mark_read, queue_text, set_network, sync_chats, ChatSummary, LineKind,
    LineState, SendStep,
};
use kemloop_bridge::api::contacts::{
    add_contact, block_person, list_blocked, unblock_person, ErrorCode,
};
use mailbox_node::{Node, NodeConfig};

mod sending;
use sending::{deliver, write};

const PASSWORD: &str = "a long password";

/// Runs blocking bridge calls outside the test's async runtime.
async fn call<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.unwrap()
}

/// A phone's only chat with `who`.
fn chat(dir: &str, who: &str) -> ChatSummary {
    let chats = list_chats(dir.into()).unwrap();
    let mut with = chats.into_iter().filter(|c| c.members == [who]);
    let chat = with.next().unwrap();
    assert!(with.next().is_none(), "one chat with each person");
    chat
}

/// Its texts, and how far each got.
fn texts(dir: &str, who: &str) -> Vec<(String, Option<LineState>)> {
    let lines = chat_lines(dir.into(), chat(dir, who).id).unwrap();
    let texts = lines.into_iter().filter(|l| l.kind == LineKind::Text);
    texts.map(|l| (l.text, l.state)).collect()
}

/// Reads and answers twice in each phone. Returns the new messages of each.
fn exchange(dirs: &[&str]) -> Vec<u32> {
    let mut new = vec![0; dirs.len()];
    for _ in 0..2 {
        for (d, new) in dirs.iter().zip(&mut new) {
            *new += sync_chats((*d).into()).unwrap().new_messages;
            assert_eq!(deliver(d), SendStep::Idle);
        }
    }
    new
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn someone_blocked_does_not_get_through() {
    let root = tempfile::tempdir().unwrap();
    let node = root.path().join("node");
    std::fs::create_dir(&node).unwrap();
    let listen = vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()];
    let node = Node::start(NodeConfig::new(node, listen, Vec::new()))
        .await
        .unwrap();
    let boot: Vec<String> = node.addresses().iter().map(|a| a.to_string()).collect();
    let at = move |name: &str| root.path().join(name).to_string_lossy().into_owned();

    call(move || {
        let (a, b, wallets) = (at("alice"), at("bob"), at("wallets"));
        let alice = create_account(a.clone()).unwrap().address;
        let bob = create_account(b.clone()).unwrap().address;
        set_network(a.clone(), boot, false).unwrap();
        for d in [&a, &b] {
            sync_chats(d.clone()).unwrap();
        }
        add_contact(a.clone(), "Bob".into(), bob.clone()).unwrap();
        add_contact(b.clone(), "Alice".into(), alice.clone()).unwrap();
        let sent = |t: &str| (t.to_owned(), Some(LineState::Sent));
        let delivered = |t: &str| (t.to_owned(), Some(LineState::Delivered));
        let got = |t: &str| (t.to_owned(), None);

        write(&a, &bob, "hello");
        assert_eq!(exchange(&[&b, &a]), [1, 0]);
        assert_eq!(chat(&b, &alice).unread, 1);

        // Bob blocks her without opening the chat, which was not read.
        block_person(b.clone(), alice.clone()).unwrap();
        let blocked = chat(&b, &alice);
        assert!(blocked.blocked && blocked.unread == 0);
        let queue = queue_text(b.clone(), alice.clone(), None, "hi".into());
        assert_eq!(queue.unwrap_err().code, ErrorCode::Blocked);
        mark_read(b.clone(), blocked.id).unwrap();
        write(&a, &bob, "are you there?");
        let read = sync_chats(b.clone()).unwrap();
        assert_eq!((read.new_messages, read.changed), (0, vec![]));
        assert_eq!(exchange(&[&b, &a]), [0, 0]);
        assert_eq!(texts(&b, &alice), [got("hello")]);
        assert_eq!(
            texts(&a, &bob),
            [delivered("hello"), sent("are you there?")],
            "nothing tells Alice, not even that Bob read the first one"
        );

        // A recovered phone keeps the block, and does not tell her either.
        let backup = make_backup(b, wallets.clone(), PASSWORD.into(), true).unwrap();
        let b = at("bob-new");
        restore_account(b.clone(), wallets, backup, PASSWORD.into()).unwrap();
        let people = list_blocked(b.clone()).unwrap();
        assert_eq!(people.len(), 1);
        assert_eq!(people[0].address, alice);
        assert_eq!(people[0].name.as_deref(), Some("Alice"));
        assert_eq!(exchange(&[&b, &a, &b, &a]), [0; 4]);
        assert_eq!(list_chats(b.clone()).unwrap(), []);
        let lines = chat_lines(a.clone(), chat(&a, &bob).id).unwrap();
        assert!(lines.iter().all(|l| l.kind != LineKind::Renewed));

        // Carol, whom Dan blocked, recovers her account and writes: nothing
        // shows. Once he unblocks her, the same chat works in both directions.
        let (c, d, wallets) = (at("carol"), at("dan"), at("carol-wallets"));
        let carol = create_account(c.clone()).unwrap().address;
        let dan = create_account(d.clone()).unwrap().address;
        for d in [&c, &d] {
            sync_chats(d.clone()).unwrap();
        }
        write(&c, &dan, "hi Dan");
        assert_eq!(exchange(&[&d, &c]), [1, 0]);
        write(&d, &carol, "hi Carol");
        assert_eq!(exchange(&[&c, &d]), [1, 0]);
        block_person(d.clone(), carol.clone()).unwrap();
        let backup = make_backup(c, wallets.clone(), PASSWORD.into(), true).unwrap();
        let c = at("carol-new");
        restore_account(c.clone(), wallets, backup, PASSWORD.into()).unwrap();
        assert_eq!(exchange(&[&c, &d]), [0, 0]);
        write(&c, &dan, "lost");
        assert_eq!(exchange(&[&d, &c]), [0, 0]);
        unblock_person(d.clone(), carol.clone()).unwrap();
        assert!(!chat(&d, &carol).blocked);
        write(&c, &dan, "again");
        assert_eq!(exchange(&[&d, &c]), [1, 0]);
        write(&d, &carol, "welcome back");
        assert_eq!(exchange(&[&c, &d]), [1, 0]);
        let seen: Vec<String> = texts(&d, &carol).into_iter().map(|(t, _)| t).collect();
        assert_eq!(seen, ["hi Dan", "hi Carol", "again", "welcome back"]);
        let lines = chat_lines(d.clone(), chat(&d, &carol).id).unwrap();
        assert!(
            lines.iter().any(|l| l.kind == LineKind::Renewed),
            "the warning about her new device is not lost"
        );
    })
    .await;
}
