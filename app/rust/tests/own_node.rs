//! Two people chat with nothing but the app: one of them turns the computer into
//! a node, and the app finds it without anyone typing an address. One node alone
//! is enough.

use kemloop_bridge::api::account::create_account;
use kemloop_bridge::api::activity::{clear_activity, list_activity, open_activity, ActivityKind};
use kemloop_bridge::api::chats::{
    chat_lines, list_chats, queue_text, set_network, sync_chats, LineState, SendStep,
};
use kemloop_bridge::api::contacts::{add_contact, block_person, unblock_person};
use kemloop_bridge::api::node::{find_nodes, node_status, start_node, stop_node};
use kemloop_bridge::background::{check, Found};

mod sending;
use sending::{deliver, write};

fn path(dir: &tempfile::TempDir) -> String {
    dir.path().to_string_lossy().into_owned()
}

#[test]
fn chat_through_the_node_in_the_app() {
    let dirs: Vec<_> = (0..3).map(|_| tempfile::tempdir().unwrap()).collect();
    let (node, a, b) = (path(&dirs[0]), path(&dirs[1]), path(&dirs[2]));
    create_account(a.clone()).unwrap();
    let bob = create_account(b.clone()).unwrap();

    let log = dirs[0].path().join("activity.log");
    open_activity(log.to_string_lossy().into_owned());
    assert_eq!(find_nodes(), Vec::<String>::new());
    assert_eq!(node_status().unwrap(), None);
    start_node(node.clone(), false).unwrap();
    start_node(node.clone(), false).unwrap(); // already on: nothing happens
    let status = node_status().unwrap().unwrap();
    assert_eq!((status.waiting, status.delivered), (0, 0));

    let found = find_nodes();
    assert_eq!(found.len(), 1, "{found:?}");
    let began = std::time::Instant::now();
    assert_eq!(set_network(a.clone(), found.clone(), false).unwrap(), 1);
    assert!(
        began.elapsed().as_secs() < 6,
        "a lone node must not make the user wait: {:?}",
        began.elapsed()
    );

    sync_chats(a.clone()).unwrap();
    sync_chats(b.clone()).unwrap();
    let id = write(&a, &bob.address, "hello");
    let status = node_status().unwrap().unwrap();
    assert!(status.waiting >= 1 && status.stored_bytes > 0);

    // The node goes off and on again, as when the computer restarts: it is the
    // same node, and it still has the message.
    stop_node().unwrap();
    assert_eq!(node_status().unwrap(), None);
    start_node(node, false).unwrap();
    let again = find_nodes();
    assert_eq!(again.len(), 1);
    let id_of = |a: &str| a.rsplit('/').next().map(str::to_owned);
    assert_eq!(id_of(&again[0]), id_of(&found[0]));
    assert_eq!(again, found, "it keeps its address");
    set_network(a.clone(), again, false).unwrap();

    assert_eq!(sync_chats(b.clone()).unwrap().new_messages, 1);
    assert_eq!(
        chat_lines(b.clone(), id.clone())
            .unwrap()
            .last()
            .unwrap()
            .text,
        "hello"
    );
    let status = node_status().unwrap().unwrap();
    assert_eq!(status.waiting, 0, "collected messages are deleted");
    assert!(status.delivered >= 1);
    in_the_background(&a, &b, &bob.address);
    stop_node().unwrap();
    queue_text(a.clone(), bob.address.clone(), Some(id), "later".into()).unwrap();
    assert_eq!(deliver(&a), SendStep::Waiting);

    // The log tells the story, oldest last, and nothing about who or what.
    let events: Vec<_> = list_activity().into_iter().rev().collect();
    let kinds: Vec<_> = events.iter().map(|e| e.kind).collect();
    for kind in [
        ActivityKind::NoNodeFound,
        ActivityKind::NodeStarted,
        ActivityKind::Connected,
        ActivityKind::MessageStored,
        ActivityKind::MessageSent,
        ActivityKind::MessageDelivered,
        ActivityKind::MessagesReceived,
        ActivityKind::NodeStopped,
        ActivityKind::SendFailed,
    ] {
        assert!(kinds.contains(&kind), "{kind:?} missing in {kinds:?}");
    }
    assert_eq!(kinds[0], ActivityKind::NoNodeFound);
    let last = events.last().unwrap();
    assert!(last.problem && last.kind == ActivityKind::SendFailed);
    let text = std::fs::read_to_string(&log).unwrap();
    assert!(!text.contains("hello") && !text.contains(&bob.address) && !text.contains("12D3"));
    clear_activity();
    assert!(list_activity().is_empty());
}

/// With the app closed, Android asks for new messages by itself (ADR 0019).
fn in_the_background(a: &str, b: &str, bob: &str) {
    let found = |new, unread| Found { new, unread };
    // Without an account there is nothing to read, and nothing is created.
    let nobody = tempfile::tempdir().unwrap();
    assert_eq!(check(&path(&nobody), &[], false).unwrap(), Found::default());
    assert_eq!(std::fs::read_dir(nobody.path()).unwrap().count(), 0);

    // "hello" is still unread, and is not news.
    assert_eq!(check(b, &[], false).unwrap(), found(0, 1));
    let chat = write(a, bob, "are you there?");
    // There is no connection, as when Android has just started the service.
    assert!(set_network(b.to_owned(), vec![], false).is_err());
    assert_eq!(check(b, &[], false).unwrap(), found(1, 2));
    assert_eq!(check(b, &[], false).unwrap(), found(0, 2));

    // Bob has not added or written to the sender, who learns nothing.
    let state = |dir: &str| {
        let lines = chat_lines(dir.to_owned(), chat.clone()).unwrap();
        lines.last().unwrap().state
    };
    check(a, &[], false).unwrap();
    assert_eq!(state(a), Some(LineState::Sent));
    // Once he has, the message is acknowledged without opening the app.
    let ana = list_chats(b.to_owned()).unwrap()[0].members[0].clone();
    add_contact(b.to_owned(), "Ana".into(), ana).unwrap();
    assert_eq!(check(b, &[], false).unwrap(), found(0, 2));
    check(a, &[], false).unwrap();
    assert_eq!(state(a), Some(LineState::Delivered));

    // Nothing from someone blocked is announced (ADR 0021), and what was unread
    // does not count either.
    let ana = list_chats(b.to_owned()).unwrap()[0].members[0].clone();
    block_person(b.to_owned(), ana.clone()).unwrap();
    write(a, bob, "answer me");
    assert_eq!(check(b, &[], false).unwrap(), found(0, 0));
    check(a, &[], false).unwrap();
    assert_eq!(state(a), Some(LineState::Sent));
    unblock_person(b.to_owned(), ana).unwrap();
    assert_eq!(check(b, &[], false).unwrap(), found(0, 2));
}
