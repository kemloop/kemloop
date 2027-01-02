//! The public summary of the test chain that kemloop.com/scan shows (ADR 0015).
//!
//! It asks the node that keeps the chain the same questions as the app, through
//! the public bridges. Every test coin comes from the account that gives them, so
//! following the payments from that account finds the other wallets. The summary
//! holds only what is public on the chain: no peer ids, IP addresses or places.

use std::collections::{BTreeMap, HashSet, VecDeque};
use std::time::Duration;

use libp2p::PeerId;
use mailbox_node::Client;
use payments::api::{About, Answer, Entry, Question};
use payments::client::{self, Ask};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Transactions kept in the summary, the newest ones.
pub const KEPT: usize = 1000;
/// Wallets asked about each time. Anyone can make wallets, so there is a limit.
const WALLETS: usize = 500;
const WAIT: Duration = Duration::from_secs(20);

/// What the page reads. Times are Unix milliseconds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    /// The chain's id. A new chain starts a new summary.
    pub chain: String,
    /// When the chain answered.
    pub time: u64,
    /// Its last block.
    pub height: u64,
    /// Nodes that were on in the last finished reward period.
    pub nodes: u64,
    /// Newest first.
    pub transactions: Vec<Transaction>,
}

/// A transaction with payments.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaction {
    /// Its id.
    pub hash: String,
    /// When it was signed, as its author says.
    pub time: u64,
    /// The chain gave test coins.
    pub gift: bool,
    /// Whether the coins moved.
    pub ok: bool,
    /// Its payments.
    pub payments: Vec<Payment>,
}

/// One payment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Payment {
    /// The wallet that pays.
    pub from: String,
    /// The wallet that receives.
    pub to: String,
    /// Base units, as text: JavaScript numbers are not exact for large ones.
    pub amount: String,
}

/// The way to the chain that a node keeps.
#[derive(Clone)]
pub struct Link {
    client: Client,
    node: PeerId,
}

impl Link {
    /// Which node it is, without giving its peer id, which would allow to call it.
    pub fn name(&self) -> String {
        hex::encode(Sha256::digest(self.node.to_bytes()))
    }
}

impl Ask for Link {
    async fn ask(&self, question: Question) -> Result<Answer, String> {
        let question = serde_json::to_vec(&question).map_err(|e| e.to_string())?;
        let answer = tokio::time::timeout(WAIT, self.client.ask_chain(self.node, question))
            .await
            .map_err(|_| "no answer in time")?
            .map_err(|e| e.to_string())?
            .ok_or("the node does not keep the chain")?;
        serde_json::from_slice(&answer).map_err(|e| e.to_string())
    }
}

/// The nodes of the network that keep a chain now, and which one.
pub async fn chains(client: &Client) -> Result<Vec<(Link, About)>, String> {
    let nodes = client.survey().await.map_err(|e| e.to_string())?;
    let mut asked = tokio::task::JoinSet::new();
    for node in nodes {
        let link = Link {
            client: client.clone(),
            node: node.peer,
        };
        asked.spawn(async move {
            let about = client::about(&link).await.ok()?;
            Some((link, about))
        });
    }
    Ok(asked.join_all().await.into_iter().flatten().collect())
}

/// Asks the chain for its state and for the payments since `before`, the last
/// summary. `now` is in Unix seconds.
pub async fn summary(
    to: &impl Ask,
    about: About,
    before: Option<Summary>,
    now: u64,
) -> Result<Summary, String> {
    let address = about.operator.clone();
    let Answer::Rewards(rewards) = to.ask(Question::Rewards { address }).await? else {
        return Err("no rewards".into());
    };
    let before = before.filter(|s| s.chain == about.chain);
    let mut found: BTreeMap<String, Transaction> = BTreeMap::new();
    let mut wallets = VecDeque::from([about.operator.clone()]);
    for t in before.into_iter().flat_map(|s| s.transactions) {
        wallets.extend(
            t.payments
                .iter()
                .flat_map(|p| [p.from.clone(), p.to.clone()]),
        );
        found.insert(t.hash.clone(), t);
    }
    let mut asked = HashSet::new();
    while let Some(address) = wallets.pop_front() {
        if asked.len() >= WALLETS {
            break;
        }
        if !asked.insert(address.clone()) {
            continue;
        }
        let Answer::Payments(entries) = to.ask(Question::Payments { address }).await? else {
            return Err("no payments".into());
        };
        for e in entries {
            wallets.extend([e.from.clone(), e.to.clone()]);
            add(&mut found, e, &about.operator, now);
        }
    }
    let mut transactions: Vec<_> = found.into_values().collect();
    transactions.sort_by_key(|t| std::cmp::Reverse(t.time));
    transactions.truncate(KEPT);
    Ok(Summary {
        chain: about.chain,
        time: now * 1000,
        height: about.height,
        nodes: rewards.nodes,
        transactions,
    })
}

fn add(found: &mut BTreeMap<String, Transaction>, e: Entry, operator: &str, now: u64) {
    let t = found.entry(e.hash.clone()).or_insert_with(|| Transaction {
        hash: e.hash,
        time: e.at.min(now) * 1000,
        gift: e.from == operator,
        ok: e.ok,
        payments: Vec::new(),
    });
    let payment = Payment {
        from: e.from,
        to: e.to,
        amount: e.amount.to_string(),
    };
    // The same payment is in the list of both wallets.
    if !t.payments.contains(&payment) {
        t.payments.push(payment);
    }
}
