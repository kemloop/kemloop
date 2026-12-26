//! # mailbox-node
//!
//! A Kemloop mailbox node stores encrypted fragments for a limited time
//! (`spec/05-mailbox-protocol.md`):
//!
//! * [`protocol`]: the `/kemloop/mailbox/1` messages and their binary encoding;
//! * [`store`]: the persistent store (`redb`), with an expiry index;
//! * [`mailbox`]: the rules: what is accepted, served, proven and deleted;
//! * [`node`]: the libp2p node (QUIC, Kademlia, identify, ping) that serves the protocol;
//! * [`lan`]: finding nodes on the same local network without typing addresses;
//! * [`outside`]: reaching nodes in other homes, behind their routers;
//! * [`entry`]: how a device that knows no node finds the open network;
//! * [`client`]: what senders and recipients use to place, fetch and confirm packets.
//!
//! Nodes only ever see encrypted envelopes. Fragments are deleted when the
//! recipient attests collection, or when the receipt expires (72 hours by default).

#![forbid(unsafe_code)]

pub mod client;
pub mod entry;
pub mod lan;
pub mod mailbox;
pub mod net;
pub mod node;
pub mod outside;
pub mod protocol;
pub mod store;

pub use client::{Client, InboxPage, SeenNode, TakenKey};
pub use libp2p::{Multiaddr, PeerId};
pub use mailbox::{Limits, Mailbox};
pub use node::{load_or_create_key, Activity, ChainKeeper, EventSink, Node, NodeConfig, NodeEvent};
pub use outside::Bridges;
pub use protocol::{Request, Response};
