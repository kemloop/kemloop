//! # client-core
//!
//! What a Kemloop client does, shared by the command-line tool and (later) the app:
//!
//! * [`Account`]: the identity key (ML-DSA-65) and one-time receive keys (ML-KEM-768),
//!   stored in a directory;
//! * [`Account::send`]: encrypt a file to a recipient's receive key, fragment it, sign
//!   the receipt and place the fragments on mailbox nodes;
//! * [`Account::collect`]: fetch and open a packet addressed to this account, delete the
//!   receive key (forward secrecy), sign a `collected` attestation and confirm it to the nodes.
//!
//! In phase 1 the receipt travels from sender to recipient out of band (a file);
//! from phase 1's chain work on it is published through `x/attestations`.

#![forbid(unsafe_code)]

mod account;

pub use account::{Account, AccountError, Collected, Sent};
pub use mailbox_node::Client as MailboxClient;
