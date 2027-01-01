//! A phone is lost and its account goes on in another one, which opens a backup:
//! the contact's chat continues, and what they wrote meanwhile arrives.

use kemloop_bridge::api::account::create_account;
use kemloop_bridge::api::backup::{make_backup, restore_account};
use kemloop_bridge::api::chats::{
    chat_lines, list_chats, queue_text, send_next, set_network, sync_chats, LineKind, LineState,
    SendStep,
};
use kemloop_bridge::api::contacts::add_contact;
use kemloop_bridge::background::check;
use mailbox_node::{Node, NodeConfig};

mod sending;
use sending::{deliver, write};

const PASSWORD: &str = "a long password";

/// Runs blocking bridge calls outside the test's async runtime.
async fn call<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.unwrap()
}

/// The texts of a phone's only chat with `who`, and how far each got.
fn texts(dir: &str, who: &str) -> Vec<(String, Option<LineState>)> {
    let chats = list_chats(dir.into()).unwrap();
    let with: Vec<_> = chats.iter().filter(|c| c.members == [who]).collect();
    assert_eq!(with.len(), 1, "one chat with each person");
    let lines = chat_lines(dir.into(), with[0].id.clone()).unwrap();
    let texts = lines.into_iter().filter(|l| l.kind == LineKind::Text);
    texts.map(|l| (l.text, l.state)).collect()
}

fn exchange(dirs: &[&str]) {
    for _ in 0..2 {
        for d in dirs {
            sync_chats((*d).into()).unwrap();
            assert_eq!(deliver(d), SendStep::Idle);
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_account_goes_on_in_another_phone() {
    let root = tempfile::tempdir().unwrap();
    let mut nodes: Vec<Node> = Vec::new();
    for i in 0..2 {
        let boot = nodes.first().map(|n| n.addresses().to_vec());
        let dir = root.path().join(format!("node{i}"));
        std::fs::create_dir(&dir).unwrap();
        let listen = vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()];
        let cfg = NodeConfig::new(dir, listen, boot.unwrap_or_default());
        nodes.push(Node::start(cfg).await.unwrap());
    }
    let boot: Vec<String> = nodes[0].addresses().iter().map(|a| a.to_string()).collect();
    let at = move |name: &str| root.path().join(name).to_string_lossy().into_owned();

    call(move || {
        let (a, b, new, wallets) = (at("alice"), at("bob"), at("bob-new"), at("wallets"));
        let alice = create_account(a.clone()).unwrap().address;
        let bob = create_account(b.clone()).unwrap().address;
        set_network(a.clone(), boot, false).unwrap();
        for d in [&a, &b] {
            sync_chats(d.clone()).unwrap();
        }
        add_contact(a.clone(), "Bob".into(), bob.clone()).unwrap();
        add_contact(b.clone(), "Alice".into(), alice.clone()).unwrap();
        let chat = write(&a, &bob, "hello");
        exchange(&[&b, &a]);
        write(&b, &alice, "hi Alice");
        exchange(&[&a, &b]);
        let delivered = |t: &str| (t.to_owned(), Some(LineState::Delivered));
        let read = |t: &str| (t.to_owned(), Some(LineState::Read));
        let got = |t: &str| (t.to_owned(), None);
        assert_eq!(texts(&a, &bob), [read("hello"), got("hi Alice")]);

        // Bob loses the phone. What Alice writes is for keys that are lost.
        let backup = make_backup(b.clone(), wallets.clone(), PASSWORD.into(), true).unwrap();
        for text in ["are you there?", "call me"] {
            assert_eq!(write(&a, &bob, text), chat);
        }

        // On the new one he does not have to write to anybody.
        let me = restore_account(new.clone(), wallets, backup, PASSWORD.into()).unwrap();
        assert_eq!(me.address, bob);
        exchange(&[&new, &a, &new, &a]);
        assert_eq!(
            texts(&a, &bob),
            [
                read("hello"),
                got("hi Alice"),
                delivered("are you there?"),
                delivered("call me"),
            ]
        );
        assert_eq!(
            texts(&new, &alice),
            [got("are you there?"), got("call me")],
            "what was written meanwhile arrives, once"
        );
        let lines = chat_lines(a.clone(), chat.clone()).unwrap();
        let renewed: Vec<_> = lines
            .iter()
            .filter(|l| l.kind == LineKind::Renewed)
            .collect();
        assert_eq!(renewed.len(), 1, "Alice is told, in the same chat");
        assert_eq!(renewed[0].from, bob);

        // And the chat goes on in both directions, without losing anything: no
        // key of the lost phone is left for Alice to take.
        // The lost phone is on, and looks for messages by itself (ADR 0019). It
        // still gets what was written for it, and nothing after that.
        let arrived = || check(&b, &[], false).unwrap().new;
        assert_eq!(arrived(), 2);
        for i in 0..12 {
            assert_eq!(write(&a, &bob, &format!("a{i}")), chat);
            assert_eq!(arrived(), 0);
        }
        write(&new, &alice, "I have a new phone");
        exchange(&[&new, &a]);
        assert!(texts(&a, &bob)
            .iter()
            .all(|(_, state)| state.is_none_or(|s| s >= LineState::Delivered)));
        assert_eq!(texts(&a, &bob).last().unwrap(), &got("I have a new phone"));
        assert_eq!(texts(&new, &alice).len(), 2 + 12 + 1);

        // Two people who write to each other for the first time at once end up
        // with one chat each, and nobody is told that someone recovered.
        let (c, d) = (at("carol"), at("dan"));
        let carol = create_account(c.clone()).unwrap().address;
        let dan = create_account(d.clone()).unwrap().address;
        for d in [&c, &d] {
            sync_chats(d.clone()).unwrap();
        }
        write(&c, &dan, "hi Dan");
        write(&d, &carol, "hi Carol");
        exchange(&[&c, &d]);
        queue_text(c.clone(), dan.clone(), None, "both?".into()).unwrap();
        while send_next(c.clone()).unwrap() != SendStep::Idle {}
        queue_text(d.clone(), carol.clone(), None, "both".into()).unwrap();
        exchange(&[&d, &c]);
        for (dir, who) in [(&c, &dan), (&d, &carol)] {
            let mut all: Vec<_> = texts(dir, who).into_iter().map(|(t, _)| t).collect();
            all.sort();
            assert_eq!(all, ["both", "both?", "hi Carol", "hi Dan"]);
            let id = list_chats(dir.clone()).unwrap()[0].id.clone();
            let lines = chat_lines(dir.clone(), id).unwrap();
            assert!(lines.iter().all(|l| l.kind != LineKind::Renewed));
        }
    })
    .await;
}
