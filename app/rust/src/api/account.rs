//! The account on this phone.

use std::path::Path;

use client_core::Account;

use crate::outside::link_nodes;

pub use crate::api::contacts::{CoreError, ErrorCode};

/// What the app shows about the account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountInfo {
    /// The account address (`kem1…`), the same on every device.
    pub address: String,
    /// The identity key fingerprint, in groups of four hex digits, to compare in person.
    pub fingerprint: String,
    /// The link that adds this account as a contact; also the QR code content.
    pub contact_link: String,
    /// Whether this phone is a linked device rather than the holder of the identity key.
    pub linked_device: bool,
}

/// The prefix of contact links. The address follows the `#`, so it never
/// reaches the web server if the link is opened in a browser.
pub const CONTACT_LINK_PREFIX: &str = "https://kemloop.com/add#";

/// Splits a 32-byte fingerprint into groups of four hex digits.
pub(crate) fn grouped(fingerprint: &[u8; 32]) -> String {
    hex::encode(fingerprint)
        .as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).expect("hex is ASCII"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn info(account: &Account) -> AccountInfo {
    let address = account.address().to_string();
    AccountInfo {
        contact_link: format!("{CONTACT_LINK_PREFIX}{address}"),
        address,
        fingerprint: grouped(&account.verifying_key().fingerprint()),
        linked_device: account.device_certificate().is_some(),
    }
}

/// This account's contact link. With `outside`, it also names the nodes where
/// people in other homes can leave messages for it.
pub fn contact_link(dir: String, outside: bool) -> Result<String, CoreError> {
    let dir = Path::new(&dir);
    let mut link = info(&Account::open(dir)?).contact_link;
    if outside {
        let nodes = link_nodes(dir)?;
        if !nodes.is_empty() {
            link = format!("{link}&n={}", nodes.join(","));
        }
    }
    Ok(link)
}

/// Whether `dir` holds an account (identity key or linked device).
#[flutter_rust_bridge::frb(sync)]
pub fn has_account(dir: String) -> bool {
    let dir = Path::new(&dir);
    dir.join("identity.klik").exists() || dir.join("device.kldc").exists()
}

/// Creates a new account in `dir` (the app's private storage).
pub fn create_account(dir: String) -> Result<AccountInfo, CoreError> {
    Ok(info(&Account::create(Path::new(&dir))?))
}

/// Opens the account in `dir`.
pub fn load_account(dir: String) -> Result<AccountInfo, CoreError> {
    Ok(info(&Account::open(Path::new(&dir))?))
}

/// The version of the Rust core, shown in Settings.
#[flutter_rust_bridge::frb(sync)]
pub fn core_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

/// Called once by the generated Dart code when the library loads.
#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_and_load() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path().to_string_lossy().into_owned();
        assert!(!has_account(d.clone()));
        assert_eq!(load_account(d.clone()), Err(ErrorCode::NoAccount.into()));
        let a = create_account(d.clone()).unwrap();
        assert!(has_account(d.clone()));
        assert!(a.address.starts_with("kem1"));
        assert_eq!(
            a.contact_link,
            format!("{CONTACT_LINK_PREFIX}{}", a.address)
        );
        assert_eq!(a.fingerprint.len(), 64 + 15);
        assert!(!a.linked_device);
        assert_eq!(load_account(d.clone()).unwrap(), a);
        assert_eq!(create_account(d), Err(ErrorCode::AccountExists.into()));
    }
}
