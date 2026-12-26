//! Two people in different homes chat with nothing but a contact link. Only one
//! of them has a computer with a node.

#[path = "../../../crates/mailbox-node/tests/common/mod.rs"]
mod common;

use std::time::Duration;

use kemloop_bridge::api::account::{contact_link, create_account};
use kemloop_bridge::api::chats::{chat_lines, send_text, set_network, start_chat, sync_chats};
use kemloop_bridge::api::contacts::add_contact;
use kemloop_bridge::api::node::{find_nodes, node_status, start_node, stop_node};
use kemloop_bridge::outside::use_bridges;

fn path(dir: &tempfile::TempDir) -> String {
    dir.path().to_string_lossy().into_owned()
}

#[test]
fn chat_between_homes_with_a_link() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let (bridges, _relay) = runtime.block_on(common::bridges());
    use_bridges(bridges);
    chat();
}

/// The same with the public bridges the app uses. It needs internet, and it
/// fails if those services stop or no longer accept this version of iroh:
/// `cargo test -p kemloop_bridge --test outside -- --ignored`.
#[test]
#[ignore = "uses public services on the internet"]
fn chat_through_the_public_bridges() {
    chat();
}

fn chat() {
    let dirs: Vec<_> = (0..4).map(|_| tempfile::tempdir().unwrap()).collect();
    let (node, ana, ben) = (path(&dirs[0]), path(&dirs[1]), path(&dirs[2]));
    let eve = path(&dirs[3]);
    create_account(ana.clone()).unwrap();
    create_account(ben.clone()).unwrap();

    // Ana's computer has a node, and she allows people from outside.
    start_node(node.clone(), true).unwrap();
    for _ in 0..100 {
        if node_status().unwrap().unwrap().outside == Some(true) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(node_status().unwrap().unwrap().outside, Some(true));
    let plain = contact_link(ana.clone(), true).unwrap();
    assert!(!plain.contains("&n="));
    assert_eq!(set_network(ana.clone(), find_nodes(), true).unwrap(), 1);
    sync_chats(ana.clone()).unwrap();
    let link = contact_link(ana.clone(), true).unwrap();
    assert!(link.contains("&n="), "{link}");
    assert_eq!(contact_link(ana.clone(), false).unwrap(), plain);

    // At home the app reaches the node through the Wi-Fi even if the way through
    // the bridge fails at once, as it does right after the node starts.
    stop_node().unwrap();
    start_node(node, true).unwrap();
    assert_eq!(set_network(ana.clone(), find_nodes(), true).unwrap(), 1);

    // Eve shares that Wi-Fi and allows going outside only after leaving.
    create_account(eve.clone()).unwrap();
    assert_eq!(set_network(eve.clone(), find_nodes(), false).unwrap(), 1);
    assert_eq!(set_network(eve, vec![], true).unwrap(), 1);

    // Ben, in another home and without a node, adds her with the link: his app
    // finds no node on his Wi-Fi, and reaches hers.
    let contact = add_contact(ben.clone(), "Ana".into(), link).unwrap();
    assert!(set_network(ben.clone(), vec![], false).is_err());
    assert_eq!(set_network(ben.clone(), vec![], true).unwrap(), 1);
    sync_chats(ben.clone()).unwrap();
    let chat = start_chat(ben.clone(), contact.address).unwrap();
    send_text(ben.clone(), chat.clone(), "hello from my home".into()).unwrap();

    // Ana is out with her phone, away from her node: it still finds it.
    assert_eq!(set_network(ana.clone(), vec![], true).unwrap(), 1);
    assert_eq!(sync_chats(ana.clone()).unwrap().new_messages, 1);
    send_text(ana, chat.clone(), "hello from the street".into()).unwrap();
    assert_eq!(sync_chats(ben.clone()).unwrap().new_messages, 1);
    let lines = chat_lines(ben, chat).unwrap();
    assert_eq!(lines.last().unwrap().text, "hello from the street");
    stop_node().unwrap();
}
