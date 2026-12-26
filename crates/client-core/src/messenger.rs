//! Conversations over automatic delivery (spec/06 §5, spec/05 §7): what the
//! app needs to chat with a contact by address alone.
//!
//! The conversation state ([`Participant`], format `KLCS`) lives in
//! `conversations.klcs` next to the account and is loaded and saved around
//! each operation. Every MLS frame travels as one packet per device through
//! [`Account::send_to`]; [`Account::sync`] reads the inbox and applies what
//! arrived, in order.
//!
//! Known limits of this first version:
//! * frames are not sent to this account's own other devices, so a linked
//!   device only sees conversations it was added to;
//! * a packet is collected (and its receive key deleted) before its frame is
//!   applied; if the app stops in between, that frame is lost.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};

use conversations::{Event, Frame, FrameKind, Participant};
use mailbox_node::Client;
use packet::PrekeyKind;
use pq_crypto::Address;

use crate::account::{io_err, Account, AccountError, Result};

/// Where the conversation state is kept, next to the identity key.
pub const CONVERSATION_STATE: &str = "conversations.klcs";
/// MLS key packages a device keeps on each directory node.
pub const KEY_PACKAGES_PER_NODE: u16 = 3;
/// Below this many on a node, a device publishes more.
pub const KEY_PACKAGES_LOW: u16 = 2;

/// Something that happened in a conversation, for the app to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChatEvent {
    /// This device joined a conversation that someone else started.
    Joined {
        /// The conversation id.
        conversation: Vec<u8>,
        /// Its members, this account included.
        members: Vec<Address>,
    },
    /// A message arrived.
    Message {
        /// The conversation id.
        conversation: Vec<u8>,
        /// The sender, checked against its signature key.
        from: Address,
        /// The message bytes (UTF-8 text for the app's chats).
        body: Vec<u8>,
    },
    /// Members were added or removed.
    Membership {
        /// The conversation id.
        conversation: Vec<u8>,
        /// New members.
        added: Vec<Address>,
        /// Members removed.
        removed: Vec<Address>,
    },
    /// This account was removed from a conversation.
    Removed {
        /// The conversation id.
        conversation: Vec<u8>,
    },
}

/// What one [`Account::sync`] did.
#[derive(Debug, Default)]
pub struct SyncRun {
    /// What happened, oldest first.
    pub events: Vec<ChatEvent>,
    /// Packets that arrived but could not be applied (for example a welcome
    /// meant for another device of this account).
    pub ignored: usize,
    /// Receipts left for the next run because the network failed.
    pub pending: usize,
}

impl Account {
    /// Loads this device's conversation state, or starts an empty one.
    pub fn participant(&self) -> Result<Participant> {
        let path = self.dir().join(CONVERSATION_STATE);
        let key = self.identity_key();
        Ok(match (fs::read(&path), self.device_certificate()) {
            (Ok(state), None) => Participant::from_state(key, &state)?,
            (Ok(state), Some(cert)) => Participant::from_state_device(key, cert, &state)?,
            (Err(e), None) if e.kind() == io::ErrorKind::NotFound => Participant::new(key)?,
            (Err(e), Some(cert)) if e.kind() == io::ErrorKind::NotFound => {
                Participant::new_device(key, cert)?
            }
            (Err(e), _) => return Err(io_err(&path)(e)),
        })
    }

    /// Saves the conversation state atomically (a new file renamed over the old one).
    pub fn save_participant(&self, me: &Participant) -> Result<()> {
        let path = self.dir().join(CONVERSATION_STATE);
        let tmp = self.dir().join(format!("{CONVERSATION_STATE}.tmp"));
        let state = me.state()?;
        let mut opts = OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        opts.open(&tmp)
            .and_then(|mut f| {
                f.write_all(&state)?;
                f.sync_all()
            })
            .map_err(io_err(&tmp))?;
        fs::rename(&tmp, &path).map_err(io_err(&path))
    }

    /// Publishes [`KEY_PACKAGES_PER_NODE`] new MLS key packages on each
    /// directory node, so that others can start conversations with this device.
    pub async fn publish_key_packages(&self, client: &Client, now: u64) -> Result<usize> {
        let nodes = client.directory_nodes(&self.address()).await?.len();
        let me = self.participant()?;
        let mut payloads = Vec::new();
        for _ in 0..nodes * KEY_PACKAGES_PER_NODE as usize {
            payloads.push(me.key_package()?);
        }
        // The key packages' secrets are in the state: save it before publishing.
        self.save_participant(&me)?;
        let keys = self.sign_prekeys(PrekeyKind::KeyPackage, payloads, now)?;
        self.publish_prekeys(client, &keys).await?;
        Ok(keys.len())
    }

    /// Starts a conversation with `contacts`: takes one key package per device
    /// of each contact, adds them, and sends them the welcome. Returns the
    /// conversation id. Fails with [`AccountError::Unreachable`] if a contact
    /// has no key package published.
    pub async fn start_conversation(
        &self,
        client: &Client,
        contacts: &[Address],
        now: u64,
    ) -> Result<Vec<u8>> {
        let me = self.participant()?;
        let mut key_packages = Vec::new();
        for contact in contacts {
            let taken = client
                .take_prekeys(contact, PrekeyKind::KeyPackage, now)
                .await?;
            if taken.is_empty() {
                return Err(AccountError::Unreachable(*contact));
            }
            key_packages.extend(taken.into_iter().map(|t| t.key.prekey.payload));
        }
        let mut conversation = me.create()?;
        let (_commit, welcome) = conversation.add(&me, &key_packages)?;
        // Nobody else was in the conversation yet, so the commit goes to no one.
        self.save_participant(&me)?;
        for contact in contacts {
            if self
                .send_to(client, *contact, &welcome, now)
                .await?
                .is_empty()
            {
                return Err(AccountError::Unreachable(*contact));
            }
        }
        Ok(conversation.id())
    }

    /// Sends a message to every other member of a conversation. Returns how
    /// many devices it was sent to.
    pub async fn send_message(
        &self,
        client: &Client,
        conversation: &[u8],
        body: &[u8],
        now: u64,
    ) -> Result<usize> {
        let me = self.participant()?;
        let mut c = me.conversation(conversation)?;
        let frame = c.send(&me, body)?;
        self.save_participant(&me)?;
        let mut devices = 0;
        for member in c.members() {
            if member != self.address() {
                devices += self.send_to(client, member, &frame, now).await?.len();
            }
        }
        Ok(devices)
    }

    /// Reads the inbox, applies every conversation frame that arrived (welcomes
    /// and messages), and tops up receive keys and key packages that run low.
    pub async fn sync(&self, client: &Client, now: u64) -> Result<SyncRun> {
        let inbox = self.check_inbox(client, now).await?;
        let me = self.participant()?;
        let mut run = SyncRun {
            pending: inbox.pending,
            ..SyncRun::default()
        };
        // The inbox orders by the sender's time in seconds, so the first message
        // of a conversation can come before its welcome. What cannot be applied
        // yet is tried again as long as something else in this run was.
        let mut left: Vec<&[u8]> = inbox.collected.iter().map(|p| p.data.as_slice()).collect();
        loop {
            let before = left.len();
            left.retain(|data| match apply(&me, data) {
                Some(event) => {
                    run.events.push(event);
                    false
                }
                None => true,
            });
            if left.is_empty() || left.len() == before {
                break;
            }
        }
        run.ignored = left.len();
        self.save_participant(&me)?;
        if inbox.key_packages_left < KEY_PACKAGES_LOW {
            // The messages above are already collected and deleted from the
            // nodes: a failure here must not lose them. The next sync tries again.
            let _ = self.publish_key_packages(client, now).await;
        }
        Ok(run)
    }

    /// The devices in a conversation: each one's account and key fingerprint.
    /// A change in this list for a contact means they linked or unlinked a
    /// device; the app tells the user, so they can check it was them.
    pub fn conversation_devices(&self, conversation: &[u8]) -> Result<Vec<(Address, [u8; 32])>> {
        let me = self.participant()?;
        Ok(me
            .conversation(conversation)?
            .devices()
            .into_iter()
            .map(|d| (d.account, d.fingerprint))
            .collect())
    }

    /// The conversations this device is in, with their members.
    pub fn conversations(&self) -> Result<Vec<(Vec<u8>, Vec<Address>)>> {
        let me = self.participant()?;
        me.conversations()
            .into_iter()
            .map(|id| {
                let members = me.conversation(&id)?.members().into_iter().collect();
                Ok((id, members))
            })
            .collect()
    }
}

/// Applies one received frame. `None` if it is not a conversation frame or
/// cannot be applied (for example a welcome for another device of this account).
fn apply(me: &Participant, data: &[u8]) -> Option<ChatEvent> {
    let frame = Frame::from_bytes(data).ok()?;
    match frame.kind {
        FrameKind::Welcome => {
            let c = me.join(data).ok()?;
            Some(ChatEvent::Joined {
                conversation: c.id(),
                members: c.members().into_iter().collect(),
            })
        }
        FrameKind::Message => {
            let (conversation, event) = me.receive(data).ok()?;
            Some(match event {
                Event::Message { from, body } => ChatEvent::Message {
                    conversation,
                    from,
                    body,
                },
                Event::Membership { added, removed } => ChatEvent::Membership {
                    conversation,
                    added,
                    removed,
                },
                Event::Removed => ChatEvent::Removed { conversation },
            })
        }
        FrameKind::KeyPackage => None,
    }
}
