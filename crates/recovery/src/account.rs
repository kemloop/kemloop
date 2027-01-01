//! Layer 2: a backup of the whole account (`KLBA`, spec/09 §5).
//!
//! Besides the identity seed it holds what a person misses on a new phone: the
//! contacts, who they chatted with and, if they want, the wallets.
//!
//! ```text
//! "KLBA" ‖ 0x01 ‖ 0x0503 ‖ m_kib u32 ‖ t u32 ‖ p u32 ‖ salt (16) ‖ nonce (12)
//!        ‖ AES-256-GCM(key, nonce, plaintext, aad = all bytes before it)
//! key = Argon2id(password, …)                       as in a passphrase backup
//! plaintext = len u32 ‖ contents (JSON, len bytes) ‖ zeros up to a multiple of 4096
//! ```
//!
//! Nothing in clear tells whose account it is, and the padding hides how many
//! contacts it has.

use std::collections::BTreeMap;

use pq_crypto::{Address, IdentityKey};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;
use zeroize::{Zeroize, Zeroizing};

use crate::backup::{decrypt, encrypt, Cost};
use crate::{check_prefix, prefix, random, Error, Result};

/// Magic bytes of an account backup.
pub const MAGIC: [u8; 4] = *b"KLBA";
/// Suite: Argon2id (RFC 9106) + AES-256-GCM, over the contents of an account.
pub const SUITE: u16 = 0x0503;
/// Header length (everything before the ciphertext).
pub const HEADER_LEN: usize = 7 + 12 + 16 + 12;
/// The plaintext's length is a multiple of this.
pub const BLOCK: usize = 4096;
/// The longest file that is opened.
pub const MAX_LEN: usize = 16 * 1024 * 1024;
/// The fewest characters of a password for a new backup.
pub const MIN_PASSWORD: usize = 12;

const VERSION: u32 = 1;
/// Without the characters that look like others (i, l, o, 0, 1).
const LETTERS: &[u8; 31] = b"abcdefghjkmnpqrstuvwxyz23456789";

/// What an account backup holds.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contents {
    version: u32,
    /// Unix seconds.
    pub created_at: u64,
    /// The account, to check the seed against.
    address: String,
    /// The identity seed, in hex.
    identity: String,
    /// The contact book.
    pub contacts: Vec<Contact>,
    /// Addresses of the people with a chat, who have to be told that the account
    /// is on a new device.
    pub chats: Vec<String>,
    /// Addresses of the people the user blocked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked: Vec<String>,
    /// The wallets, if the user wanted them in the backup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wallets: Option<Wallets>,
}

/// A contact of the account.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    /// The name the user gave them.
    pub name: String,
    /// Their account address.
    pub address: String,
    /// Unix seconds.
    pub added_at: u64,
    /// Peer ids of the nodes where they read their messages.
    #[serde(default)]
    pub nodes: Vec<String>,
}

/// The wallets of the device.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wallets {
    /// The number of the one in use.
    pub current: u32,
    /// The chain they are used on, if any yet.
    #[serde(default)]
    pub chain: Option<String>,
    /// Their keys.
    pub keys: Vec<WalletKey>,
    /// The names the user gave to other people's wallets, by address.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, String>,
}

/// The key of a wallet.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalletKey {
    /// Its number, for the name the app shows.
    pub number: u32,
    /// The key's seed, in hex.
    pub seed: String,
}

impl Drop for WalletKey {
    fn drop(&mut self) {
        self.seed.zeroize();
    }
}

impl Drop for Contents {
    fn drop(&mut self) {
        self.identity.zeroize();
    }
}

impl Contents {
    /// The contents for the account of `identity`, still without contacts,
    /// chats or wallets.
    pub fn new(identity: &IdentityKey, created_at: u64) -> Self {
        let hex = |b: &[u8]| b.iter().map(|b| format!("{b:02x}")).collect();
        Self {
            version: VERSION,
            created_at,
            address: identity.verifying_key().address().to_string(),
            identity: hex(identity.seed()),
            contacts: Vec::new(),
            chats: Vec::new(),
            blocked: Vec::new(),
            wallets: None,
        }
    }

    /// The account's identity key, checked against its address.
    pub fn identity(&self) -> Result<IdentityKey> {
        let bad = || Error::BadFormat("account backup");
        let account: Address = self.address.parse().map_err(|_| bad())?;
        let mut seed = Zeroizing::new([0u8; 32]);
        if self.identity.len() != 64 || !self.identity.is_ascii() {
            return Err(bad());
        }
        for (i, b) in seed.iter_mut().enumerate() {
            *b = u8::from_str_radix(&self.identity[2 * i..2 * i + 2], 16).map_err(|_| bad())?;
        }
        let identity = IdentityKey::from_seed(&seed);
        if identity.verifying_key().address() != account {
            return Err(Error::WrongAccount(account));
        }
        Ok(identity)
    }
}

/// A password as it is used: without spaces around it, which phone keyboards
/// add, and with accents in one form (Unicode NFC), which systems write
/// differently.
fn canonical(password: &str) -> Zeroizing<String> {
    Zeroizing::new(password.trim().nfc().collect())
}

/// Whether a password is long enough for a new backup.
pub fn long_enough(password: &str) -> bool {
    canonical(password).chars().count() >= MIN_PASSWORD
}

/// A password that cannot be guessed: five groups of four characters, 99 bits.
pub fn suggest_password() -> Result<String> {
    let mut letters = Vec::with_capacity(20);
    while letters.len() < 20 {
        for b in random::<32>()? {
            // 248 = 8 × 31: every character is equally likely.
            if b < 248 && letters.len() < 20 {
                letters.push(LETTERS[b as usize % LETTERS.len()] as char);
            }
        }
    }
    let groups: Vec<String> = letters.chunks(4).map(|c| c.iter().collect()).collect();
    Ok(groups.join("-"))
}

pub(crate) fn seal_with(
    contents: &Contents,
    password: &str,
    cost: Cost,
    salt: [u8; 16],
    nonce: [u8; 12],
) -> Result<Vec<u8>> {
    let json = Zeroizing::new(
        serde_json::to_vec(contents).map_err(|_| Error::BadFormat("account backup"))?,
    );
    let len = (4 + json.len()).next_multiple_of(BLOCK);
    if HEADER_LEN + len + 16 > MAX_LEN {
        return Err(Error::BadLength);
    }
    // With the whole capacity from the start, no copy is left behind.
    let mut plain = Zeroizing::new(Vec::with_capacity(len));
    plain.extend_from_slice(&(json.len() as u32).to_be_bytes());
    plain.extend_from_slice(&json);
    plain.resize(len, 0);
    let head = prefix(MAGIC, SUITE);
    encrypt(
        &head,
        &plain,
        canonical(password).as_bytes(),
        cost,
        salt,
        nonce,
    )
}

/// Encrypts `contents` under `password` (at least [`MIN_PASSWORD`] characters)
/// with [`Cost::DEFAULT`] and fresh salt and nonce.
pub fn seal(contents: &Contents, password: &str) -> Result<Vec<u8>> {
    if !long_enough(password) {
        return Err(Error::ShortPassword);
    }
    seal_with(contents, password, Cost::DEFAULT, random()?, random()?)
}

/// Opens an account backup with its password.
pub fn open(backup: &[u8], password: &str) -> Result<Contents> {
    let bad = || Error::BadFormat("account backup");
    check_prefix(backup, MAGIC, SUITE, "account backup")?;
    let sealed = backup.len().saturating_sub(HEADER_LEN + 16);
    if backup.len() > MAX_LEN || sealed == 0 || !sealed.is_multiple_of(BLOCK) {
        return Err(Error::BadLength);
    }
    let plain = decrypt(backup, 7, canonical(password).as_bytes())?;
    let len = u32::from_be_bytes(plain[..4].try_into().expect("a block is longer")) as usize;
    let json = plain[4..].get(..len).ok_or_else(bad)?;
    let contents: Contents = serde_json::from_slice(json).map_err(|_| bad())?;
    if contents.version != VERSION {
        return Err(bad());
    }
    contents.identity()?;
    Ok(contents)
}
