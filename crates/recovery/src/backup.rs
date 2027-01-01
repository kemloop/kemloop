//! Layer 2: a passphrase backup of the identity key (`KLBK`, spec/09 §3).
//!
//! ```text
//! "KLBK" ‖ 0x01 ‖ 0x0501 ‖ address (20) ‖ m_kib u32 ‖ t u32 ‖ p u32 ‖ salt (16) ‖ nonce (12)
//!        ‖ AES-256-GCM(key, nonce, plaintext = identity seed (32), aad = all bytes before it)
//! key = Argon2id(passphrase, salt, memory m_kib KiB, t passes, p lanes, 32 bytes)   (RFC 9106, v0x13)
//! ```
//!
//! Total 123 bytes. The address is in clear, so the owner can tell which
//! account a file backs up; it is authenticated, and the recovered key must
//! match it.

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Key};

type Nonce = aes_gcm::aead::Nonce<Aes256Gcm>;

fn cipher(key: &[u8; 32]) -> Result<Aes256Gcm> {
    Ok(Aes256Gcm::new(
        &Key::<Aes256Gcm>::try_from(&key[..]).map_err(|_| Error::BadLength)?,
    ))
}

fn nonce(n: &[u8]) -> Result<Nonce> {
    Nonce::try_from(n).map_err(|_| Error::BadLength)
}
use argon2::{Algorithm, Argon2, Params, Version};
use pq_crypto::{Address, IdentityKey};
use zeroize::Zeroizing;

use crate::{check_prefix, prefix, random, Error, Result};

/// Magic bytes of a backup.
pub const MAGIC: [u8; 4] = *b"KLBK";
/// Suite: Argon2id (RFC 9106) + AES-256-GCM.
pub const SUITE: u16 = 0x0501;
/// Header length (everything before the ciphertext).
pub const HEADER_LEN: usize = 7 + 20 + PARAMETERS_LEN;
/// Cost, salt and nonce.
const PARAMETERS_LEN: usize = 12 + 16 + 12;
/// Total length of a backup.
pub const LEN: usize = HEADER_LEN + 32 + 16;

/// Argon2id cost parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    /// Memory in KiB.
    pub m_kib: u32,
    /// Passes.
    pub t: u32,
    /// Lanes.
    pub p: u32,
}

impl Cost {
    /// The default: 64 MiB, 3 passes, 4 lanes (RFC 9106 §4, second
    /// recommended option), about a second on a phone.
    pub const DEFAULT: Cost = Cost {
        m_kib: 65_536,
        t: 3,
        p: 4,
    };
    /// The least a new backup may use: 19 MiB, 2 passes, 1 lane (OWASP).
    pub const MINIMUM: Cost = Cost {
        m_kib: 19_456,
        t: 2,
        p: 1,
    };

    /// Whether a stored backup's parameters may be used to open it: bounded,
    /// so that a crafted file cannot make the device spend unbounded memory or time.
    fn openable(&self) -> bool {
        (8..=1_048_576).contains(&self.m_kib)
            && (1..=16).contains(&self.t)
            && (1..=16).contains(&self.p)
            && self.m_kib >= 8 * self.p
    }

    fn at_least_minimum(&self) -> bool {
        self.m_kib >= Self::MINIMUM.m_kib && self.t >= Self::MINIMUM.t && self.p >= 1
    }
}

fn derive(passphrase: &[u8], salt: &[u8], cost: Cost) -> Result<Zeroizing<[u8; 32]>> {
    let params =
        Params::new(cost.m_kib, cost.t, cost.p, Some(32)).map_err(|_| Error::BadParameters)?;
    let mut key = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(passphrase, salt, key.as_mut())
        .map_err(|_| Error::BadParameters)?;
    Ok(key)
}

/// `head ‖ cost ‖ salt ‖ nonce ‖ AES-256-GCM(Argon2id(passphrase), plain)`, with
/// everything before the ciphertext authenticated.
pub(crate) fn encrypt(
    head: &[u8],
    plain: &[u8],
    passphrase: &[u8],
    cost: Cost,
    salt: [u8; 16],
    nonce: [u8; 12],
) -> Result<Vec<u8>> {
    if !cost.openable() {
        return Err(Error::BadParameters);
    }
    let mut out = Vec::with_capacity(head.len() + PARAMETERS_LEN + plain.len() + 16);
    out.extend_from_slice(head);
    out.extend_from_slice(&cost.m_kib.to_be_bytes());
    out.extend_from_slice(&cost.t.to_be_bytes());
    out.extend_from_slice(&cost.p.to_be_bytes());
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    let key = derive(passphrase, &salt, cost)?;
    let ct = cipher(&key)?
        .encrypt(
            &self::nonce(&nonce)?,
            Payload {
                msg: plain,
                aad: &out,
            },
        )
        .map_err(|_| Error::Decryption)?;
    out.extend_from_slice(&ct);
    Ok(out)
}

/// Opens what [`encrypt`] made, whose `head` has `head_len` bytes.
pub(crate) fn decrypt(
    sealed: &[u8],
    head_len: usize,
    passphrase: &[u8],
) -> Result<Zeroizing<Vec<u8>>> {
    if sealed.len() < head_len + PARAMETERS_LEN + 16 {
        return Err(Error::BadLength);
    }
    let (aad, ct) = sealed.split_at(head_len + PARAMETERS_LEN);
    let fields = &aad[head_len..];
    let word = |i: usize| u32::from_be_bytes(fields[4 * i..4 * i + 4].try_into().unwrap());
    let cost = Cost {
        m_kib: word(0),
        t: word(1),
        p: word(2),
    };
    if !cost.openable() {
        return Err(Error::BadParameters);
    }
    let key = derive(passphrase, &fields[12..28], cost)?;
    let plain = cipher(&key)?
        .decrypt(&nonce(&fields[28..])?, Payload { msg: ct, aad })
        .map_err(|_| Error::Decryption)?;
    Ok(Zeroizing::new(plain))
}

pub(crate) fn seal_with(
    identity: &IdentityKey,
    passphrase: &[u8],
    cost: Cost,
    salt: [u8; 16],
    nonce: [u8; 12],
) -> Result<Vec<u8>> {
    let mut head = prefix(MAGIC, SUITE).to_vec();
    head.extend_from_slice(identity.verifying_key().address().as_bytes());
    encrypt(&head, identity.seed(), passphrase, cost, salt, nonce)
}

/// Encrypts the identity key under `passphrase` with `cost` (at least
/// [`Cost::MINIMUM`]; use [`Cost::DEFAULT`]) and fresh salt and nonce.
pub fn seal(identity: &IdentityKey, passphrase: &[u8], cost: Cost) -> Result<Vec<u8>> {
    if !cost.at_least_minimum() {
        return Err(Error::BadParameters);
    }
    seal_with(identity, passphrase, cost, random()?, random()?)
}

/// The account a backup belongs to, without opening it.
pub fn address(backup: &[u8]) -> Result<Address> {
    check_prefix(backup, MAGIC, SUITE, "backup")?;
    if backup.len() != LEN {
        return Err(Error::BadLength);
    }
    Ok(Address(backup[7..27].try_into().unwrap()))
}

/// Opens a backup with `passphrase`.
pub fn open(backup: &[u8], passphrase: &[u8]) -> Result<IdentityKey> {
    let account = address(backup)?;
    let seed = decrypt(backup, 27, passphrase)?;
    let seed: [u8; 32] = seed.as_slice().try_into().map_err(|_| Error::Decryption)?;
    let identity = IdentityKey::from_seed(&seed);
    if identity.verifying_key().address() != account {
        return Err(Error::WrongAccount(account));
    }
    Ok(identity)
}
