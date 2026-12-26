//! Wallets, payments and node rewards on the Kemloop test chain
//! (`chain/`, ADR 0017). The coins have no value.
//!
//! - [`wallet`]: wallets have keys of their own, unrelated to the chat account.
//! - [`tx`]: builds, signs and reads the chain's transactions.
//! - [`api`]: what an app asks a node that keeps the chain, and its answers.
//! - [`client`]: pays and reports through that node.
//! - [`host`]: runs the chain on this computer and answers those questions.

pub mod api;
pub mod client;
pub mod host;
mod rpc;
pub mod tx;
pub mod wallet;
mod wire;

/// Base unit of the coin.
pub const DENOM: &str = "utkem";
/// Base units in one TKEM.
pub const UNITS: u64 = 1_000_000;
/// Test coins given at a time, in base units.
pub const GIFT: u64 = 100 * UNITS;
