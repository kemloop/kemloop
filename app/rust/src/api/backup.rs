//! The backup of the account: one file with a password (spec/09 §5), to go on
//! with the same account on another device.

use std::fs;
use std::path::Path;

use client_core::{Account, AccountError};
use recovery::account::{self as file, Contents};
use recovery::Error;
use serde::{Deserialize, Serialize};

use crate::api::account::{load_account, AccountInfo};
use crate::api::chats;
use crate::api::contacts::{CoreError, ErrorCode};
use crate::contacts::{now, write_atomic, Book, StoredContact};
use payments::wallet::Wallets;

/// What the last saved backup holds: `<account dir>/backup.json`.
const FILE: &str = "backup.json";

#[derive(Serialize, Deserialize)]
struct Saved {
    version: u32,
    at: u64,
    contacts: Vec<String>,
    wallets: Vec<u32>,
}

/// The last backup the user saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupState {
    /// Unix seconds.
    pub at: u64,
    /// There are contacts or wallets that it does not have.
    pub outdated: bool,
}

fn error(e: Error) -> CoreError {
    let code = match e {
        Error::Decryption => ErrorCode::WrongPassword,
        Error::ShortPassword => ErrorCode::ShortPassword,
        Error::BadFormat(_) | Error::BadLength | Error::BadParameters | Error::WrongAccount(_) => {
            ErrorCode::NotABackup
        }
        _ => ErrorCode::Storage,
    };
    CoreError {
        code,
        detail: e.to_string(),
    }
}

/// A password that nobody can guess, for who prefers not to invent one.
pub fn suggest_password() -> Result<String, CoreError> {
    file::suggest_password().map_err(error)
}

/// The content of a backup file with the account, the contacts and, if
/// `with_wallets`, the wallets. The caller saves it where the user says, and then
/// calls [`backup_saved`]. It takes a second or more.
pub fn make_backup(
    dir: String,
    wallet_dir: String,
    password: String,
    with_wallets: bool,
) -> Result<Vec<u8>, CoreError> {
    let dir = Path::new(&dir);
    let account = Account::open(dir)?;
    if account.device_certificate().is_some() {
        return Err(AccountError::NotPrimary.into());
    }
    let mut contents = Contents::new(account.identity_key(), now());
    let book = Book::load(dir)?;
    contents.blocked = book.blocked;
    contents.contacts = book
        .contacts
        .into_iter()
        .map(|c| file::Contact {
            name: c.name,
            address: c.address,
            added_at: c.added_at,
            nodes: c.nodes,
        })
        .collect();
    contents.chats = chats::people(dir)?;
    if with_wallets {
        let wallets = Wallets::open(Path::new(&wallet_dir))?;
        let current = wallets.list()?.iter().find(|w| w.current).map(|w| w.number);
        let keys = wallets.seeds()?.into_iter();
        contents.wallets = Some(file::Wallets {
            current: current.unwrap_or(0),
            chain: wallets.chain().map(str::to_owned),
            keys: keys
                .map(|(number, seed)| file::WalletKey { number, seed })
                .collect(),
            names: wallets.names().clone(),
        });
    }
    file::seal(&contents, &password).map_err(error)
}

fn contacts_now(dir: &Path) -> Result<Vec<String>, CoreError> {
    let book = Book::load(dir)?.contacts;
    Ok(book.into_iter().map(|c| c.address).collect())
}

fn wallets_now(wallet_dir: &str) -> Result<Vec<u32>, CoreError> {
    let list = Wallets::open(Path::new(wallet_dir))?.list()?;
    Ok(list.into_iter().map(|w| w.number).collect())
}

/// Remembers that the user saved the backup just made.
pub fn backup_saved(dir: String, wallet_dir: String, with_wallets: bool) -> Result<(), CoreError> {
    let dir = Path::new(&dir);
    let saved = Saved {
        version: 1,
        at: now(),
        contacts: contacts_now(dir)?,
        wallets: if with_wallets {
            wallets_now(&wallet_dir)?
        } else {
            Vec::new()
        },
    };
    remember(dir, &saved)
}

fn remember(dir: &Path, saved: &Saved) -> Result<(), CoreError> {
    let bytes = serde_json::to_vec(saved).map_err(CoreError::storage)?;
    write_atomic(dir, FILE, &bytes)
}

/// The last backup that was saved, if any.
pub fn backup_state(dir: String, wallet_dir: String) -> Result<Option<BackupState>, CoreError> {
    let dir = Path::new(&dir);
    let Some(saved) = fs::read(dir.join(FILE))
        .ok()
        .and_then(|b| serde_json::from_slice::<Saved>(&b).ok())
    else {
        return Ok(None);
    };
    let contacts = contacts_now(dir)?;
    let wallets = wallets_now(&wallet_dir)?;
    Ok(Some(BackupState {
        at: saved.at,
        outdated: contacts.iter().any(|c| !saved.contacts.contains(c))
            || wallets.iter().any(|w| !saved.wallets.contains(w)),
    }))
}

/// Puts the account of a backup file on this device, which has none. The people
/// with a chat are told, as soon as there is a connection, where to write now.
pub fn restore_account(
    dir: String,
    wallet_dir: String,
    backup: Vec<u8>,
    password: String,
) -> Result<AccountInfo, CoreError> {
    let path = Path::new(&dir);
    if crate::api::account::has_account(dir.clone()) {
        return Err(ErrorCode::AccountExists.into());
    }
    let contents = file::open(&backup, &password).map_err(error)?;
    let identity = contents.identity().map_err(error)?;
    // The identity goes last: until then there is no account, and everything can
    // be done again.
    fs::create_dir_all(path).map_err(CoreError::storage)?;
    if let Some(w) = &contents.wallets {
        let keys: Vec<_> = w.keys.iter().map(|k| (k.number, k.seed.clone())).collect();
        if !keys.is_empty() {
            Wallets::open(Path::new(&wallet_dir))?.restore(&keys, w.current, w.chain.as_deref())?;
        }
        let mut wallets = Wallets::open(Path::new(&wallet_dir))?;
        for (address, name) in &w.names {
            if let Ok(address) = address.parse() {
                wallets.set_name(&address, name)?;
            }
        }
    }
    let contacts = contents.contacts.iter().map(|c| StoredContact {
        name: c.name.clone(),
        address: c.address.clone(),
        added_at: c.added_at,
        nodes: c.nodes.clone(),
    });
    Book {
        version: 1,
        contacts: contacts.collect(),
        blocked: contents.blocked.clone(),
    }
    .save(path)?;
    chats::start_again(path, &contents.chats)?;
    remember(
        path,
        &Saved {
            version: 1,
            at: contents.created_at,
            contacts: contacts_now(path)?,
            wallets: if contents.wallets.is_some() {
                wallets_now(&wallet_dir)?
            } else {
                Vec::new()
            },
        },
    )?;
    Account::restore(path, identity)?;
    load_account(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::account::create_account;
    use crate::api::contacts::{add_contact, list_contacts};
    use crate::api::wallet::{create_wallet, list_wallets, name_wallet, wallet_names};

    const PASSWORD: &str = "contraseña larga";

    #[test]
    fn an_account_moves_in_a_file() {
        let root = tempfile::tempdir().unwrap();
        let at = |name: &str| root.path().join(name).to_string_lossy().into_owned();
        let (old, old_wallets) = (at("old"), at("old-wallets"));
        let me = create_account(old.clone()).unwrap();
        let bob = create_account(at("bob")).unwrap().address;
        add_contact(old.clone(), "Bob".into(), bob.clone()).unwrap();
        fs::create_dir(&old_wallets).unwrap();
        create_wallet(old_wallets.clone()).unwrap();
        let shop = pq_crypto::Address([7; 20]).to_string();
        name_wallet(old_wallets.clone(), shop.clone(), "Shop".into()).unwrap();
        let state = || backup_state(old.clone(), old_wallets.clone()).unwrap();
        assert_eq!(state(), None);

        let make = |password: &str, wallets: bool| {
            make_backup(old.clone(), old_wallets.clone(), password.into(), wallets)
        };
        assert_eq!(
            make("  short   ", true).unwrap_err().code,
            ErrorCode::ShortPassword
        );
        let backup = make(PASSWORD, true).unwrap();
        assert_eq!(state(), None, "it was not saved yet");
        backup_saved(old.clone(), old_wallets.clone(), true).unwrap();
        assert!(!state().unwrap().outdated);
        create_wallet(old_wallets.clone()).unwrap();
        assert!(state().unwrap().outdated);

        let restore = |name: &str, backup: &[u8], password: &str| {
            let wallets = at(&format!("{name}-wallets"));
            restore_account(at(name), wallets, backup.to_vec(), password.into())
        };
        let code = |r: Result<AccountInfo, CoreError>| r.unwrap_err().code;
        assert_eq!(
            code(restore("new", &backup, "contrasena larga")),
            ErrorCode::WrongPassword
        );
        assert_eq!(
            code(restore("new", b"a photo", PASSWORD)),
            ErrorCode::NotABackup
        );
        // The accent written as another system does, and a space at the end.
        let typed = "contrasen\u{303}a larga ";
        let account = restore("new", &backup, typed).unwrap();
        assert_eq!(account, me);
        let contacts = list_contacts(at("new")).unwrap();
        assert_eq!(contacts.len(), 1);
        assert_eq!((&*contacts[0].name, &contacts[0].address), ("Bob", &bob));
        let names = wallet_names(at("new-wallets")).unwrap();
        assert_eq!((&names[0].address, &*names[0].name), (&shop, "Shop"));
        let wallets = list_wallets(at("new-wallets")).unwrap();
        assert_eq!(
            wallets,
            list_wallets(old_wallets.clone()).unwrap()[..1]
                .iter()
                .cloned()
                .map(|mut w| {
                    w.current = true;
                    w
                })
                .collect::<Vec<_>>()
        );
        let state = backup_state(at("new"), at("new-wallets")).unwrap();
        assert!(!state.unwrap().outdated);
        assert_eq!(
            code(restore("new", &backup, PASSWORD)),
            ErrorCode::AccountExists
        );

        // Without the wallets, it says that they are missing.
        backup_saved(old.clone(), old_wallets.clone(), false).unwrap();
        let state = backup_state(old.clone(), old_wallets.clone()).unwrap();
        assert!(state.unwrap().outdated);
        let backup = make(PASSWORD, false).unwrap();
        restore("bare", &backup, PASSWORD).unwrap();
        assert_eq!(list_wallets(at("bare-wallets")).unwrap(), vec![]);
    }
}
