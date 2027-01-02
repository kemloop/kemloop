//! `scan <file>` brings the summary in `<file>` up to date, from the node whose
//! name is in `SCAN_NODE`. Anyone in the open network can keep a test chain, so
//! without that name it only lists those that it finds.
//!
//! The computer that keeps the chain may be off. That is not an error: the file
//! stays as it was.

use std::error::Error;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use mailbox_node::{Bridges, Client};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let file = std::env::args_os().nth(1).ok_or("usage: scan <file>")?;
    let file = PathBuf::from(file);
    let wanted = std::env::var("SCAN_NODE").unwrap_or_default();

    let client = Client::connect_outside(&[], &Bridges::global()).await?;
    let chains = scan::chains(&client).await?;
    for (link, about) in &chains {
        println!("{} keeps a chain at block {}", link.name(), about.height);
    }
    let Some((link, about)) = chains.into_iter().find(|(l, _)| l.name() == wanted) else {
        println!("the chain of SCAN_NODE did not answer");
        return Ok(());
    };
    let before = match std::fs::read(&file) {
        Ok(bytes) => Some(serde_json::from_slice(&bytes)?),
        Err(_) => None,
    };
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let summary = scan::summary(&link, about, before, now).await?;
    println!("{} transactions", summary.transactions.len());
    std::fs::write(&file, serde_json::to_vec(&summary)?)?;
    Ok(())
}
