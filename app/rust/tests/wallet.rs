//! Wallets reach the test chain through the node that keeps it, as a phone does.
//! Needs the chain's program: `KEMLOOPD=<path to kemloopd> cargo test -p kemloop_bridge`.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use kemloop_bridge::api::activity::{list_activity, ActivityKind};
use kemloop_bridge::api::chats::set_network;
use kemloop_bridge::api::contacts::ErrorCode;
use kemloop_bridge::api::node::{start_node, stop_node};
use kemloop_bridge::api::test_chain;
use kemloop_bridge::api::wallet::{
    choose_wallet, collect_rewards, create_wallet, get_test_coins, list_wallets, name_wallet,
    node_rewards, pay, use_new_chain, wallet_names, wallet_view,
};
use mailbox_node::{Node, NodeConfig};
use payments::host::Host;

const COIN: u64 = payments::UNITS;

/// The app gives folders that do not exist yet, and the chain may be far away.
#[test]
fn the_first_wallet_of_a_new_installation() {
    let root = tempfile::tempdir().unwrap();
    let d = root.path().join("wallets").to_string_lossy().into_owned();
    assert!(list_wallets(d.clone()).unwrap().is_empty());
    create_wallet(d.clone()).unwrap();
    let first = &list_wallets(d.clone()).unwrap()[0];
    assert!(first.current);

    name_wallet(d.clone(), first.link.clone(), "Ana".into()).unwrap();
    let names = wallet_names(d.clone()).unwrap();
    assert_eq!(
        (&names[0].address, &*names[0].name),
        (&first.address, "Ana")
    );
    let wrong = name_wallet(d, "kem1nope".into(), "Ana".into()).unwrap_err();
    assert_eq!(wrong.code, ErrorCode::InvalidWallet);

    // A failure says why in the recent activity.
    let file = root.path().join("file");
    std::fs::write(&file, "").unwrap();
    let inside = file.join("wallets").to_string_lossy().into_owned();
    assert_eq!(create_wallet(inside).unwrap_err().code, ErrorCode::Storage);
    let logged = list_activity();
    assert!(logged.iter().any(|a| a.kind == ActivityKind::AppError));
}

#[test]
fn pay_through_the_node_that_keeps_the_chain() {
    let Some(program) = std::env::var_os("KEMLOOPD") else {
        eprintln!("skipped: KEMLOOPD is not set");
        return;
    };
    let dirs: Vec<_> = (0..4).map(|_| tempfile::tempdir().unwrap()).collect();
    let d = dirs[0].path().to_string_lossy().into_owned();
    let own = dirs[1].path().to_string_lossy().into_owned();

    // Another computer: its node and its chain.
    let rt = tokio::runtime::Runtime::new().unwrap();
    let init = ["--reward-period", "10s"];
    let host = Host::start_with(Path::new(&program), dirs[2].path(), &init);
    let host = rt.block_on(host).unwrap();
    let keeper = host.keeper();
    let listen = vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()];
    let mut cfg = NodeConfig::new(dirs[3].path().into(), listen, vec![]);
    cfg.chain = Some(Arc::new(move |q| {
        let keeper = keeper.clone();
        Box::pin(async move { Some(keeper.answer(&q).await) })
    }));
    let node = rt.block_on(Node::start(cfg)).unwrap();
    rt.block_on(host.keeper().ready(Duration::from_secs(40)))
        .unwrap();

    create_wallet(d.clone()).unwrap();
    assert_eq!(
        wallet_view(d.clone()).unwrap_err().code,
        ErrorCode::NoNetwork
    );
    set_network(d.clone(), vec![node.addresses()[0].to_string()], false).unwrap();
    assert_eq!(wallet_view(d.clone()).unwrap().balance, 0);
    get_test_coins(d.clone()).unwrap();
    create_wallet(d.clone()).unwrap();
    let wallets = list_wallets(d.clone()).unwrap();
    let (first, second) = (&wallets[0], &wallets[1]);
    assert!(second.current);

    choose_wallet(d.clone(), 1).unwrap();
    let error = |to: &str, amount| pay(d.clone(), to.into(), amount).unwrap_err().code;
    assert_eq!(error("kem1nope", 1), ErrorCode::InvalidWallet);
    assert_eq!(error(&first.address, 1), ErrorCode::InvalidWallet);
    assert_eq!(error(&second.address, 101 * COIN), ErrorCode::NotEnough);
    let contact = second.link.replace("/pay#", "/add#");
    assert_eq!(error(&contact, 1), ErrorCode::InvalidWallet);
    pay(d.clone(), second.link.clone(), 40 * COIN).unwrap();
    let view = wallet_view(d.clone()).unwrap();
    assert_eq!(view.balance, 60 * COIN);
    assert!(!view.payments[0].incoming && view.payments[0].other == second.address);
    assert!(view.payments[1].incoming && view.payments[1].gift);
    choose_wallet(d.clone(), 2).unwrap();
    assert_eq!(wallet_view(d.clone()).unwrap().balance, 40 * COIN);

    // Rewards only while this computer's own node is on.
    collect_rewards(d.clone(), Some(1)).unwrap();
    assert!(!node_rewards(d.clone()).unwrap().counted);
    start_node(own, false).unwrap();
    let mut earned = 0;
    for _ in 0..40 {
        // A period can end while it reports; the next try is for the new one.
        earned = node_rewards(d.clone()).map_or(0, |r| r.earned);
        if earned > 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(700));
    }
    assert!(earned > 0);
    stop_node().unwrap();

    // The chain goes away and a different one takes its place.
    rt.block_on(host.stop());
    assert_eq!(wallet_view(d.clone()).unwrap_err().code, ErrorCode::NoChain);
    let mine = dirs[1].path().join("chain").to_string_lossy().into_owned();
    assert!(test_chain::can_keep_chain());
    test_chain::start_test_chain(mine).unwrap();
    assert!(test_chain::test_chain_status().unwrap().is_some());
    let mut code = wallet_view(d.clone()).unwrap_err().code;
    for _ in 0..4 {
        if code != ErrorCode::NoChain {
            break;
        }
        code = wallet_view(d.clone()).unwrap_err().code;
    }
    assert_eq!(code, ErrorCode::OtherChain);
    use_new_chain(d.clone()).unwrap();
    // A chain that just started says which one it is a little before it knows balances.
    let mut view = wallet_view(d.clone());
    for _ in 0..20 {
        if !matches!(&view, Err(e) if e.code == ErrorCode::NoChain) {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
        view = wallet_view(d.clone());
    }
    assert_eq!(view.unwrap().balance, 0);
    test_chain::set_wanted_nodes(9).unwrap();
    let status = test_chain::test_chain_status().unwrap().unwrap();
    assert!(status.height > 0 && status.wanted == 9);
    test_chain::stop_test_chain().unwrap();
    assert_eq!(test_chain::test_chain_status().unwrap(), None);
}
