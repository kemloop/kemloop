//! Conversations over automatic delivery (spec/06 §5, spec/05 §7): what the
//! app needs to chat with a contact by address alone.
//!
//! The conversation state ([`Participant`], format `KLCS`) lives in
//! `conversations.klcs` next to the account and is loaded and saved around
//! each operation. Every MLS frame travels as one packet per device through
//! [`Account::send_to`]; [`Account::sync`] reads the inbox and applies what
//! arrived, in order.
//!
//! Known limit of this first version: frames are not sent to this account's own
//! other devices, so a linked device only sees conversations it was added to.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

use conversations::{Event, Frame, FrameKind, Participant};
use mailbox_node::Client;
use packet::receipt::DEFAULT_TTL_SECS;
use packet::{Digest32, PrekeyKind};
use pq_crypto::Address;

use crate::account::{io_err, Account, AccountError, Result};
use crate::ack::{self, message_id, AckStatus, MessageId};
use crate::change::{self, Change};
use crate::delivery::InboxRun;
use crate::file::SharedFile;
use crate::incoming::{self, Kept};

/// Where the conversation state is kept, next to the identity key.
pub const CONVERSATION_STATE: &str = "conversations.klcs";
/// MLS key packages a device keeps on each directory node.
pub const KEY_PACKAGES_PER_NODE: u16 = 3;
/// Below this many on a node, a device publishes more.
pub const KEY_PACKAGES_LOW: u16 = 2;

/// Frames kept at most while what they need to be read has not arrived.
const MAX_WAITING: usize = 500;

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
        /// Its id, to acknowledge it.
        id: MessageId,
    },
    /// A photo, file or voice message arrived.
    File {
        /// The conversation id.
        conversation: Vec<u8>,
        /// The sender, checked against its signature key.
        from: Address,
        /// What it is and its bytes.
        file: SharedFile,
        /// Its id, to acknowledge it.
        id: MessageId,
    },
    /// A member tells which messages arrived or were read.
    Acks {
        /// The conversation id.
        conversation: Vec<u8>,
        /// Who tells it.
        from: Address,
        /// The messages, named by [`message_id`], and what happened to each.
        acks: Vec<(MessageId, AckStatus)>,
    },
    /// A member edited or deleted a message. It may have sent no message with
    /// that id: whoever shows it must check whose it is.
    Changed {
        /// The conversation id.
        conversation: Vec<u8>,
        /// Who did it.
        from: Address,
        /// What was done, and to which message.
        change: Change,
        /// The id of the change itself, to acknowledge it.
        id: MessageId,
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
    /// As in [`InboxRun::missing`].
    pub missing: usize,
}

/// What [`Account::receive`] brought, to store before [`Account::received`].
pub struct Received {
    /// What happened, oldest first, each with the id of the packet that brought it.
    pub events: Vec<(Digest32, ChatEvent)>,
    /// As in [`SyncRun`].
    pub ignored: usize,
    /// As in [`SyncRun`].
    pub pending: usize,
    /// As in [`SyncRun`].
    pub missing: usize,
    files: Vec<PathBuf>,
    /// The conversations after the events, not saved yet.
    me: Participant,
    inbox: InboxRun,
}

impl Received {
    /// [`Account::conversation_devices`] after the events.
    pub fn conversation_devices(&self, conversation: &[u8]) -> Result<Vec<(Address, [u8; 32])>> {
        devices_of(&self.me, conversation)
    }
}

fn devices_of(me: &Participant, conversation: &[u8]) -> Result<Vec<(Address, [u8; 32])>> {
    Ok(me
        .conversation(conversation)?
        .devices()
        .into_iter()
        .map(|d| (d.account, d.fingerprint))
        .collect())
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
        let (id, welcome) = self.create_conversation(client, contacts, now).await?;
        self.send_frame(client, &id, &welcome, now).await?;
        Ok(id)
    }

    /// The first half of [`Self::start_conversation`]: returns the conversation
    /// id and the welcome frame, still to be sent with [`Self::send_frame`]
    /// before any message.
    pub async fn create_conversation(
        &self,
        client: &Client,
        contacts: &[Address],
        now: u64,
    ) -> Result<(Vec<u8>, Vec<u8>)> {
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
        Ok((conversation.id(), welcome))
    }

    /// Sends a message to every other member of a conversation. Returns how
    /// many devices it was sent to. Fails with [`AccountError::Unreachable`] if
    /// a member has no receive key left.
    pub async fn send_message(
        &self,
        client: &Client,
        conversation: &[u8],
        body: &[u8],
        now: u64,
    ) -> Result<usize> {
        let frame = self.encrypt_message(conversation, body)?;
        self.send_frame(client, conversation, &frame, now).await
    }

    /// Encrypts a message without sending it. The same frame can be sent again
    /// if it is not known whether it arrived: a device that already has it
    /// ignores the second one.
    pub fn encrypt_message(&self, conversation: &[u8], body: &[u8]) -> Result<Vec<u8>> {
        let me = self.participant()?;
        let frame = me.conversation(conversation)?.send(&me, body)?;
        self.save_participant(&me)?;
        Ok(frame)
    }

    /// Encrypts a photo, file or voice message without sending it. It travels
    /// like a message, in one packet per device.
    pub fn encrypt_file(&self, conversation: &[u8], file: &SharedFile) -> Result<Vec<u8>> {
        let me = self.participant()?;
        let frame = me
            .conversation(conversation)?
            .send_file(&me, &file.encode())?;
        self.save_participant(&me)?;
        Ok(frame)
    }

    /// Encrypts acknowledgements (at most [`crate::MAX_ACKS`]) without sending them.
    pub fn encrypt_acks(
        &self,
        conversation: &[u8],
        acks: &[(MessageId, AckStatus)],
    ) -> Result<Vec<u8>> {
        let me = self.participant()?;
        let frame = me
            .conversation(conversation)?
            .send_ack(&me, &ack::encode(acks))?;
        self.save_participant(&me)?;
        Ok(frame)
    }

    /// Encrypts a change of a message of this device without sending it.
    pub fn encrypt_change(&self, conversation: &[u8], change: &Change) -> Result<Vec<u8>> {
        let me = self.participant()?;
        let frame = me
            .conversation(conversation)?
            .send_change(&me, &change::encode(change))?;
        self.save_participant(&me)?;
        Ok(frame)
    }

    /// Whether the members can still decrypt a message frame encrypted before.
    pub fn frame_is_current(&self, conversation: &[u8], frame: &[u8]) -> Result<bool> {
        let me = self.participant()?;
        Ok(me.conversation(conversation)?.is_current(frame))
    }

    /// Sends a frame to every other member of a conversation. Returns how many
    /// devices it was sent to.
    pub async fn send_frame(
        &self,
        client: &Client,
        conversation: &[u8],
        frame: &[u8],
        now: u64,
    ) -> Result<usize> {
        let members = self.participant()?.conversation(conversation)?.members();
        let mut devices = 0;
        for member in members {
            if member == self.address() {
                continue;
            }
            let sent = self.send_to(client, member, frame, now).await?.len();
            if sent == 0 {
                return Err(AccountError::Unreachable(member));
            }
            devices += sent;
        }
        Ok(devices)
    }

    /// Reads the inbox, applies every conversation frame that arrived (welcomes
    /// and messages), and tops up receive keys and key packages that run low.
    ///
    /// The events exist only in what this returns. An app that stores them uses
    /// [`Self::receive`] and [`Self::received`], which survive being stopped.
    pub async fn sync(&self, client: &Client, now: u64) -> Result<SyncRun> {
        let mut r = Box::pin(self.receive(client, now, false)).await?;
        let run = SyncRun {
            events: r.events.drain(..).map(|(_, e)| e).collect(),
            ignored: r.ignored,
            pending: r.pending,
            missing: r.missing,
        };
        Box::pin(self.received(client, r, now)).await?;
        Ok(run)
    }

    /// The first half of [`Self::sync`]: what arrived, without noting that it
    /// did. Until [`Self::received`] is called, the next call brings the same
    /// events again, with the same ids, also if the app was closed meanwhile.
    /// Do nothing else with the conversations in between.
    ///
    /// With `background`, nobody is using this device: it publishes keys only if
    /// they were already low a minute before, and never once a message came for
    /// another device that has this account.
    pub async fn receive(&self, client: &Client, now: u64, background: bool) -> Result<Received> {
        // Boxed, like the other large futures here: signatures need much stack, and
        // the threads of a phone have little.
        let inbox = Box::pin(self.read_inbox(client, now, background, true)).await;
        let kept = incoming::kept(self.dir())?;
        let inbox = match inbox {
            // What was collected before the failure is shown now.
            Err(AccountError::Network(_)) if !kept.is_empty() => InboxRun {
                key_packages_left: KEY_PACKAGES_LOW,
                ..InboxRun::default()
            },
            other => other?,
        };
        let me = self.participant()?;
        let mut events = Vec::new();
        // The inbox orders by the sender's time in seconds, so the first message
        // of a conversation can come before its welcome. What cannot be applied
        // yet is tried again as long as something else in this run was.
        let mut left: Vec<&Kept> = kept.iter().collect();
        loop {
            let before = left.len();
            left.retain(|k| match apply(&me, &k.data) {
                Some(event) => {
                    events.push((k.id, event));
                    false
                }
                None => true,
            });
            if left.is_empty() || left.len() == before {
                break;
            }
        }
        // The start of the conversation, or a change of its members, may be in a
        // packet that is missing: what came after waits for it as long as the
        // nodes would have kept it.
        let mut waiting: Vec<PathBuf> = left
            .iter()
            .filter(|k| k.created_at + DEFAULT_TTL_SECS > now && me.may_read_later(&k.data))
            .map(|k| k.path.clone())
            .collect();
        waiting.drain(..waiting.len().saturating_sub(MAX_WAITING));
        Ok(Received {
            events,
            ignored: left.len() - waiting.len(),
            pending: inbox.pending,
            missing: inbox.missing,
            files: kept
                .into_iter()
                .map(|k| k.path)
                .filter(|p| !waiting.contains(p))
                .collect(),
            me,
            inbox,
        })
    }

    /// The second half of [`Self::sync`]: the app has stored the events of `r`.
    pub async fn received(&self, client: &Client, r: Received, now: u64) -> Result<()> {
        if !r.files.is_empty() {
            self.save_participant(&r.me)?;
            incoming::forget(&r.files)?;
        }
        // What arrived is safe: a failure here is not one of the whole run. The
        // next one tries again.
        if r.inbox.may_publish {
            if r.inbox.key_packages_left < KEY_PACKAGES_LOW {
                let _ = Box::pin(self.publish_key_packages(client, now)).await;
            }
            let nodes = &r.inbox.without_last_keys;
            let _ = Box::pin(self.publish_last_keys(client, nodes, now)).await;
        }
        Ok(())
    }

    /// The devices in a conversation: each one's account and key fingerprint.
    /// A change in this list for a contact means they linked or unlinked a
    /// device; the app tells the user, so they can check it was them.
    pub fn conversation_devices(&self, conversation: &[u8]) -> Result<Vec<(Address, [u8; 32])>> {
        devices_of(&self.participant()?, conversation)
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
        FrameKind::Message | FrameKind::Ack | FrameKind::File | FrameKind::Change => {
            let (conversation, event) = me.receive(data).ok()?;
            Some(match event {
                Event::Message { from, body } if frame.kind == FrameKind::Ack => ChatEvent::Acks {
                    conversation,
                    from,
                    acks: ack::decode(&body)?,
                },
                Event::Message { from, body } if frame.kind == FrameKind::File => ChatEvent::File {
                    conversation,
                    from,
                    file: SharedFile::decode(&body)?,
                    id: message_id(data),
                },
                Event::Message { from, body } if frame.kind == FrameKind::Change => {
                    ChatEvent::Changed {
                        conversation,
                        from,
                        change: change::decode(&body)?,
                        id: message_id(data),
                    }
                }
                Event::Message { from, body } => ChatEvent::Message {
                    conversation,
                    from,
                    body,
                    id: message_id(data),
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
