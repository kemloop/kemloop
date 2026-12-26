//! Against the real chain: `KEMLOOPD=<path to kemloopd> cargo test -p payments`.
//! Without that variable there is nothing to run it with, and the test says so.

use std::path::PathBuf;
use std::time::Duration;

use payments::api::{Answer, Question};
use payments::client::{self, Ask, PayError};
use payments::host::{Host, Source};
use payments::tx::Action;
use payments::wallet::Wallets;
use payments::{GIFT, UNITS};

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

#[tokio::test(flavor = "multi_thread")]
async fn pay_and_collect_rewards() {
    let Some(program) = std::env::var_os("KEMLOOPD").map(PathBuf::from) else {
        eprintln!("skipped: KEMLOOPD is not set");
        return;
    };
    let tmp = tempfile::tempdir().unwrap();
    let (dir, home) = (tmp.path(), tmp.path().join("chain"));
    let init = ["--reward-period", "8s"];
    let host = Host::start_with(&program, &home, &init).await.unwrap();
    let chain = host.keeper();
    let about = chain.ready(Duration::from_secs(40)).await.unwrap();
    assert!(about.chain.starts_with("kemloop-test-"));

    let mut wallets = Wallets::open(dir).unwrap();
    wallets.create().unwrap();
    wallets.create().unwrap();
    let list = wallets.list().unwrap();
    let (a, b) = (list[0].address, list[1].address);
    let key = wallets.key(&a).unwrap();

    // A new wallet has nothing and cannot pay.
    let pay = |amount| Action::Pay { to: b, amount };
    assert_eq!(
        client::send(&chain, &about.chain, &key, &pay(1), now()).await,
        Err(PayError::NotEnough)
    );
    client::test_coins(&chain, &a).await.unwrap();
    assert!(matches!(
        client::test_coins(&chain, &a).await,
        Err(PayError::Refused { .. })
    ));
    let hash = client::send(&chain, &about.chain, &key, &pay(30 * UNITS), now())
        .await
        .unwrap();
    assert_eq!(
        client::wallet(&chain, &a).await.unwrap().balance,
        GIFT - 30 * UNITS
    );
    assert_eq!(
        client::wallet(&chain, &b).await.unwrap().balance,
        30 * UNITS
    );

    let address = a.to_string();
    let Answer::Payments(entries) = chain.ask(Question::Payments { address }).await.unwrap() else {
        panic!("no payments");
    };
    assert_eq!(entries.len(), 2, "{entries:?}");
    assert_eq!(
        (entries[0].hash.as_str(), entries[0].amount),
        (hash.as_str(), 30 * UNITS)
    );
    assert_eq!(entries[1].from, about.operator);
    assert!(entries.iter().all(|e| e.ok && e.at.abs_diff(now()) < 120));

    // The chain refuses what this app would not send, and the error is listed.
    let state = client::wallet(&chain, &a).await.unwrap();
    let tx = payments::tx::sign(
        &key,
        &about.chain,
        state.account.unwrap(),
        &pay(GIFT),
        now(),
    );
    let tx = hex::encode(tx.unwrap());
    let answer = chain.ask(Question::Submit { tx }).await.unwrap();
    let Answer::Refused { code, reason } = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(
        (code.as_str(), reason.as_str()),
        ("sdk/5", "insufficient funds")
    );
    let error = &host.errors()[0];
    assert_eq!(
        (error.source, error.code.as_str(), error.count),
        (Source::Transaction, "sdk/5", 1)
    );

    // More nodes are wanted, a node reports, and its wallet is paid.
    chain.set_wanted(5).await.unwrap();
    let before = client::wallet(&chain, &a).await.unwrap().balance;
    // A period can end between asking for it and reporting; the next try is for the new one.
    let mut state = client::report(&chain, &about.chain, &key, now()).await;
    if state.is_err() {
        state = client::report(&chain, &about.chain, &key, now()).await;
    }
    assert!(state.unwrap().reported);
    let mut paid = 0;
    for _ in 0..40 {
        paid = client::rewards(&chain, &a).await.unwrap().earned;
        if paid > 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    let r = client::rewards(&chain, &a).await.unwrap();
    assert!(
        paid > 0 && r.wanted == 5 && r.price > r.start_price,
        "{r:?}"
    );
    assert_eq!(
        client::wallet(&chain, &a).await.unwrap().balance,
        before + paid
    );

    // The chain goes on where it was after the app closes.
    drop(host);
    tokio::time::sleep(Duration::from_secs(8)).await;
    let host = Host::start(&program, &home).await.unwrap();
    let again = host.keeper().ready(Duration::from_secs(40)).await.unwrap();
    assert_eq!(again.chain, about.chain);
    assert!(again.height >= about.height);
    let b_now = client::wallet(&host.keeper(), &b).await.unwrap();
    assert_eq!(b_now.balance, 30 * UNITS);
    assert!(!host.errors().is_empty(), "the list is kept");
}
