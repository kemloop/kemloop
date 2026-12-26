//! The test chain of this computer, for trying out payments and rewards with
//! coins that have no value (ADR 0017). Other devices reach it through this
//! computer's node.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use payments::client;
use payments::host::{Host, Keeper, Source, PROGRAM};

use crate::api::contacts::{CoreError, ErrorCode};
use crate::api::wallet::pay_error;
use crate::journal::{self, ActivityKind};
use crate::runtime::RUNTIME;

static HOST: Mutex<Option<Host>> = Mutex::new(None);

/// What the test chain of this computer is doing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestChainStatus {
    /// Its last block; 0 while it starts.
    pub height: u64,
    /// Nodes that it says the network needs.
    pub wanted: u32,
    /// The errors so far, the newest first.
    pub errors: Vec<TestChainError>,
}

/// An error of the test chain. It names no wallets, amounts or places.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestChainError {
    /// The last time it happened (Unix seconds).
    pub at: u64,
    /// Where it came from.
    pub source: TestChainSource,
    /// What happened: the chain's code and its description in English.
    pub detail: String,
    /// How many times.
    pub count: u32,
}

/// Where an error of the test chain came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestChainSource {
    /// The chain refused a transaction.
    Transaction,
    /// Test coins could not be given.
    TestCoins,
    /// The chain's program.
    Program,
}

fn failed(e: impl std::fmt::Display) -> CoreError {
    CoreError {
        code: ErrorCode::NoChain,
        detail: e.to_string(),
    }
}

fn host() -> Result<MutexGuard<'static, Option<Host>>, CoreError> {
    HOST.lock().map_err(failed)
}

/// Answers questions about this computer's chain, if it is on.
pub(crate) fn keeper() -> Option<Keeper> {
    HOST.lock().ok()?.as_ref().map(Host::keeper)
}

/// The program that keeps the chain: next to the app, or where the variable
/// `KEMLOOPD` says (for development).
fn program() -> Option<PathBuf> {
    let path = match std::env::var_os("KEMLOOPD") {
        Some(p) => p.into(),
        None => std::env::current_exe().ok()?.parent()?.join(PROGRAM),
    };
    path.is_file().then_some(path)
}

/// Whether this computer can keep a test chain.
#[flutter_rust_bridge::frb(sync)]
pub fn can_keep_chain() -> bool {
    program().is_some()
}

/// Starts this computer's test chain, which keeps its data in `dir`. The first
/// time it makes a new one. Does nothing if it is already on.
pub fn start_test_chain(dir: String) -> Result<(), CoreError> {
    let mut slot = host()?;
    if slot.is_some() {
        return Ok(());
    }
    let program = program().ok_or_else(|| failed("the chain's program is missing"))?;
    match RUNTIME.block_on(Host::start(&program, Path::new(&dir))) {
        Ok(h) => {
            *slot = Some(h);
            journal::record(ActivityKind::ChainStarted, "");
            Ok(())
        }
        Err(e) => {
            journal::record(ActivityKind::ChainFailed, &e);
            Err(failed(e))
        }
    }
}

/// Stops it. Balances and errors stay on disk for the next start.
pub fn stop_test_chain() -> Result<(), CoreError> {
    let running = host()?.take();
    if let Some(h) = running {
        RUNTIME.block_on(h.stop());
        journal::record(ActivityKind::ChainStopped, "");
    }
    Ok(())
}

/// What it is doing, or nothing if it is off.
pub fn test_chain_status() -> Result<Option<TestChainStatus>, CoreError> {
    let (keeper, errors) = match host()?.as_ref() {
        Some(h) => (h.keeper(), h.errors()),
        None => return Ok(None),
    };
    let (height, wanted) = RUNTIME.block_on(async {
        let Ok(about) = client::about(&keeper).await else {
            return (0, 0);
        };
        let wanted = match about.operator.parse() {
            Ok(a) => client::rewards(&keeper, &a).await.map_or(0, |r| r.wanted),
            Err(_) => 0,
        };
        (about.height, wanted as u32)
    });
    Ok(Some(TestChainStatus {
        height,
        wanted,
        errors: errors
            .into_iter()
            .map(|e| TestChainError {
                at: e.at,
                source: match e.source {
                    Source::Transaction => TestChainSource::Transaction,
                    Source::TestCoins => TestChainSource::TestCoins,
                    Source::Program => TestChainSource::Program,
                },
                detail: format!("{} {}", e.code, e.reason).trim().to_owned(),
                count: e.count,
            })
            .collect(),
    }))
}

/// Deletes the list of errors.
pub fn clear_test_chain_errors() -> Result<(), CoreError> {
    if let Some(h) = host()?.as_ref() {
        h.clear_errors();
    }
    Ok(())
}

/// Says how many nodes the network needs, to see how the reward changes.
pub fn set_wanted_nodes(wanted: u32) -> Result<(), CoreError> {
    let keeper = keeper().ok_or(CoreError::from(ErrorCode::NoChain))?;
    RUNTIME
        .block_on(keeper.set_wanted(u64::from(wanted)))
        .map_err(pay_error)
}
