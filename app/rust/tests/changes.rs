//! A message that was sent is edited and deleted on both phones, through a
//! local mailbox node.

use kemloop_bridge::api::account::create_account;
use kemloop_bridge::api::chats::{
    chat_lines, delete_message, edit_message, list_chats, mark_read, queue_text, set_network,
    sync_chats, ChatLine, LineState, SendStep,
};
use kemloop_bridge::api::contacts::add_contact;
use mailbox_node::{Node, NodeConfig};

mod sending;
use sending::{deliver, write};

async fn call<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_change_reaches_the_other_phone() {
    let home = tempfile::tempdir().unwrap();
    let listen = vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()];
    let node = Node::start(NodeConfig::new(home.path().to_path_buf(), listen, vec![]))
        .await
        .unwrap();
    let phones: Vec<_> = (0..2).map(|_| tempfile::tempdir().unwrap()).collect();
    let a = phones[0].path().to_string_lossy().into_owned();
    let b = phones[1].path().to_string_lossy().into_owned();
    let bob = create_account(b.clone()).unwrap().address;
    let alice = create_account(a.clone()).unwrap().address;
    add_contact(b.clone(), "Alice".into(), alice).unwrap();
    let boot = node.addresses().iter().map(|a| a.to_string()).collect();
    let any = a.clone();
    call(move || set_network(any, boot, false)).await.unwrap();

    let send = |dir: &str| {
        let dir = dir.to_owned();
        call(move || assert_eq!(deliver(&dir), SendStep::Idle))
    };
    let sync = |dir: &str| {
        let dir = dir.to_owned();
        call(move || sync_chats(dir).unwrap())
    };
    let last = |dir: &str| -> ChatLine {
        let chat = list_chats(dir.into()).unwrap()[0].id.clone();
        chat_lines(dir.into(), chat).unwrap().pop().unwrap()
    };

    for phone in [&a, &b] {
        sync(phone).await;
    }
    let (from, to) = (a.clone(), bob.clone());
    let chat = call(move || write(&from, &to, "see you at 5")).await;
    assert_eq!(sync(&b).await.new_messages, 1);
    mark_read(b.clone(), chat.clone()).unwrap();
    send(&b).await;
    sync(&a).await;
    let sent = last(&a);
    assert_eq!((sent.state, sent.can_change), (Some(LineState::Read), true));
    assert!(!last(&b).can_change, "only who wrote it changes it");
    assert!(edit_message(b.clone(), chat.clone(), last(&b).seq, "no".into()).is_err());

    // It waits, leaves and is confirmed like a message, without being a new one.
    edit_message(a.clone(), chat.clone(), sent.seq, " see you at 6 ".into()).unwrap();
    let edited = last(&a);
    assert_eq!(
        (edited.text.as_str(), edited.edited),
        ("see you at 6", true)
    );
    assert_eq!(edited.state, Some(LineState::Queued));
    send(&a).await;
    assert_eq!(last(&a).state, Some(LineState::Sent));
    let s = sync(&b).await;
    assert_eq!((s.new_messages, s.changed), (0, vec![chat.clone()]));
    let got = last(&b);
    assert_eq!((got.text.as_str(), got.edited), ("see you at 6", true));
    assert_eq!(list_chats(b.clone()).unwrap()[0].unread, 0);

    // Read only once the chat was open with the new text in it.
    send(&b).await;
    sync(&a).await;
    assert_eq!(last(&a).state, Some(LineState::Delivered));
    mark_read(b.clone(), chat.clone()).unwrap();
    send(&b).await;
    sync(&a).await;
    assert_eq!(last(&a).state, Some(LineState::Read));

    // Bob does not have this one yet when Alice deletes it.
    queue_text(a.clone(), bob.clone(), None, "secret".into()).unwrap();
    send(&a).await;
    for seq in [sent.seq, last(&a).seq] {
        delete_message(a.clone(), chat.clone(), seq).unwrap();
    }
    assert!(edit_message(a.clone(), chat.clone(), sent.seq, "back".into()).is_err());
    send(&a).await;
    sync(&b).await;
    for (dir, phone) in [(&a, &phones[0]), (&b, &phones[1])] {
        let lines = chat_lines(dir.clone(), chat.clone()).unwrap();
        let gone = lines.iter().filter(|l| l.deleted && l.text.is_empty());
        assert_eq!(gone.count(), 2);
        let stored = std::fs::read_to_string(phone.path().join("history.json")).unwrap();
        assert!(!stored.contains("see you") && !stored.contains("secret"));
    }
    assert_eq!(list_chats(b.clone()).unwrap()[0].unread, 0);
}
