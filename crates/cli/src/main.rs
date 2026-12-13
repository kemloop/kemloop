//! `kemloop`: command-line tool.
//!
//! Phase 0 provides the file-encryption commands (the port of the original
//! encryption tool). Identity, send, collect and node commands arrive in phase 1.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use pq_crypto::{envelope, PublicKey, SecretKey};

#[derive(Parser)]
#[command(
    name = "kemloop",
    version,
    about = "Kemloop post-quantum tools (pre-alpha, not audited)"
)]
struct Cli {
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

fn run(cli: Cli) -> Result<()> {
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
    }
    Ok(())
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
