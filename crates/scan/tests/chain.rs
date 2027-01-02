//! Against a real chain, through the node that keeps it:
//! `KEMLOOPD=<path to kemloopd> cargo test -p scan`.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use mailbox_node::{Client, Node, NodeConfig};
use payments::client;
use payments::host::Host;
use payments::tx::Action;
use payments::wallet::Wallets;
use payments::UNITS;

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[tokio::test(flavor = "multi_thread")]
async fn finds_every_payment_and_keeps_the_old_ones() {
    let Some(program) = std::env::var_os("KEMLOOPD") else {
        eprintln!("skipped: KEMLOOPD is not set");
        return;
    };
    let tmp = tempfile::tempdir().unwrap();
    let host = Host::start(Path::new(&program), &tmp.path().join("chain"))
        .await
        .unwrap();
    let keeper = host.keeper();
    let listen = vec!["/ip4/127.0.0.1/udp/0/quic-v1".parse().unwrap()];
    let mut cfg = NodeConfig::new(tmp.path().join("node"), listen, vec![]);
    cfg.chain = Some(Arc::new(move |q| {
        let keeper = keeper.clone();
        Box::pin(async move { Some(keeper.answer(&q).await) })
    }));
    let node = Node::start(cfg).await.unwrap();
    let about = host.keeper().ready(Duration::from_secs(40)).await.unwrap();

    // The operator gives coins to a, a pays b, and b pays c.
    let mut wallets = Wallets::open(tmp.path()).unwrap();
    for _ in 0..3 {
        wallets.create().unwrap();
    }
    let [a, b, c] = [0, 1, 2].map(|i| wallets.list().unwrap()[i].address);
    client::test_coins(&host.keeper(), &a).await.unwrap();
    for (from, to, amount) in [(a, b, 30 * UNITS), (b, c, 5 * UNITS)] {
        let key = wallets.key(&from).unwrap();
        let action = Action::Pay { to, amount };
        client::send(&host.keeper(), &about.chain, &key, &action, now())
            .await
            .unwrap();
    }

    let client = Client::connect(node.addresses()).await.unwrap();
    let chains = scan::chains(&client).await.unwrap();
    let [(link, found)] = &chains[..] else {
        panic!("{} chains", chains.len());
    };
    assert_eq!(found.chain, about.chain);
    let first = scan::summary(link, found.clone(), None, now())
        .await
        .unwrap();
    let mut seen: Vec<_> = first
        .transactions
        .iter()
        .map(|t| {
            let p = &t.payments[0];
            assert!(t.ok && t.payments.len() == 1);
            (p.from.clone(), p.to.clone(), p.amount.clone(), t.gift)
        })
        .collect();
    seen.sort_by_key(|p| std::cmp::Reverse(p.2.len()));
    let row = |from: String, to: String, amount: u64, gift| (from, to, amount.to_string(), gift);
    assert_eq!(
        seen,
        [
            row(about.operator.clone(), a.to_string(), 100 * UNITS, true),
            row(a.to_string(), b.to_string(), 30 * UNITS, false),
            row(b.to_string(), c.to_string(), 5 * UNITS, false),
        ]
    );

    // A payment that the chain no longer lists stays; another chain's does not.
    let mut before = first.clone();
    before.transactions[0].hash = "OLD".into();
    let second = scan::summary(link, found.clone(), Some(before.clone()), now()).await;
    assert_eq!(second.unwrap().transactions.len(), 4);
    before.chain = "other".into();
    let third = scan::summary(link, found.clone(), Some(before), now()).await;
    assert_eq!(third.unwrap().transactions.len(), 3);

    // Nothing that tells which computer it is.
    let text = serde_json::to_string(&first).unwrap();
    assert!(!text.contains(&node.peer_id().to_string()) && !text.contains(&link.name()));
    host.stop().await;
}
