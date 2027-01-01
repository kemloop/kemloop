//! Wallets kept on this device. Each has a random key of its own: nothing links
//! it to the chat account or to the other wallets, until coins move between them.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use pq_crypto::{Address, IdentityKey};
use serde::{Deserialize, Serialize};

const FILE: &str = "wallets.json";
/// The longest name of someone else's wallet, in characters.
pub const MAX_NAME: usize = 40;

/// Errors of the wallet file.
#[derive(Debug, thiserror::Error)]
pub enum WalletError {
    /// Reading or writing the file failed.
    #[error("the wallets could not be read or saved: {0}")]
    Storage(#[from] io::Error),
    /// The file does not hold what it should.
    #[error("the wallet file is damaged")]
    Damaged,
    /// Making a key failed.
    #[error(transparent)]
    Crypto(#[from] pq_crypto::Error),
    /// No wallet has that address.
    #[error("no such wallet")]
    Unknown,
}

#[derive(Serialize, Deserialize)]
struct Stored {
    /// Its number, for the name the app shows. Never used again.
    number: u32,
    /// The key's seed, in hex.
    seed: String,
}

#[derive(Default, Serialize, Deserialize)]
struct File {
    wallets: Vec<Stored>,
    /// The number of the one in use.
    current: u32,
    /// The chain they were first used on.
    chain: Option<String>,
    /// The number of the one that collects the rewards of this computer's node.
    #[serde(default)]
    rewards: Option<u32>,
    /// The names the user gave to other people's wallets, by address. They never
    /// leave the device, except in the user's own backup.
    #[serde(default)]
    names: BTreeMap<String, String>,
}

/// A wallet of this device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wallet {
    /// 1 for the first one, and so on.
    pub number: u32,
    /// Where others pay.
    pub address: Address,
    /// It is the one in use.
    pub current: bool,
    /// It collects the rewards of this computer's node.
    pub rewards: bool,
}

/// The wallets of this device, in `<dir>/wallets.json`.
pub struct Wallets<'a> {
    dir: &'a Path,
    file: File,
}

impl Stored {
    fn key(&self) -> Result<IdentityKey, WalletError> {
        let seed = hex::decode(&self.seed).map_err(|_| WalletError::Damaged)?;
        let seed = seed.try_into().map_err(|_| WalletError::Damaged)?;
        Ok(IdentityKey::from_seed(&seed))
    }
}

impl<'a> Wallets<'a> {
    /// Opens the file; without one there are no wallets yet.
    pub fn open(dir: &'a Path) -> Result<Self, WalletError> {
        let file = match fs::read(dir.join(FILE)) {
            Ok(b) => serde_json::from_slice(&b).map_err(|_| WalletError::Damaged)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => File::default(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self { dir, file })
    }

    /// The file is only readable by its owner, and replaced at once. Its folder is
    /// made if it is missing.
    fn save(&self) -> Result<(), WalletError> {
        fs::create_dir_all(self.dir)?;
        let bytes = serde_json::to_vec_pretty(&self.file).map_err(io::Error::other)?;
        let tmp = self.dir.join(format!("{FILE}.tmp"));
        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut f = options.open(&tmp)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
        fs::rename(&tmp, self.dir.join(FILE))?;
        Ok(())
    }

    /// The wallets, oldest first.
    pub fn list(&self) -> Result<Vec<Wallet>, WalletError> {
        self.file
            .wallets
            .iter()
            .map(|w| {
                Ok(Wallet {
                    number: w.number,
                    address: w.key()?.verifying_key().address(),
                    current: w.number == self.file.current,
                    rewards: Some(w.number) == self.file.rewards,
                })
            })
            .collect()
    }

    /// Makes a wallet and starts using it.
    pub fn create(&mut self) -> Result<(), WalletError> {
        let key = IdentityKey::generate()?;
        let last = self.file.wallets.iter().map(|w| w.number).max();
        let number = last.unwrap_or(0) + 1;
        self.file.wallets.push(Stored {
            number,
            seed: hex::encode(key.seed()),
        });
        self.file.current = number;
        self.save()
    }

    /// Starts using another wallet.
    pub fn choose(&mut self, number: u32) -> Result<(), WalletError> {
        if !self.file.wallets.iter().any(|w| w.number == number) {
            return Err(WalletError::Unknown);
        }
        self.file.current = number;
        self.save()
    }

    /// Chooses the wallet that collects the node's rewards; `None` for no rewards.
    pub fn set_rewards(&mut self, number: Option<u32>) -> Result<(), WalletError> {
        if number.is_some_and(|n| !self.file.wallets.iter().any(|w| w.number == n)) {
            return Err(WalletError::Unknown);
        }
        self.file.rewards = number;
        self.save()
    }

    /// The key of a wallet.
    pub fn key(&self, address: &Address) -> Result<IdentityKey, WalletError> {
        for w in &self.file.wallets {
            let key = w.key()?;
            if key.verifying_key().address() == *address {
                return Ok(key);
            }
        }
        Err(WalletError::Unknown)
    }

    /// The number and the seed of each wallet, for a backup.
    pub fn seeds(&self) -> Result<Vec<(u32, String)>, WalletError> {
        self.file
            .wallets
            .iter()
            .map(|w| w.key().map(|_| (w.number, w.seed.clone())))
            .collect()
    }

    /// Adds the wallets of a backup, and uses its wallet `current` if there were
    /// none here. One that is already here stays as it is; one whose number is
    /// taken gets the next one.
    pub fn restore(
        &mut self,
        wallets: &[(u32, String)],
        current: u32,
        chain: Option<&str>,
    ) -> Result<(), WalletError> {
        let first = self.file.wallets.is_empty();
        for (number, seed) in wallets {
            let mut w = Stored {
                number: *number,
                seed: seed.clone(),
            };
            w.key()?;
            if self.file.wallets.iter().any(|o| o.seed == w.seed) {
                continue;
            }
            if self.file.wallets.iter().any(|o| o.number == w.number) {
                let last = self.file.wallets.iter().map(|o| o.number).max();
                w.number = last.unwrap_or(0).saturating_add(1);
            }
            self.file.wallets.push(w);
        }
        if first {
            self.file.chain = chain.map(str::to_owned);
            self.file.current = match self.file.wallets.iter().any(|w| w.number == current) {
                true => current,
                false => self.file.wallets.first().map_or(0, |w| w.number),
            };
        }
        self.save()
    }

    /// The names the user gave to other people's wallets, by address.
    pub fn names(&self) -> &BTreeMap<String, String> {
        &self.file.names
    }

    /// Names someone else's wallet on this device; an empty name takes it away.
    pub fn set_name(&mut self, address: &Address, name: &str) -> Result<(), WalletError> {
        let name: String = name.trim().chars().take(MAX_NAME).collect();
        if name.is_empty() {
            self.file.names.remove(&address.to_string());
        } else {
            self.file.names.insert(address.to_string(), name);
        }
        self.save()
    }

    /// The chain these wallets are used on, if any yet.
    pub fn chain(&self) -> Option<&str> {
        self.file.chain.as_deref()
    }

    /// Remembers the chain; `None` to take the next one that answers.
    pub fn set_chain(&mut self, chain: Option<String>) -> Result<(), WalletError> {
        self.file.chain = chain;
        self.save()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wallets_are_kept_and_chosen() {
        let root = tempfile::tempdir().unwrap();
        // As in the app: nobody has made the folder yet.
        let dir = root.path().join("wallets");
        let mut w = Wallets::open(&dir).unwrap();
        assert!(w.list().unwrap().is_empty());
        w.create().unwrap();
        w.create().unwrap();
        w.set_chain(Some("c".into())).unwrap();
        let list = w.list().unwrap();
        assert_ne!(list[0].address, list[1].address);
        assert!(list[1].current && !list[0].current);
        w.choose(1).unwrap();
        w.set_rewards(Some(2)).unwrap();
        assert!(matches!(w.set_rewards(Some(5)), Err(WalletError::Unknown)));
        assert!(matches!(w.choose(5), Err(WalletError::Unknown)));

        let again = Wallets::open(&dir).unwrap();
        assert!(again.list().unwrap()[0].current);
        assert!(again.list().unwrap()[1].rewards);
        assert_eq!(again.chain(), Some("c"));
        let key = again.key(&list[1].address).unwrap();
        assert_eq!(key.verifying_key().address(), list[1].address);

        let mut named = Wallets::open(&dir).unwrap();
        named.set_name(&list[0].address, " Ana ").unwrap();
        named.set_name(&list[1].address, &"ñ".repeat(50)).unwrap();
        let names = Wallets::open(&dir).unwrap().names().clone();
        assert_eq!(names[&list[0].address.to_string()], "Ana");
        let long = &names[&list[1].address.to_string()];
        assert_eq!(long.chars().count(), MAX_NAME);
        named.set_name(&list[1].address, " ").unwrap();
        assert_eq!(Wallets::open(&dir).unwrap().names().len(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(dir.join(FILE)).unwrap().permissions();
            assert_eq!(mode.mode() & 0o777, 0o600);
        }
        // A backup brings them to another device, as many times as it is opened.
        let other = dir.with_file_name("other");
        let mut moved = Wallets::open(&other).unwrap();
        for _ in 0..2 {
            let seeds = again.seeds().unwrap();
            moved.restore(&seeds, 1, again.chain()).unwrap();
        }
        let there = moved.list().unwrap();
        assert_eq!(there.len(), 2);
        assert_eq!(there[1].address, list[1].address);
        assert!(there[0].current && moved.chain() == Some("c"));
        // Next to a wallet made there, whose number is the same.
        let third = dir.with_file_name("third");
        let mut w = Wallets::open(&third).unwrap();
        w.create().unwrap();
        w.restore(&again.seeds().unwrap(), 2, None).unwrap();
        let numbers: Vec<_> = w.list().unwrap().iter().map(|w| w.number).collect();
        assert_eq!(numbers, [1, 2, 3]);
        assert!(w.list().unwrap()[0].current);
        assert!(w.restore(&[(1, "no".into())], 1, None).is_err());

        fs::write(dir.join(FILE), "{}x").unwrap();
        assert!(matches!(Wallets::open(&dir), Err(WalletError::Damaged)));
    }
}
