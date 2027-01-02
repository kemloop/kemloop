//! A local account: keys on disk, and the send and collect flows.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::arrival::{Arrival, Opener};
use crate::recovered::Recovered;
use mailbox_node::client::{params_for, ClientError, Placement};
use mailbox_node::Client;
use packet::sealed::InboxKind;
use packet::{fragment, Attestation, AttestationKind, Claim, Receipt, SignedReceipt};
use pq_crypto::{
    envelope, Address, DeviceCertificate, IdentityKey, PublicKey, SecretKey, VerifyingKey,
};

/// Account errors.
#[derive(Debug, thiserror::Error)]
pub enum AccountError {
    /// File system error.
    #[error("{0}: {1}")]
    Io(PathBuf, io::Error),
    /// The directory already holds an account.
    #[error("an account already exists in {0}")]
    Exists(PathBuf),
    /// No account in the directory.
    #[error("no account in {0} (create one with `kemloop identity new`)")]
    Missing(PathBuf),
    /// A key or object failed to parse, verify or encrypt.
    #[error(transparent)]
    Crypto(#[from] pq_crypto::Error),
    /// A packet operation failed.
    #[error(transparent)]
    Packet(#[from] packet::Error),
    /// The mailbox network failed.
    #[error(transparent)]
    Network(#[from] ClientError),
    /// The receipt is not addressed to this account.
    #[error("this receipt is addressed to {0}, not to this account")]
    NotForMe(Address),
    /// The receive key named by the receipt is not (or no longer) held.
    #[error("receive key {0} is not held by this account (already collected?)")]
    UnknownReceiveKey(String),
    /// The operation needs the account's identity key, which this linked device does not hold.
    #[error("this is a linked device; run this on the device that holds the identity key")]
    NotPrimary,
    /// A linked device has no certificate yet.
    #[error(
        "this device is not linked yet (install the certificate with `kemloop device install`)"
    )]
    NotLinked,
    /// A device certificate is for another device key.
    #[error("this certificate is for another device")]
    WrongDevice,
    /// A conversation operation failed.
    #[error(transparent)]
    Conversation(#[from] conversations::Error),
    /// The contact has no keys published right now (none of their devices has been online).
    #[error("{0} cannot be reached yet: none of their devices has published keys")]
    Unreachable(Address),
}

pub(crate) type Result<T> = std::result::Result<T, AccountError>;

pub(crate) fn io_err(path: &Path) -> impl FnOnce(io::Error) -> AccountError + '_ {
    move |e| AccountError::Io(path.to_path_buf(), e)
}

/// Writes a new file readable only by its owner (on Unix); never overwrites.
pub(crate) fn write_secret(path: &Path, data: &[u8]) -> Result<()> {
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts.open(path)
        .and_then(|mut f| f.write_all(data))
        .map_err(io_err(path))
}

/// The result of [`Account::send`].
#[derive(Debug)]
pub struct Sent {
    /// The signed receipt, to give to the recipient.
    pub receipt: SignedReceipt,
    /// Where each fragment went.
    pub placement: Placement,
}

/// The result of [`Account::collect`].
#[derive(Debug)]
pub struct Collected {
    /// The decrypted file.
    pub data: Vec<u8>,
    /// The `collected` attestation (kept for the chain). None for a sealed
    /// packet: it would say whose it was.
    pub attestation: Option<Attestation>,
    /// How many nodes deleted what they had of it.
    pub nodes_confirmed: usize,
}

/// An account stored in a directory, on the device that holds the identity key:
///
/// ```text
/// <dir>/identity.klik            ML-DSA-65 identity secret key (KLIK)
/// <dir>/receive/<fp>.klsk        ML-KEM-768 receive secret keys, one per fingerprint
/// <dir>/last/                    last-resort keys (see `last_resort.rs`)
/// <dir>/incoming/                packets that the app has not saved yet (see `incoming.rs`)
/// <dir>/missing/                 announced packets that no node had yet (see `missing.rs`)
/// <dir>/attestations/<id>.klat   collected attestations, kept for the chain
/// <dir>/collected/<id>           sealed packets collected, until they expire
/// <dir>/sealed.klss              the secrets of sealed inboxes (see `inboxes.rs`)
/// <dir>/recovered                for a while after a recovery (see [`Account::restore`])
/// ```
///
/// or on a linked device (ADR 0009), which holds its own key and a certificate
/// for it instead of the identity key:
///
/// ```text
/// <dir>/device.klik              ML-DSA-65 device secret key (KLIK)
/// <dir>/device.kldc              device certificate signed by the identity key (KLDC)
/// <dir>/receive/, <dir>/attestations/   as above
/// ```
///
/// On a linked device, receipts and attestations are signed with the device key
/// (spec/01 §6 open point: tying them to the account comes in phase 3).
pub struct Account {
    dir: PathBuf,
    identity: IdentityKey,
    certificate: Option<DeviceCertificate>,
}

impl Account {
    /// Creates a new account in `dir` (created if needed).
    pub fn create(dir: &Path) -> Result<Self> {
        let path = dir.join("identity.klik");
        if path.exists() {
            return Err(AccountError::Exists(dir.to_path_buf()));
        }
        fs::create_dir_all(dir.join("receive")).map_err(io_err(dir))?;
        fs::create_dir_all(dir.join("attestations")).map_err(io_err(dir))?;
        let identity = IdentityKey::generate()?;
        write_secret(&path, &identity.to_bytes())?;
        Ok(Self {
            dir: dir.to_path_buf(),
            identity,
            certificate: None,
        })
    }

    /// Restores an account in `dir` (created if needed) from an identity key
    /// recovered from another device, a backup or shares (spec/09). Refuses a
    /// directory that already holds an identity or a device key.
    ///
    /// The device that had the key before may have left one-time keys on the
    /// nodes that nobody can use any more. The next checks of the inbox take
    /// them away, before contacts write to them.
    pub fn restore(dir: &Path, identity: IdentityKey) -> Result<Self> {
        if dir.join("identity.klik").exists() || dir.join("device.klik").exists() {
            return Err(AccountError::Exists(dir.to_path_buf()));
        }
        fs::create_dir_all(dir.join("receive")).map_err(io_err(dir))?;
        fs::create_dir_all(dir.join("attestations")).map_err(io_err(dir))?;
        Recovered::start(dir)?;
        write_secret(&dir.join("identity.klik"), &identity.to_bytes())?;
        Ok(Self {
            dir: dir.to_path_buf(),
            identity,
            certificate: None,
        })
    }

    /// Creates a new device key in `dir`, for a device that will be linked to
    /// an existing account. Returns the device's public key, to give to the
    /// device holding the identity key (its fingerprint goes in the QR code).
    pub fn create_device(dir: &Path) -> Result<VerifyingKey> {
        if dir.join("identity.klik").exists() || dir.join("device.klik").exists() {
            return Err(AccountError::Exists(dir.to_path_buf()));
        }
        fs::create_dir_all(dir.join("receive")).map_err(io_err(dir))?;
        fs::create_dir_all(dir.join("attestations")).map_err(io_err(dir))?;
        let key = IdentityKey::generate()?;
        write_secret(&dir.join("device.klik"), &key.to_bytes())?;
        Ok(key.verifying_key())
    }

    /// Stores the certificate that links this device to its account.
    pub fn install_certificate(dir: &Path, certificate: &DeviceCertificate) -> Result<()> {
        let key = Self::read_key(dir, "device.klik")?;
        if certificate.device_key() != &key.verifying_key() {
            return Err(AccountError::WrongDevice);
        }
        let path = dir.join("device.kldc");
        if path.exists() {
            return Err(AccountError::Exists(dir.to_path_buf()));
        }
        write_secret(&path, &certificate.to_bytes())
    }

    fn read_key(dir: &Path, name: &str) -> Result<IdentityKey> {
        let path = dir.join(name);
        let bytes = fs::read(&path).map_err(|e| match e.kind() {
            io::ErrorKind::NotFound => AccountError::Missing(dir.to_path_buf()),
            _ => AccountError::Io(path.clone(), e),
        })?;
        Ok(IdentityKey::from_bytes(&bytes)?)
    }

    /// Opens the account in `dir`: the identity key, or a linked device.
    pub fn open(dir: &Path) -> Result<Self> {
        if !dir.join("identity.klik").exists() && dir.join("device.klik").exists() {
            let identity = Self::read_key(dir, "device.klik")?;
            let path = dir.join("device.kldc");
            let bytes = fs::read(&path).map_err(|e| match e.kind() {
                io::ErrorKind::NotFound => AccountError::NotLinked,
                _ => AccountError::Io(path.clone(), e),
            })?;
            let certificate = DeviceCertificate::from_bytes(&bytes)?;
            if certificate.device_key() != &identity.verifying_key() {
                return Err(AccountError::WrongDevice);
            }
            return Ok(Self {
                dir: dir.to_path_buf(),
                identity,
                certificate: Some(certificate),
            });
        }
        Ok(Self {
            dir: dir.to_path_buf(),
            identity: Self::read_key(dir, "identity.klik")?,
            certificate: None,
        })
    }

    /// The key this device signs with: the identity key, or on a linked
    /// device its device key. Treat it as the account itself.
    pub fn identity_key(&self) -> &IdentityKey {
        &self.identity
    }

    /// The certificate of this device, if it is a linked device.
    pub fn device_certificate(&self) -> Option<&DeviceCertificate> {
        self.certificate.as_ref()
    }

    /// Certifies another device's key for this account (only on the device
    /// that holds the identity key).
    pub fn certify_device(&self, device_key: &VerifyingKey, now: u64) -> Result<DeviceCertificate> {
        if self.certificate.is_some() {
            return Err(AccountError::NotPrimary);
        }
        Ok(DeviceCertificate::issue(&self.identity, device_key, now)?)
    }

    /// The account's identity public key.
    pub fn verifying_key(&self) -> VerifyingKey {
        match &self.certificate {
            Some(c) => c.account_key().clone(),
            None => self.identity.verifying_key(),
        }
    }

    /// The account address (`kem1…`), the same on every device.
    pub fn address(&self) -> Address {
        self.verifying_key().address()
    }

    /// Creates a one-time receive key and returns its public part, to give to a sender.
    pub fn new_receive_key(&self) -> Result<PublicKey> {
        let sk = SecretKey::generate()?;
        let pk = sk.public_key();
        let path = self.receive_key_path(&pk.fingerprint());
        write_secret(&path, &sk.to_bytes())?;
        Ok(pk)
    }

    /// The account directory.
    pub(crate) fn dir(&self) -> &Path {
        &self.dir
    }

    /// Whether the secret part of receive key `fingerprint` is still held.
    pub fn holds_receive_key(&self, fingerprint: &[u8; 32]) -> bool {
        self.receive_key_path(fingerprint).exists() || self.last_receive_key(fingerprint).is_some()
    }

    fn attestation_path(&self, packet_id: &[u8; 32]) -> PathBuf {
        self.dir
            .join("attestations")
            .join(format!("{}.klat", hex::encode(packet_id)))
    }

    /// Whether this device already collected a packet. A last-resort key stays
    /// after that, so holding the key does not tell.
    pub(crate) fn has_collected(&self, packet_id: &[u8; 32]) -> bool {
        self.attestation_path(packet_id).exists() || self.collected_claim(packet_id).is_some()
    }

    pub(crate) fn receive_key_path(&self, fingerprint: &[u8; 32]) -> PathBuf {
        self.dir
            .join("receive")
            .join(format!("{}.klsk", hex::encode(fingerprint)))
    }

    /// Encrypts `data` to `receive_key`, fragments it for the current network, signs the
    /// receipt and stores the fragments on mailbox nodes.
    pub async fn send(
        &self,
        client: &Client,
        recipient: Address,
        receive_key: &PublicKey,
        data: &[u8],
        now: u64,
    ) -> Result<Sent> {
        let env = envelope::seal(receive_key, data, b"")?;
        let params = params_for(client.nodes().await?.len());
        let f = fragment(&env, params)?;
        let receipt = Receipt::for_packet(
            self.identity.verifying_key(),
            recipient,
            receive_key.fingerprint(),
            &f,
            params,
            env.len() as u64,
            now,
        )
        .sign(&self.identity)?;
        let placement = client.send(&receipt, &f.fragments).await?;
        Ok(Sent { receipt, placement })
    }

    /// Collects the packet described by `receipt`: fetches, checks and opens it, deletes
    /// the one-time receive key, and confirms collection to the nodes.
    pub async fn collect(
        &self,
        client: &Client,
        receipt: &SignedReceipt,
        now: u64,
    ) -> Result<Collected> {
        let arrival = Arrival::Signed(Box::new(receipt.clone()));
        self.collect_and(client, &arrival, now, |_| Ok(())).await
    }

    /// [`Account::collect`], calling `save` with the data before anything that
    /// is needed to read it again is deleted.
    pub(crate) async fn collect_and(
        &self,
        client: &Client,
        arrival: &Arrival,
        now: u64,
        save: impl FnOnce(&[u8]) -> Result<()>,
    ) -> Result<Collected> {
        let opener = self.opener(arrival)?;
        let info = arrival.info();
        let (env, holders) = client.fetch(&info).await?;
        let (data, claim) = Self::open_arrival(arrival, &opener, &env)?;
        save(&data)?;
        // Forward secrecy: the receive key is used once. A last-resort key is
        // not in that file, and stays.
        if let Opener::Key(_, path) = &opener {
            if path.exists() {
                fs::remove_file(path).map_err(io_err(path))?;
            }
        }
        let (attestation, nodes_confirmed) = match (arrival, claim) {
            (Arrival::Signed(receipt), _) => {
                let attestation = Attestation::sign(
                    &self.identity,
                    AttestationKind::Collected,
                    info.packet_id,
                    receipt.digest(),
                    now,
                )?;
                let path = self.attestation_path(&info.packet_id);
                fs::write(&path, attestation.to_bytes()).map_err(io_err(&path))?;
                let nodes = client.confirm(&attestation, holders).await;
                (Some(attestation), nodes)
            }
            (Arrival::FirstContact(n) | Arrival::Conversation(_, n), claim) => {
                let claim = claim.unwrap_or_default();
                self.note_collected(&info, &claim)?;
                // The nodes that have the notice, too.
                let inbox = match n.kind {
                    InboxKind::Account => client.directory_nodes(&self.address()).await,
                    InboxKind::Conversation => client.inbox_nodes(&n.inbox).await,
                };
                let nodes: BTreeSet<_> = holders
                    .into_iter()
                    .chain(inbox.unwrap_or_default())
                    .collect();
                let claim = Claim {
                    packet_id: info.packet_id,
                    claim,
                };
                (None, client.claim(&claim, nodes).await)
            }
        };
        Ok(Collected {
            data,
            attestation,
            nodes_confirmed,
        })
    }
}
