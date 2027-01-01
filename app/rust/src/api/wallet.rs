//! Wallets for trying out payments and rewards with coins that have no value.
//!
//! A wallet has a key of its own, unrelated to the chat account (PRP-0003). The
//! app reaches the test chain through the node that keeps it.

use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use client_core::MailboxClient;
use mailbox_node::PeerId;
use payments::api::{Answer, Question, MAX_QUESTION};
use payments::client::{self, Ask, PayError};
use payments::host::Keeper;
use payments::tx::Action;
use payments::wallet::{WalletError, Wallets};
use pq_crypto::Address;

use crate::api::chats;
use crate::api::contacts::{CoreError, ErrorCode};
use crate::api::node::own_peer_id;
use crate::api::test_chain;
use crate::contacts::now;
use crate::journal::{self, ActivityKind};
use crate::runtime::RUNTIME;

/// One transaction at a time: each one names how many the wallet sent before.
static BUSY: Mutex<()> = Mutex::new(());
/// The node that kept the chain the last time.
static CHAIN_NODE: Mutex<Option<PeerId>> = Mutex::new(None);
/// A wallet's address as a link. A contact's link starts differently, so that
/// nobody pays a chat account, which has no wallet.
const LINK_PREFIX: &str = "https://kemloop.com/pay#";
/// How every address starts.
const ADDRESS_START: &str = "kem1";
/// How long to look for a node that keeps the chain.
const FIND_WAIT: Duration = Duration::from_secs(8);

/// A wallet of this device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletInfo {
    /// 1 for the first one, and so on.
    pub number: u32,
    /// Where others pay (`kem1…`).
    pub address: String,
    /// The address as a link that opens the app.
    pub link: String,
    /// It is the one in use.
    pub current: bool,
    /// It collects the rewards of this computer's node.
    pub rewards: bool,
}

/// The name the user gave to someone else's wallet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletName {
    /// The wallet's address.
    pub address: String,
    /// The name.
    pub name: String,
}

/// What a wallet has on the chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletView {
    /// In millionths of a coin.
    pub balance: u64,
    /// The last payments, the newest first.
    pub payments: Vec<WalletPayment>,
}

/// A payment that the wallet made or received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletPayment {
    /// The transaction's id.
    pub hash: String,
    /// Unix seconds.
    pub at: u64,
    /// In millionths of a coin.
    pub amount: u64,
    /// The wallet received it.
    pub incoming: bool,
    /// The other wallet.
    pub other: String,
    /// They are test coins from the chain itself.
    pub gift: bool,
    /// The coins moved; the chain also keeps payments that failed.
    pub ok: bool,
}

/// The rewards for nodes (PRP-0004), in millionths of a coin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeRewards {
    /// What a node earns now for each period.
    pub price: u64,
    /// What it earned when the chain started.
    pub start_price: u64,
    /// Length of a period in seconds.
    pub period_seconds: u32,
    /// Nodes that the network needs.
    pub wanted: u32,
    /// Nodes that were on in the last period.
    pub nodes: u32,
    /// What the wallet that collects has received.
    pub earned: u64,
    /// The node was already counted in this period.
    pub counted: bool,
}

/// The user sees that the device failed, and the recent activity says why.
impl From<WalletError> for CoreError {
    fn from(e: WalletError) -> Self {
        journal::record(ActivityKind::AppError, e.to_string());
        Self::storage(e)
    }
}

pub(crate) fn pay_error(e: PayError) -> CoreError {
    let code = match e {
        PayError::NoAnswer(_) => ErrorCode::NoChain,
        PayError::Unconfirmed(_) => ErrorCode::Unconfirmed,
        PayError::NotEnough => ErrorCode::NotEnough,
        PayError::Refused { .. } => ErrorCode::Refused,
    };
    CoreError {
        code,
        detail: e.to_string(),
    }
}

/// The way to the chain: on this computer, or through a node.
#[derive(Clone)]
enum Link {
    Here(Keeper),
    Node(MailboxClient, PeerId),
}

impl Ask for Link {
    async fn ask(&self, question: Question) -> Result<Answer, String> {
        let (client, node) = match self {
            Self::Here(k) => return k.ask(question).await,
            Self::Node(c, n) => (c, *n),
        };
        let question = serde_json::to_vec(&question).map_err(|e| e.to_string())?;
        debug_assert!(question.len() <= MAX_QUESTION);
        let answer = client.ask_chain(node, question).await;
        let answer = answer
            .map_err(|e| e.to_string())?
            .ok_or("the node does not keep the chain")?;
        serde_json::from_slice(&answer).map_err(|e| e.to_string())
    }
}

/// Finds the chain these wallets are used on, and its id. The first time, the
/// one that answers.
fn find_chain(dir: &Path) -> Result<(Link, String), CoreError> {
    let wanted = Wallets::open(dir)?.chain().map(str::to_owned);
    let mut other = false;
    let mut good = |link: Link, chain: String| -> Option<(Link, String)> {
        if wanted.as_ref().is_none_or(|w| *w == chain) {
            return Some((link, chain));
        }
        other = true;
        None
    };
    let mut found = None;
    if let Some(k) = test_chain::keeper() {
        let about = RUNTIME.block_on(k.ready(FIND_WAIT)).map_err(pay_error)?;
        found = good(Link::Here(k), about.chain);
    } else {
        let client = chats::client()?;
        let known = *CHAIN_NODE.lock().map_err(CoreError::storage)?;
        if let Some(node) = known {
            found = RUNTIME
                .block_on(look(&client, vec![node]))
                .into_iter()
                .find_map(|(l, c)| good(l, c));
        }
        if found.is_none() {
            let nodes = RUNTIME.block_on(client.survey()).map_err(|e| CoreError {
                code: ErrorCode::Network,
                detail: e.to_string(),
            })?;
            let nodes = nodes.into_iter().map(|n| n.peer).collect();
            found = RUNTIME
                .block_on(look(&client, nodes))
                .into_iter()
                .find_map(|(l, c)| good(l, c));
        }
        *CHAIN_NODE.lock().map_err(CoreError::storage)? = match &found {
            Some((Link::Node(_, n), _)) => Some(*n),
            _ => None,
        };
    }
    let Some((link, chain)) = found else {
        let code = if other {
            ErrorCode::OtherChain
        } else {
            ErrorCode::NoChain
        };
        return Err(code.into());
    };
    if wanted.is_none() {
        Wallets::open(dir)?.set_chain(Some(chain.clone()))?;
    }
    Ok((link, chain))
}

/// Asks these nodes at once which chain they keep.
async fn look(client: &MailboxClient, nodes: Vec<PeerId>) -> Vec<(Link, String)> {
    let mut asked = tokio::task::JoinSet::new();
    for node in nodes {
        let link = Link::Node(client.clone(), node);
        asked.spawn(async move {
            let about = tokio::time::timeout(FIND_WAIT, client::about(&link)).await;
            Some((link, about.ok()?.ok()?.chain))
        });
    }
    asked.join_all().await.into_iter().flatten().collect()
}

fn parse(address: &str) -> Result<Address, CoreError> {
    let address = address.trim();
    address
        .strip_prefix(LINK_PREFIX)
        .unwrap_or(address)
        .parse()
        .map_err(|_| ErrorCode::InvalidWallet.into())
}

/// The addresses in a text, such as a message or a QR code, each one once. The
/// checksum has to be right. A contact's link holds a chat account, which has no
/// wallet, so it does not count.
#[flutter_rust_bridge::frb(sync)]
pub fn wallets_in(text: String) -> Vec<String> {
    let mut found = Vec::new();
    for (start, _) in text.match_indices(ADDRESS_START) {
        let before = &text[..start];
        let alone = !before.ends_with(|c: char| c.is_alphanumeric() || "#=/&".contains(c));
        let rest = &text[start..];
        let end = rest.find(|c: char| !c.is_alphanumeric());
        let address = &rest[..end.unwrap_or(rest.len())];
        if (alone || before.ends_with(LINK_PREFIX))
            && address.parse::<Address>().is_ok()
            && !found.iter().any(|f| f == address)
        {
            found.push(address.to_owned());
        }
    }
    found
}

/// The names the user gave to other people's wallets.
pub fn wallet_names(dir: String) -> Result<Vec<WalletName>, CoreError> {
    let wallets = Wallets::open(Path::new(&dir))?;
    let names = wallets.names().iter();
    Ok(names
        .map(|(address, name)| WalletName {
            address: address.clone(),
            name: name.clone(),
        })
        .collect())
}

/// Names someone else's wallet, only on this device; an empty name takes it away.
pub fn name_wallet(dir: String, address: String, name: String) -> Result<(), CoreError> {
    let address = parse(&address)?;
    let _busy = BUSY.lock().map_err(CoreError::storage)?;
    Ok(Wallets::open(Path::new(&dir))?.set_name(&address, &name)?)
}

/// The address of the wallet in use.
fn current(wallets: &Wallets) -> Result<Address, CoreError> {
    let list = wallets.list()?;
    let w = list.iter().find(|w| w.current);
    w.map(|w| w.address)
        .ok_or_else(|| CoreError::storage("no wallet"))
}

/// The wallets of this device, oldest first.
pub fn list_wallets(dir: String) -> Result<Vec<WalletInfo>, CoreError> {
    let list = Wallets::open(Path::new(&dir))?.list()?;
    Ok(list
        .into_iter()
        .map(|w| WalletInfo {
            number: w.number,
            address: w.address.to_string(),
            link: format!("{LINK_PREFIX}{}", w.address),
            current: w.current,
            rewards: w.rewards,
        })
        .collect())
}

/// Makes a wallet and starts using it. It is made on this device and nobody is told.
pub fn create_wallet(dir: String) -> Result<(), CoreError> {
    let _busy = BUSY.lock().map_err(CoreError::storage)?;
    Ok(Wallets::open(Path::new(&dir))?.create()?)
}

/// Starts using another wallet.
pub fn choose_wallet(dir: String, number: u32) -> Result<(), CoreError> {
    let _busy = BUSY.lock().map_err(CoreError::storage)?;
    Ok(Wallets::open(Path::new(&dir))?.choose(number)?)
}

/// Chooses the wallet that collects the rewards of this computer's node; nothing
/// for no rewards.
pub fn collect_rewards(dir: String, number: Option<u32>) -> Result<(), CoreError> {
    let _busy = BUSY.lock().map_err(CoreError::storage)?;
    Ok(Wallets::open(Path::new(&dir))?.set_rewards(number)?)
}

/// Uses these wallets on the test chain that answers now. What they had on the
/// earlier one stays there.
pub fn use_new_chain(dir: String) -> Result<(), CoreError> {
    let _busy = BUSY.lock().map_err(CoreError::storage)?;
    Ok(Wallets::open(Path::new(&dir))?.set_chain(None)?)
}

/// What the wallet in use has, and its last payments.
pub fn wallet_view(dir: String) -> Result<WalletView, CoreError> {
    let dir = Path::new(&dir);
    let me = current(&Wallets::open(dir)?)?;
    let (link, _) = find_chain(dir)?;
    RUNTIME.block_on(async {
        let about = client::about(&link).await.map_err(pay_error)?;
        let state = client::wallet(&link, &me).await.map_err(pay_error)?;
        let me = me.to_string();
        let address = me.clone();
        let payments = match link.ask(Question::Payments { address }).await {
            Ok(Answer::Payments(list)) => list,
            other => return Err(pay_error(PayError::NoAnswer(format!("{other:?}")))),
        };
        Ok(WalletView {
            balance: state.balance,
            payments: payments
                .into_iter()
                .map(|p| WalletPayment {
                    incoming: p.to == me,
                    gift: p.from == about.operator,
                    other: if p.to == me { p.from } else { p.to },
                    hash: p.hash,
                    at: p.at,
                    amount: p.amount,
                    ok: p.ok,
                })
                .collect(),
        })
    })
}

/// Puts a failure in the activity log. What the user can correct is not one.
fn log<T>(result: &Result<T, CoreError>, failed: ActivityKind) {
    if let Err(e) = result {
        if !matches!(e.code, ErrorCode::InvalidWallet | ErrorCode::NotEnough) {
            journal::record(failed, format!("{:?}: {}", e.code, e.detail));
        }
    }
}

/// Pays from the wallet in use, and waits until the chain has the payment.
/// `amount` is in millionths of a coin.
pub fn pay(dir: String, to: String, amount: u64) -> Result<(), CoreError> {
    let result = send_payment(Path::new(&dir), &to, amount);
    if result.is_ok() {
        journal::record(ActivityKind::PaymentSent, "");
    }
    log(&result, ActivityKind::PaymentFailed);
    result
}

fn send_payment(dir: &Path, to: &str, amount: u64) -> Result<(), CoreError> {
    let to = parse(to)?;
    let _busy = BUSY.lock().map_err(CoreError::storage)?;
    let wallets = Wallets::open(dir)?;
    let me = current(&wallets)?;
    if to == me {
        return Err(ErrorCode::InvalidWallet.into());
    }
    if amount == 0 {
        return Err(ErrorCode::NotEnough.into());
    }
    let key = wallets.key(&me)?;
    let (link, chain) = find_chain(dir)?;
    let action = Action::Pay { to, amount };
    RUNTIME
        .block_on(client::send(&link, &chain, &key, &action, now()))
        .map(drop)
        .map_err(pay_error)
}

/// Asks the test chain for coins for the wallet in use.
pub fn get_test_coins(dir: String) -> Result<(), CoreError> {
    let dir = Path::new(&dir);
    let ask = || {
        let _busy = BUSY.lock().map_err(CoreError::storage)?;
        let me = current(&Wallets::open(dir)?)?;
        let (link, _) = find_chain(dir)?;
        RUNTIME
            .block_on(client::test_coins(&link, &me))
            .map(drop)
            .map_err(pay_error)
    };
    let result = ask();
    log(&result, ActivityKind::PaymentFailed);
    result
}

/// The rewards for nodes. If a wallet collects them and this computer's node is
/// on, it also reports the node for the current period.
pub fn node_rewards(dir: String) -> Result<NodeRewards, CoreError> {
    let dir = Path::new(&dir);
    let wallets = Wallets::open(dir)?;
    let collects = wallets.list()?.into_iter().find(|w| w.rewards);
    let report = collects.is_some() && own_peer_id()?.is_some();
    let (link, chain) = find_chain(dir)?;
    let r = match collects {
        Some(w) if report => {
            let _busy = BUSY.lock().map_err(CoreError::storage)?;
            let key = wallets.key(&w.address)?;
            let result = RUNTIME
                .block_on(client::report(&link, &chain, &key, now()))
                .map_err(pay_error);
            log(&result, ActivityKind::RewardFailed);
            result?
        }
        // Without a wallet, anyone's address gives the general numbers.
        w => {
            let address = match w {
                Some(w) => w.address,
                None => RUNTIME
                    .block_on(client::about(&link))
                    .map_err(pay_error)?
                    .operator
                    .parse()
                    .map_err(CoreError::storage)?,
            };
            RUNTIME
                .block_on(client::rewards(&link, &address))
                .map_err(pay_error)?
        }
    };
    Ok(NodeRewards {
        price: r.price,
        start_price: r.start_price,
        period_seconds: r.period_seconds as u32,
        wanted: r.wanted as u32,
        nodes: r.nodes as u32,
        earned: r.earned,
        counted: r.reported,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_wallets_in_a_text() {
        let a = Address([1; 20]).to_string();
        let b = Address([2; 20]).to_string();
        let found = |text: &str| wallets_in(text.to_owned());
        assert_eq!(found(&a), [a.as_str()]);
        assert_eq!(found(&format!("Págame a {a}, ¡gracias!")), [a.as_str()]);
        assert_eq!(found(&format!("{a}\n{b} {a}")), [a.as_str(), b.as_str()]);
        assert_eq!(found(&format!("{LINK_PREFIX}{a}")), [a.as_str()]);
        for no in [
            format!("https://kemloop.com/add#{a}"),
            format!("x{a}"),
            format!("{a}q"),
            a.replacen('q', "p", 1),
            "kem1 kem1ñ".into(),
            String::new(),
        ] {
            assert!(found(&no).is_empty(), "{no}");
        }
    }
}
