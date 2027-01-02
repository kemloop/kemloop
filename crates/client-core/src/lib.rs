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
//! * [`Account::send_to`] and [`Account::check_inbox`]: automatic delivery through the
//!   account directories on mailbox nodes (spec/05 §7): published one-time keys and inboxes.
//! * [`Account::start_conversation`], [`Account::send_message`] and [`Account::sync`]:
//!   conversations (spec/06) with a contact by address alone, over automatic delivery.
//!   An app that queues messages uses their steps: [`Account::create_conversation`],
//!   [`Account::encrypt_message`] or [`Account::encrypt_file`], and [`Account::send_frame`]; and one that must not
//!   lose what arrives, [`Account::receive`] and [`Account::received`].
//!
//! What is sent in a conversation is **sealed** (spec/05 §12): the nodes do not see who
//! writes to whom. With devices and nodes of earlier versions it is not, until they update.
//!
//! [`Account::send`] and [`Account::collect`] also work with a receive key and a receipt
//! carried by hand (the phase 1 flow of the command-line tool).

#![forbid(unsafe_code)]

mod account;
mod ack;
mod arrival;
mod change;
mod delivery;
mod file;
mod inboxes;
mod incoming;
mod last_resort;
mod messenger;
mod missing;
mod other_device;
mod recovered;

pub use account::{Account, AccountError, Collected, Sent};
pub use ack::{message_id, AckStatus, MessageId, MAX_ACKS};
pub use change::Change;
pub use delivery::{
    Delivered, InboxRun, INBOX_LOOKBACK_SECS, PREKEY_TTL_SECS, RECEIVE_KEYS_LOW,
    RECEIVE_KEYS_PER_NODE,
};
pub use file::{
    clean_name, FileContent, FileError, SharedFile, MAX_FILE, MAX_LEVELS, MAX_NAME, MAX_PHOTO_SIDE,
};
pub use last_resort::LAST_KEYS_FOR_SECS;
pub use mailbox_node::Client as MailboxClient;
pub use mailbox_node::Multiaddr;
pub use messenger::{
    ChatEvent, Received, SyncRun, CONVERSATION_STATE, KEY_PACKAGES_LOW, KEY_PACKAGES_PER_NODE,
};
/// How long the network keeps a packet.
pub use packet::receipt::DEFAULT_TTL_SECS;
