//! The other side of `scripts/check-android-notifications.sh`: a node, an
//! account for the phone to use, and someone who writes to it.
//!
//! It makes the phone's account in the folder given, prints the address at which
//! an Android emulator reaches the node, and then sends each line it reads,
//! answering `sent`.

use std::io::BufRead;

use kemloop_bridge::api::account::create_account;
use kemloop_bridge::api::chats::{queue_text, send_next, set_network, sync_chats, SendStep};
use kemloop_bridge::api::node::{find_nodes, start_node};

fn main() {
    // The main thread of Windows has 1 MiB, too little for these keys in a
    // debug build.
    let other_side = std::thread::Builder::new()
        .stack_size(16 << 20)
        .spawn(|| run().expect("the other side"))
        .expect("a thread");
    if other_side.join().is_err() {
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let phone = std::env::args()
        .nth(1)
        .ok_or("usage: phone_peer ACCOUNT_DIR")?;
    let (node, ana) = (format!("{phone}-node"), format!("{phone}-peer"));
    let fail = |e: kemloop_bridge::api::contacts::CoreError| format!("{e:?}");
    start_node(node, false).map_err(fail)?;
    let found = find_nodes();
    set_network(ana.clone(), found.clone(), false).map_err(fail)?;
    create_account(ana.clone()).map_err(fail)?;
    let address = create_account(phone.clone()).map_err(fail)?.address;
    // Publishes the keys with which others can write to it.
    sync_chats(phone).map_err(fail)?;
    let (_, rest) = found[0].split_once("/udp/").ok_or("no UDP address")?;
    println!("/ip4/10.0.2.2/udp/{rest}");
    for line in std::io::stdin().lock().lines() {
        queue_text(ana.clone(), address.clone(), None, line?).map_err(fail)?;
        while send_next(ana.clone()).map_err(fail)? != SendStep::Idle {}
        println!("sent");
    }
    Ok(())
}
