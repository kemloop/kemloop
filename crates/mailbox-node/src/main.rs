//! `kemloop-mailbox`: run a mailbox node.

use std::path::PathBuf;

use clap::Parser;
use libp2p::Multiaddr;
use mailbox_node::store::Store;
use mailbox_node::{entry, lan, load_or_create_key, Bridges, Node, NodeConfig};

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
    /// Let devices on the same local network find this node, and join other nodes there.
    #[arg(long)]
    lan: bool,
    /// Let devices and nodes outside the local network reach this node, through
    /// public bridges and without opening ports on the router.
    #[arg(long)]
    outside: bool,
    /// Offer this node to the global Kemloop network: anyone can find it and
    /// leave encrypted messages on it, and its IP address is visible to them.
    #[arg(long, requires = "outside")]
    public: bool,
    /// The name of the open network, for tests apart from the global one.
    #[arg(long, requires = "public", default_value = entry::GLOBAL)]
    network: String,
    /// Disk space for messages, in GB. A quarter more is kept for the directory.
    #[arg(long, default_value_t = 4)]
    max_gb: u64,
    /// Use this iroh relay as the bridge instead of the public ones (repeatable).
    #[arg(long, requires = "outside")]
    relay: Vec<String>,
    /// Use this pkarr relay to publish the bridge, instead of the public one.
    #[arg(long, requires = "outside")]
    directory: Option<String>,
    /// Print what the store in `--data-dir` holds, as one line of JSON, and exit.
    /// The node must not be running (the database allows one process at a time).
    #[arg(long)]
    stats: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let args = Args::parse();
    if args.stats {
        let s = Store::open(&args.data_dir.join("mailbox.redb"))?.stats()?;
        println!(
            "{{\"packets\":{},\"fragments\":{},\"bytes\":{},\"tombstones\":{}}}",
            s.packets, s.fragments, s.bytes, s.tombstones
        );
        return Ok(());
    }
    let mut cfg = NodeConfig::new(args.data_dir.clone(), args.listen, args.bootstrap);
    cfg.keypair = load_or_create_key(&args.data_dir)?;
    cfg.limits.max_fragment_bytes = args.max_gb.saturating_mul(1 << 30);
    cfg.limits.max_directory_bytes = cfg.limits.max_fragment_bytes / 4;
    cfg.lan = args.lan.then_some(lan::LAN_PORT);
    if args.outside {
        let mut bridges = Bridges {
            relays: args.relay,
            network: args.public.then_some(args.network),
            ..Bridges::default()
        };
        if let Some(d) = args.directory {
            bridges.directory = d;
        }
        cfg.outside = Some(bridges);
    }
    let node = Node::start(cfg).await?;
    for a in node.addresses() {
        println!("{a}");
    }
    shutdown_signal().await?;
    node.stop().await;
    Ok(())
}

/// Waits for Ctrl-C (SIGINT) or, on Unix, SIGTERM (sent by `kill`, Docker and systemd),
/// so the node always stops cleanly.
async fn shutdown_signal() -> std::io::Result<()> {
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
        tokio::select! {
            r = tokio::signal::ctrl_c() => r,
            _ = term.recv() => Ok(()),
        }
    }
    #[cfg(not(unix))]
    {
        tokio::signal::ctrl_c().await
    }
}
