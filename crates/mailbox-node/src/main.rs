//! `kemloop-mailbox`: run a mailbox node.

use std::path::PathBuf;

use clap::Parser;
use libp2p::{identity, Multiaddr};
use mailbox_node::{Node, NodeConfig};

/// Kemloop mailbox node: stores encrypted fragments for up to 72 hours.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Data directory (database and node key).
    #[arg(long, default_value = "./kemloop-mailbox")]
    data_dir: PathBuf,
    /// Listen address (repeatable).
    #[arg(long, default_value = "/ip4/0.0.0.0/udp/4100/quic-v1")]
    listen: Vec<Multiaddr>,
    /// Bootstrap node, `/…/p2p/<peer id>` (repeatable).
    #[arg(long)]
    bootstrap: Vec<Multiaddr>,
}

fn load_or_create_key(dir: &std::path::Path) -> std::io::Result<identity::Keypair> {
    let path = dir.join("node.key");
    if let Ok(bytes) = std::fs::read(&path) {
        return identity::Keypair::from_protobuf_encoding(&bytes)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e));
    }
    let key = identity::Keypair::generate_ed25519();
    let bytes = key
        .to_protobuf_encoding()
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    std::fs::create_dir_all(dir)?;
    std::fs::write(&path, bytes)?;
    Ok(key)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let args = Args::parse();
    let mut cfg = NodeConfig::new(args.data_dir.clone(), args.listen, args.bootstrap);
    cfg.keypair = load_or_create_key(&args.data_dir)?;
    let node = Node::start(cfg).await?;
    for a in node.addresses() {
        println!("{a}");
    }
    tokio::signal::ctrl_c().await?;
    node.stop().await;
    Ok(())
}
