//! What an app asks a node that keeps the test chain, and the answers. They
//! travel as JSON inside the `Chain` request of the mailbox protocol
//! (`spec/05-mailbox-protocol.md` §11).

use serde::{Deserialize, Serialize};

use crate::tx::AccountState;

/// Largest question accepted.
pub const MAX_QUESTION: usize = 32 * 1024;

/// A question. Everything asked here is public on the chain.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Question {
    /// Which chain is it?
    About,
    /// What does a wallet have?
    Wallet {
        /// Its address.
        address: String,
    },
    /// The last payments of a wallet.
    Payments {
        /// Its address.
        address: String,
    },
    /// Give this wallet test coins.
    TestCoins {
        /// Its address.
        address: String,
    },
    /// Put a signed transaction on the chain, and wait until it is there.
    Submit {
        /// The transaction, in hex.
        tx: String,
    },
    /// The state of the rewards.
    Rewards {
        /// The wallet that collects.
        address: String,
    },
}

/// An answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    /// To [`Question::About`].
    About(About),
    /// To [`Question::Wallet`].
    Wallet(WalletState),
    /// To [`Question::Payments`], newest first.
    Payments(Vec<Entry>),
    /// It is on the chain (to [`Question::Submit`] and [`Question::TestCoins`]).
    Done {
        /// The transaction's id.
        hash: String,
    },
    /// To [`Question::Rewards`].
    Rewards(Rewards),
    /// The chain refused it.
    Refused {
        /// The chain's code, such as `sdk/5`.
        code: String,
        /// Its fixed description in English; may be empty.
        reason: String,
    },
    /// The chain is starting or did not answer.
    NotNow,
}

/// The chain.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    /// Its id, different for each test chain.
    pub chain: String,
    /// Its last block.
    pub height: u64,
    /// The account that gives test coins.
    pub operator: String,
}

/// What a wallet has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalletState {
    /// Base units.
    pub balance: u64,
    /// Nothing until it receives coins for the first time.
    pub account: Option<AccountState>,
}

/// A payment of a wallet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// The transaction's id.
    pub hash: String,
    /// When, Unix seconds.
    pub at: u64,
    /// Who paid.
    pub from: String,
    /// Who received.
    pub to: String,
    /// Base units.
    pub amount: u64,
    /// Whether the coins moved; the chain also keeps payments that failed.
    pub ok: bool,
}

/// The state of the rewards (PRP-0004), in base units and basis points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rewards {
    /// The current period, and its length in seconds.
    pub period: u64,
    /// Seconds.
    pub period_seconds: u64,
    /// What a node earns now for a period, before the limit of the fund.
    pub price: u64,
    /// The price at the start; `price` moves around it.
    pub start_price: u64,
    /// Nodes that the network needs.
    pub wanted: u64,
    /// Nodes that were on in the last finished period.
    pub nodes: u64,
    /// Average use of the capacity.
    pub usage: u32,
    /// What is left to pay rewards.
    pub fund: u64,
    /// What the wallet received since the start.
    pub earned: u64,
    /// The wallet already reported in this period.
    pub reported: bool,
}
