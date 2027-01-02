//! What a device remembers about sealed delivery (spec/05 §12, ADR 0028): the
//! secrets of the inboxes it reads, and which devices read theirs.
//!
//! ```text
//! <dir>/sealed.klss, one item per line, in hex where it is not a number:
//! inbox <conversation> <secret> <until> <read in full at>
//! reads <conversation> <device>    that device reads its sealed inbox
//! told <conversation> <device>     it was told that this one does too
//! ```
//!
//! Sending and receiving may happen at the same time, so every change reads and
//! writes the file under one lock.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use conversations::Participant;
use packet::receipt::DEFAULT_TTL_SECS;
use packet::sealed::{period, ConversationSecret, Hello};
use packet::Digest32;

use crate::account::{io_err, write_secret, Account, Result};
use crate::delivery::INBOX_LOOKBACK_SECS;

const FILE: &str = "sealed.klss";
static LOCK: Mutex<()> = Mutex::new(());

/// A device looks at the inboxes of the last three days only now and then: nodes
/// take a notice within 15 minutes, so a new one is in the inbox of today.
const FULL_EVERY_SECS: u64 = 600;
/// How far ahead of this device the clock of a sender may be.
const AHEAD_SECS: u64 = 600;

/// The secret of an inbox of this device.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Inbox {
    conversation: Vec<u8>,
    secret: ConversationSecret,
    /// When the members changed and another took its place; 0 if it is in use.
    until: u64,
    /// When all its days were last read.
    full_at: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct State {
    inboxes: Vec<Inbox>,
    reads: BTreeSet<(Vec<u8>, Digest32)>,
    told: BTreeSet<(Vec<u8>, Digest32)>,
}

impl State {
    fn parse(text: &str) -> Self {
        let mut state = Self::default();
        for line in text.lines() {
            let _ = state.parse_line(line);
        }
        state
    }

    fn parse_line(&mut self, line: &str) -> Option<()> {
        let words: Vec<&str> = line.split(' ').collect();
        let conversation = hex::decode(words.get(1)?).ok()?;
        let digest = <[u8; 32]>::try_from(hex::decode(words.get(2)?).ok()?).ok()?;
        match words[0] {
            "inbox" => self.inboxes.push(Inbox {
                conversation,
                secret: ConversationSecret(digest),
                until: words.get(3)?.parse().ok()?,
                full_at: words.get(4)?.parse().ok()?,
            }),
            "reads" => drop(self.reads.insert((conversation, digest))),
            "told" => drop(self.told.insert((conversation, digest))),
            _ => {}
        }
        Some(())
    }

    fn encode(&self) -> String {
        let mut out = String::new();
        for i in &self.inboxes {
            let (c, s) = (hex::encode(&i.conversation), hex::encode(i.secret.0));
            out += &format!("inbox {c} {s} {} {}\n", i.until, i.full_at);
        }
        for (word, set) in [("reads", &self.reads), ("told", &self.told)] {
            for (c, d) in set {
                out += &format!("{word} {} {}\n", hex::encode(c), hex::encode(d));
            }
        }
        out
    }
}

/// Reads the state, changes it, and writes it if it is different.
fn update<T>(dir: &Path, change: impl FnOnce(&mut State) -> T) -> Result<T> {
    let _lock = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let path = dir.join(FILE);
    let old = match fs::read_to_string(&path) {
        Ok(text) => State::parse(&text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => State::default(),
        Err(e) => return Err(io_err(&path)(e)),
    };
    let mut new = old.clone();
    let out = change(&mut new);
    if new != old {
        let tmp = path.with_extension("tmp");
        let _ = fs::remove_file(&tmp);
        write_secret(&tmp, new.encode().as_bytes())?;
        fs::rename(&tmp, &path).map_err(io_err(&path))?;
    }
    Ok(out)
}

/// Inboxes to read, all with the same secret.
#[derive(Clone, Debug)]
pub(crate) struct Watched {
    pub secret: ConversationSecret,
    /// Every day in which something may be waiting, or only the one in use.
    pub full: bool,
    pub inboxes: Vec<Digest32>,
}

impl Account {
    /// The sealed inboxes to read now. The secrets of the conversations in
    /// `changed` are derived again, and now and then those of all.
    pub(crate) fn watched(
        &self,
        me: &Participant,
        changed: &[Vec<u8>],
        now: u64,
    ) -> Result<Vec<Watched>> {
        let device = me.device().fingerprint;
        let ids: BTreeSet<Vec<u8>> = me.conversations().into_iter().collect();
        update(self.dir(), |state| {
            let due = |full_at: u64| now.abs_diff(full_at) >= FULL_EVERY_SECS;
            for id in &ids {
                let known = state
                    .inboxes
                    .iter()
                    .position(|i| i.conversation == *id && i.until == 0);
                let current = known.map(|k| &state.inboxes[k]);
                if current.is_some_and(|i| !due(i.full_at)) && !changed.contains(id) {
                    continue;
                }
                let secret = me
                    .conversation(id)
                    .and_then(|c| c.delivery_secret(me, &device));
                // Not a member any more: nothing else will come.
                let secret = secret.ok().map(ConversationSecret);
                if current.map(|i| &i.secret) == secret.as_ref() {
                    continue;
                }
                if let Some(k) = known {
                    state.inboxes[k].until = now;
                }
                state.inboxes.extend(secret.map(|secret| Inbox {
                    conversation: id.clone(),
                    secret,
                    until: 0,
                    full_at: 0,
                }));
            }
            for i in &mut state.inboxes {
                if i.until == 0 && !ids.contains(&i.conversation) {
                    i.until = now;
                }
            }
            // What was sent before the change may still be waiting.
            let waits = |until: u64| until + DEFAULT_TTL_SECS + AHEAD_SECS > now;
            state.inboxes.retain(|i| i.until == 0 || waits(i.until));
            state.reads.retain(|(c, _)| ids.contains(c));
            state.told.retain(|(c, _)| ids.contains(c));

            let watch = |i: &Inbox| {
                let full = due(i.full_at);
                let back = if full {
                    DEFAULT_TTL_SECS + AHEAD_SECS
                } else {
                    INBOX_LOOKBACK_SECS
                };
                let days = period(now.saturating_sub(back))..=period(now + AHEAD_SECS);
                Watched {
                    secret: i.secret.clone(),
                    full,
                    inboxes: days.map(|d| i.secret.inbox(d)).collect(),
                }
            };
            state.inboxes.iter().map(watch).collect()
        })
    }

    /// Notes that inboxes were read in full at `at`; 0 to read them so again.
    pub(crate) fn read_in_full(&self, secrets: &[ConversationSecret], at: u64) -> Result<()> {
        update(self.dir(), |state| {
            for i in &mut state.inboxes {
                if secrets.contains(&i.secret) {
                    i.full_at = at;
                }
            }
        })
    }

    /// The devices of a conversation that said in a [`Hello`] that they read
    /// their sealed inbox.
    pub(crate) fn devices_that_read(&self, conversation: &[u8]) -> Result<BTreeSet<Digest32>> {
        update(self.dir(), |state| {
            let of_it = state.reads.iter().filter(|(c, _)| c == conversation);
            of_it.map(|(_, d)| *d).collect()
        })
    }

    /// Those of `devices` that were not told that this one reads its own.
    pub(crate) fn untold(
        &self,
        conversation: &[u8],
        devices: &BTreeSet<Digest32>,
    ) -> Result<Vec<Digest32>> {
        update(self.dir(), |state| {
            let told = |d: &Digest32| state.told.contains(&(conversation.to_vec(), *d));
            devices.iter().copied().filter(|d| !told(d)).collect()
        })
    }

    pub(crate) fn told(&self, conversation: &[u8], device: Digest32) -> Result<()> {
        update(self.dir(), |state| {
            state.told.insert((conversation.to_vec(), device));
        })
    }

    /// Notes a [`Hello`], if it is one from a device of a conversation. One that
    /// does not know that this device reads its inbox will be told again: what
    /// it was told before may have expired while it had an earlier version.
    pub(crate) fn heard(&self, me: &Participant, data: &[u8]) -> Result<bool> {
        for id in me.conversations() {
            let Ok(c) = me.conversation(&id) else {
                continue;
            };
            let Ok(hello) = Hello::verify(data, &id, &c.device_keys()) else {
                continue;
            };
            update(self.dir(), |state| {
                let entry = (id, hello.device);
                if !hello.knows_you {
                    state.told.remove(&entry);
                }
                state.reads.insert(entry);
            })?;
            return Ok(true);
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use packet::sealed::INBOX_PERIOD_SECS as DAY;

    #[test]
    fn only_the_inbox_in_use_is_read_most_of_the_time() {
        let home = tempfile::tempdir().unwrap();
        let a = Account::create(home.path()).unwrap();
        let me = a.participant().unwrap();
        let id = me.create().unwrap().id();
        let noon = 20_000 * DAY + DAY / 2;
        let watch = |now| a.watched(&me, &[], now).unwrap();

        let first = watch(noon);
        assert_eq!((first.len(), first[0].full), (1, true));
        assert_eq!(first[0].inboxes.len(), 4, "today and the three days before");
        assert!(watch(noon + 5)[0].full, "until it is noted as read");
        let secret = first[0].secret.clone();
        a.read_in_full(std::slice::from_ref(&secret), noon + 5)
            .unwrap();
        let now = &watch(noon + 10)[0];
        assert!(!now.full);
        assert_eq!(now.inboxes, [secret.inbox(20_000)]);
        assert!(watch(noon + 605)[0].full);

        let midnight = 20_001 * DAY;
        a.read_in_full(std::slice::from_ref(&secret), midnight)
            .unwrap();
        for around in [midnight - 60, midnight + 60] {
            let both = [secret.inbox(20_000), secret.inbox(20_001)];
            assert_eq!(watch(around)[0].inboxes, both);
        }

        // Once the conversation is over, what was sent before is still read.
        me.forget(&mut me.conversation(&id).unwrap()).unwrap();
        assert_eq!(watch(midnight + 120).len(), 1);
        assert_eq!(watch(midnight + 120 + 4 * DAY).len(), 0);
    }

    #[test]
    fn another_member_changes_the_secret() {
        let home = tempfile::tempdir().unwrap();
        let a = Account::create(home.path()).unwrap();
        let other = tempfile::tempdir().unwrap();
        let bob = Account::create(other.path()).unwrap();
        let bob = bob.participant().unwrap();
        let me = a.participant().unwrap();
        let mut c = me.create().unwrap();
        let old = a.watched(&me, &[], 9000).unwrap()[0].secret.clone();
        a.read_in_full(std::slice::from_ref(&old), 9000).unwrap();
        c.add(&me, &[bob.key_package().unwrap()]).unwrap();
        let both = a.watched(&me, &[c.id()], 9001).unwrap();
        assert_eq!((both.len(), &both[0].secret), (2, &old));
        assert!(both[1].full && both[1].secret != old);
    }

    #[test]
    fn a_hello_is_noted_and_answered_if_needed() {
        let homes = [(); 2].map(|()| tempfile::tempdir().unwrap());
        let [a, b] = [0, 1].map(|i| Account::create(homes[i].path()).unwrap());
        let (me, bob) = (a.participant().unwrap(), b.participant().unwrap());
        let mut c = me.create().unwrap();
        c.add(&me, &[bob.key_package().unwrap()]).unwrap();
        let (id, device) = (c.id(), bob.device().fingerprint);
        let devices = BTreeSet::from([device]);
        a.told(&id, device).unwrap();
        assert!(a.untold(&id, &devices).unwrap().is_empty());

        let hello = |knows| Hello::sign(b.identity_key(), knows, &id).unwrap();
        assert!(a.heard(&me, &hello(true)).unwrap());
        assert_eq!(a.devices_that_read(&id).unwrap(), devices);
        assert!(a.untold(&id, &devices).unwrap().is_empty());
        assert!(a.heard(&me, &hello(false)).unwrap());
        assert_eq!(a.untold(&id, &devices).unwrap(), [device]);
        let stranger = pq_crypto::IdentityKey::generate().unwrap();
        let forged = Hello::sign(&stranger, false, &id).unwrap();
        assert!(!a.heard(&me, &forged).unwrap());
        assert!(!a.heard(&me, b"something else").unwrap());
    }
}
