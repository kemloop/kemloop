//! `kemloop`: command-line tool.
//!
//! File encryption (the port of the original encryption tool, phase 0) and, from
//! phase 1, accounts, sending and collecting through mailbox nodes, and verification
//! of Kemloop objects.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use client_core::{Account, MailboxClient};
use conversations::{hex_id, Event, Participant};
use pq_crypto::{envelope, PublicKey, SecretKey};

#[derive(Parser)]
#[command(
    name = "kemloop",
    version,
    about = "Kemloop post-quantum tools (pre-alpha, not audited)"
)]
struct Cli {
    /// Account directory (default: $KEMLOOP_HOME, or ~/.kemloop).
    #[arg(long, global = true)]
    home: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a new ML-KEM-768 key pair: NAME.sk (secret) and NAME.pk (public).
    Keygen {
        /// Path prefix for the two key files.
        name: PathBuf,
    },
    /// Print the SHA3-256 fingerprint of a public key, to compare out of band.
    Fingerprint {
        /// Public key file (.pk).
        public_key: PathBuf,
    },
    /// Encrypt a file to a public key (ML-KEM-768 + HKDF-SHA256 + AES-256-GCM).
    Encrypt {
        /// Recipient's public key file (.pk).
        #[arg(long)]
        to: PathBuf,
        /// File to encrypt, or "-" for standard input.
        input: PathBuf,
        /// Where to write the envelope, or "-" for standard output.
        output: PathBuf,
    },
    /// Decrypt an envelope with a secret key.
    Decrypt {
        /// Secret key file (.sk).
        #[arg(long)]
        key: PathBuf,
        /// Envelope to decrypt, or "-" for standard input.
        input: PathBuf,
        /// Where to write the plaintext, or "-" for standard output.
        output: PathBuf,
    },
    /// Manage this account's identity (ML-DSA-65).
    Identity {
        #[command(subcommand)]
        action: IdentityAction,
    },
    /// Create a one-time receive key and write its public part, to give to a sender.
    ReceiveKey {
        /// Where to write the public key (.pk).
        out: PathBuf,
    },
    /// Send a file to someone through mailbox nodes; writes the signed receipt.
    Send {
        /// Recipient address (kem1…).
        #[arg(long)]
        to: String,
        /// Recipient's receive key (.pk), from `kemloop receive-key`.
        #[arg(long)]
        key: PathBuf,
        /// A mailbox node, `/…/p2p/<peer id>` (repeatable).
        #[arg(long = "node", required = true)]
        nodes: Vec<libp2p::Multiaddr>,
        /// Where to write the receipt (.klrc), to give to the recipient.
        #[arg(long)]
        receipt: PathBuf,
        /// File to send.
        input: PathBuf,
    },
    /// Collect a packet addressed to this account, using the sender's receipt.
    Collect {
        /// The receipt (.klrc).
        receipt: PathBuf,
        /// A mailbox node, `/…/p2p/<peer id>` (repeatable).
        #[arg(long = "node", required = true)]
        nodes: Vec<libp2p::Multiaddr>,
        /// Where to write the file.
        #[arg(long)]
        out: PathBuf,
    },
    /// Check and print a Kemloop object: receipt (.klrc), attestation (.klat), fragment, key.
    Verify {
        /// The file to check.
        file: PathBuf,
    },
    /// Conversations (MLS, spec/06). Each command reads and writes conversation
    /// frames (.klcm) as files; carry them with `send` and `collect`.
    Chat {
        #[command(subcommand)]
        action: ChatAction,
    },
}

#[derive(Subcommand)]
enum ChatAction {
    /// Write a key package, to give to someone who will add you to a conversation.
    KeyPackage {
        /// Output file (.klcm). Each key package can be used once.
        #[arg(long)]
        out: PathBuf,
    },
    /// Start a conversation with only you in it; prints its id.
    Create,
    /// List your conversations and their members.
    List,
    /// Add people to a conversation from their key packages.
    Add {
        /// Conversation id (hex).
        id: String,
        /// Key packages (.klcm) of the people to add.
        #[arg(required = true)]
        key_packages: Vec<PathBuf>,
        /// Where to write the commit, for the existing members.
        #[arg(long)]
        commit: PathBuf,
        /// Where to write the welcome, for the new members.
        #[arg(long)]
        welcome: PathBuf,
    },
    /// Join a conversation from a welcome; prints its id.
    Join {
        /// The welcome (.klcm).
        welcome: PathBuf,
    },
    /// Remove people from a conversation.
    Remove {
        /// Conversation id (hex).
        id: String,
        /// Addresses (kem1…) to remove.
        #[arg(required = true)]
        addresses: Vec<String>,
        /// Where to write the commit, for every member including the removed ones.
        #[arg(long)]
        out: PathBuf,
    },
    /// Encrypt a message for a conversation's members.
    Send {
        /// Conversation id (hex).
        id: String,
        /// The message text.
        text: String,
        /// Where to write the message frame, for every other member.
        #[arg(long)]
        out: PathBuf,
    },
    /// Process a message or commit frame and print what it says.
    Receive {
        /// The frame (.klcm).
        frame: PathBuf,
    },
}

#[derive(Subcommand)]
enum IdentityAction {
    /// Create a new account.
    New,
    /// Show the address and the key fingerprint, to compare in person.
    Show,
    /// Write the identity public key (KLVK) to a file.
    Export {
        /// Output file.
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("kemloop: {e}");
            ExitCode::FAILURE
        }
    }
}

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn home(cli_home: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(h) = cli_home.or_else(|| std::env::var_os("KEMLOOP_HOME").map(PathBuf::from)) {
        return Ok(h);
    }
    let base = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or("cannot find the home directory; pass --home")?;
    Ok(PathBuf::from(base).join(".kemloop"))
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn runtime() -> Result<tokio::runtime::Runtime> {
    Ok(tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?)
}

fn verify(bytes: &[u8]) -> Result<()> {
    match bytes.get(..4) {
        Some(b"KLRC") => {
            let r = packet::SignedReceipt::from_bytes(bytes)?;
            let x = &r.receipt;
            println!("receipt: signature valid");
            println!("  sender:        {}", x.sender());
            println!("  recipient:     {}", x.recipient);
            println!("  packet id:     {}", hex::encode(x.packet_id));
            println!("  fragment root: {}", hex::encode(x.fragment_root));
            println!(
                "  size:          {} bytes, k = {}, n = {}",
                x.envelope_len, x.params.k, x.params.n
            );
            println!("  created at:    {} (Unix seconds)", x.created_at);
            println!("  expires at:    {} (Unix seconds)", x.expires_at);
            println!("  digest:        {}", hex::encode(r.digest()));
        }
        Some(b"KLAT") => {
            let a = packet::Attestation::from_bytes(bytes)?;
            println!("attestation: signature valid");
            println!("  kind:    {:?}", a.kind);
            println!("  subject: {}", hex::encode(a.subject));
            println!("  receipt: {}", hex::encode(a.receipt));
            println!("  signer:  {}", a.signer());
            println!("  time:    {} (Unix seconds)", a.time);
        }
        Some(b"KLFR") => {
            let f = packet::Fragment::from_bytes(bytes)?;
            println!(
                "fragment {} of {} (any {} rebuild the packet)",
                f.index, f.params.n, f.params.k
            );
            println!("  packet id: {}", hex::encode(f.packet_id));
            println!("  (check it against a receipt's fragment root to trust it)");
        }
        Some(b"KLVK") => {
            let vk = pq_crypto::VerifyingKey::from_bytes(bytes)?;
            println!("identity public key");
            println!("  address:     {}", vk.address());
            println!("  fingerprint: {}", hex::encode(vk.fingerprint()));
        }
        Some(b"KLPK") => {
            let pk = PublicKey::from_bytes(bytes)?;
            println!("receive (encryption) public key");
            println!("  fingerprint: {}", hex::encode(pk.fingerprint()));
        }
        _ => return Err("not a Kemloop object this tool can check".into()),
    }
    Ok(())
}

fn run(cli: Cli) -> Result<()> {
    let home_dir = cli.home;
    match cli.command {
        Command::Keygen { name } => {
            let sk = SecretKey::generate()?;
            let sk_path = with_suffix(&name, "sk");
            let pk_path = with_suffix(&name, "pk");
            write_new_secret(&sk_path, &sk.to_bytes())?;
            write_new(&pk_path, &sk.public_key().to_bytes())?;
            eprintln!("secret key: {} (keep it private)", sk_path.display());
            eprintln!("public key: {}", pk_path.display());
            println!("{}", hex::encode(sk.public_key().fingerprint()));
        }
        Command::Fingerprint { public_key } => {
            let pk = PublicKey::from_bytes(&fs::read(public_key)?)?;
            println!("{}", hex::encode(pk.fingerprint()));
        }
        Command::Encrypt { to, input, output } => {
            let pk = PublicKey::from_bytes(&fs::read(to)?)?;
            let sealed = envelope::seal(&pk, &read_input(&input)?, b"")?;
            write_output(&output, &sealed)?;
        }
        Command::Decrypt { key, input, output } => {
            let sk = SecretKey::from_bytes(&fs::read(key)?)?;
            let opened = envelope::open(&sk, &read_input(&input)?, b"")?;
            write_output(&output, &opened)?;
        }
        Command::Identity { action } => {
            let dir = home(home_dir)?;
            let account = match action {
                IdentityAction::New => {
                    let a = Account::create(&dir)?;
                    eprintln!("account created in {}", dir.display());
                    a
                }
                IdentityAction::Show => Account::open(&dir)?,
                IdentityAction::Export { out } => {
                    let a = Account::open(&dir)?;
                    write_new(&out, &a.verifying_key().to_bytes())?;
                    a
                }
            };
            println!("address:     {}", account.address());
            println!(
                "fingerprint: {}",
                hex::encode(account.verifying_key().fingerprint())
            );
        }
        Command::ReceiveKey { out } => {
            let account = Account::open(&home(home_dir)?)?;
            let pk = account.new_receive_key()?;
            write_new(&out, &pk.to_bytes())?;
            println!("{}", hex::encode(pk.fingerprint()));
        }
        Command::Send {
            to,
            key,
            nodes,
            receipt,
            input,
        } => {
            let account = Account::open(&home(home_dir)?)?;
            let recipient: pq_crypto::Address = to.parse()?;
            let pk = PublicKey::from_bytes(&fs::read(key)?)?;
            let data = read_input(&input)?;
            let sent = runtime()?.block_on(async {
                let client = MailboxClient::connect(&nodes).await?;
                Ok::<_, Box<dyn std::error::Error>>(
                    account.send(&client, recipient, &pk, &data, now()).await?,
                )
            })?;
            write_new(&receipt, &sent.receipt.to_bytes())?;
            eprintln!(
                "sent: {} fragments on {} nodes; give {} to the recipient",
                sent.placement.holders.len(),
                sent.placement.nodes().len(),
                receipt.display()
            );
            println!("{}", hex::encode(sent.receipt.receipt.packet_id));
        }
        Command::Collect {
            receipt,
            nodes,
            out,
        } => {
            let account = Account::open(&home(home_dir)?)?;
            let r = packet::SignedReceipt::from_bytes(&fs::read(receipt)?)?;
            let got = runtime()?.block_on(async {
                let client = MailboxClient::connect(&nodes).await?;
                Ok::<_, Box<dyn std::error::Error>>(account.collect(&client, &r, now()).await?)
            })?;
            write_new(&out, &got.data)?;
            eprintln!(
                "collected {} bytes from {}; {} nodes deleted their fragments",
                got.data.len(),
                r.receipt.sender(),
                got.nodes_confirmed
            );
        }
        Command::Verify { file } => verify(&fs::read(file)?)?,
        Command::Chat { action } => chat(&home(home_dir)?, action)?,
    }
    Ok(())
}

/// Where the conversation state is kept, next to the identity key.
const CHAT_STATE: &str = "conversations.klcs";

fn chat(dir: &Path, action: ChatAction) -> Result<()> {
    let account = Account::open(dir)?;
    let state_path = dir.join(CHAT_STATE);
    let me = match fs::read(&state_path) {
        Ok(state) => Participant::from_state(account.identity_key(), &state)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => Participant::new(account.identity_key())?,
        Err(e) => return Err(e.into()),
    };
    let id = |s: &str| hex::decode(s).map_err(|_| "conversation id must be hexadecimal");
    match action {
        ChatAction::KeyPackage { out } => {
            write_new(&out, &me.key_package()?)?;
            eprintln!("key package for {}: {}", me.address(), out.display());
        }
        ChatAction::Create => println!("{}", hex_id(&me.create()?.id())),
        ChatAction::List => {
            for c in me.conversations() {
                let members = me.conversation(&c)?.members();
                println!("{}  ({} members)", hex_id(&c), members.len());
                for m in members {
                    let you = if m == me.address() { "  (you)" } else { "" };
                    println!("  {m}{you}");
                }
            }
        }
        ChatAction::Add {
            id: c,
            key_packages,
            commit,
            welcome,
        } => {
            let kps = key_packages
                .iter()
                .map(fs::read)
                .collect::<io::Result<Vec<_>>>()?;
            let mut conv = me.conversation(&id(&c)?)?;
            let (cm, wl) = conv.add(&me, &kps)?;
            write_new(&commit, &cm)?;
            write_new(&welcome, &wl)?;
            eprintln!(
                "added {}; send {} to the new members and {} to the others",
                kps.len(),
                welcome.display(),
                commit.display()
            );
        }
        ChatAction::Join { welcome } => {
            let conv = me.join(&fs::read(welcome)?)?;
            println!("{}", hex_id(&conv.id()));
            for m in conv.members() {
                eprintln!("  member {m}");
            }
        }
        ChatAction::Remove {
            id: c,
            addresses,
            out,
        } => {
            let who = addresses
                .iter()
                .map(|a| a.parse())
                .collect::<std::result::Result<Vec<pq_crypto::Address>, _>>()?;
            let commit = me.conversation(&id(&c)?)?.remove(&me, &who)?;
            write_new(&out, &commit)?;
            eprintln!(
                "removed {}; send {} to every member, removed ones included",
                who.len(),
                out.display()
            );
        }
        ChatAction::Send { id: c, text, out } => {
            let frame = me.conversation(&id(&c)?)?.send(&me, text.as_bytes())?;
            write_new(&out, &frame)?;
        }
        ChatAction::Receive { frame } => match me.receive(&fs::read(frame)?)? {
            (c, Event::Message { from, body }) => {
                println!(
                    "[{}] {from}: {}",
                    hex_id(&c),
                    String::from_utf8_lossy(&body)
                );
            }
            (c, Event::Membership { added, removed }) => {
                for a in added {
                    println!("[{}] added {a}", hex_id(&c));
                }
                for a in removed {
                    println!("[{}] removed {a}", hex_id(&c));
                }
            }
            (c, Event::Removed) => println!("[{}] you were removed", hex_id(&c)),
        },
    }
    save_secret(&state_path, &me.state()?)?;
    Ok(())
}

/// Replaces a file atomically (write a temporary file, then rename), readable
/// only by the owner on Unix.
fn save_secret(path: &Path, data: &[u8]) -> io::Result<()> {
    let tmp = with_suffix(path, "tmp");
    let _ = fs::remove_file(&tmp);
    write_new_secret(&tmp, data)?;
    OpenOptions::new().write(true).open(&tmp)?.sync_all()?;
    fs::rename(&tmp, path)
}

fn with_suffix(name: &Path, ext: &str) -> PathBuf {
    let mut s = name.as_os_str().to_owned();
    s.push(".");
    s.push(ext);
    PathBuf::from(s)
}

fn read_input(path: &Path) -> io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    if path.as_os_str() == "-" {
        io::stdin().read_to_end(&mut buf)?;
    } else {
        File::open(path)?.read_to_end(&mut buf)?;
    }
    Ok(buf)
}

fn write_output(path: &Path, data: &[u8]) -> io::Result<()> {
    if path.as_os_str() == "-" {
        io::stdout().write_all(data)
    } else {
        fs::write(path, data)
    }
}

/// Creates a new file, refusing to overwrite an existing one.
fn write_new(path: &Path, data: &[u8]) -> io::Result<()> {
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?
        .write_all(data)
}

/// Like [`write_new`], but readable only by the owner on Unix.
fn write_new_secret(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts.open(path)?.write_all(data)
}
