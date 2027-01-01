//! Contacts kept on this phone.

use std::path::Path;

use pq_crypto::Address;

use crate::api::account::CONTACT_LINK_PREFIX;
use crate::contacts::{self, Book, StoredContact};
use crate::outside::valid_nodes;

/// What went wrong, as a code the app turns into its own message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorCode {
    /// There is no account on this phone yet.
    NoAccount,
    /// An account already exists on this phone.
    AccountExists,
    /// The text is not a Kemloop contact link or address.
    InvalidContact,
    /// The link is this account's own.
    OwnAddress,
    /// The contact is already in the list.
    AlreadyAdded,
    /// The user blocked this person.
    Blocked,
    /// A contact needs a name.
    EmptyName,
    /// No contact with that address.
    UnknownContact,
    /// No network nodes are set, or the app is not connected yet.
    NoNetwork,
    /// The network could not be reached.
    Network,
    /// A network node address is not valid.
    InvalidNode,
    /// The contact has not been online yet, so they cannot be reached.
    Unreachable,
    /// No chat with that id, or you are no longer in it.
    UnknownChat,
    /// A message cannot be empty.
    EmptyMessage,
    /// The file has more bytes than can be sent.
    FileTooLarge,
    /// This computer's node could not start or answer.
    Node,
    /// No node that keeps the test chain answers.
    NoChain,
    /// Another test chain answers, not the one these wallets were used on.
    OtherChain,
    /// A payment was sent but not confirmed: it can still arrive.
    Unconfirmed,
    /// The wallet does not have the amount.
    NotEnough,
    /// The text is not the address of a wallet, or it is the paying wallet's own.
    InvalidWallet,
    /// The test chain refused the operation.
    Refused,
    /// The password does not open the backup, or the file was changed.
    WrongPassword,
    /// The password for a new backup has too few characters.
    ShortPassword,
    /// The file is not a backup of an account, or comes from a later version.
    NotABackup,
    /// Reading or writing the phone's storage failed, or another core error.
    Storage,
}

/// An error returned to the app (thrown as an exception in Dart).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreError {
    /// What went wrong.
    pub code: ErrorCode,
    /// Technical detail, for logs and bug reports; never shown as the main message.
    pub detail: String,
}

impl CoreError {
    pub(crate) fn new(code: ErrorCode) -> Self {
        Self {
            code,
            detail: String::new(),
        }
    }

    pub(crate) fn storage(detail: impl std::fmt::Display) -> Self {
        Self {
            code: ErrorCode::Storage,
            detail: detail.to_string(),
        }
    }
}

impl From<ErrorCode> for CoreError {
    fn from(code: ErrorCode) -> Self {
        Self::new(code)
    }
}

impl From<client_core::AccountError> for CoreError {
    fn from(e: client_core::AccountError) -> Self {
        match e {
            client_core::AccountError::Missing(_) => ErrorCode::NoAccount.into(),
            client_core::AccountError::Exists(_) => ErrorCode::AccountExists.into(),
            other => Self::storage(other),
        }
    }
}

/// A contact as the app shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contact {
    /// The name chosen on this phone.
    pub name: String,
    /// The contact's account address (`kem1…`).
    pub address: String,
    /// Unix seconds when the contact was added.
    pub added_at: u64,
}

impl From<&StoredContact> for Contact {
    fn from(c: &StoredContact) -> Self {
        Self {
            name: c.name.clone(),
            address: c.address.clone(),
            added_at: c.added_at,
        }
    }
}

/// Reads the address from a contact link (`https://kemloop.com/add#kem1…`)
/// or a bare address, as scanned or pasted.
#[flutter_rust_bridge::frb(sync)]
pub fn parse_contact_link(link: String) -> Result<String, CoreError> {
    Ok(parse_link(&link)?.0)
}

/// The address and the nodes in a link: `…/add#kem1…&n=<peer id>,<peer id>`.
/// Parts with other names are for later versions and are ignored.
fn parse_link(link: &str) -> Result<(String, Vec<String>), CoreError> {
    let text = link.trim();
    let mut parts = text
        .strip_prefix(CONTACT_LINK_PREFIX)
        .unwrap_or(text)
        .split('&');
    let address = parts
        .next()
        .and_then(|a| a.parse::<Address>().ok())
        .ok_or(CoreError::from(ErrorCode::InvalidContact))?;
    let nodes = parts.find_map(|p| p.strip_prefix("n=")).unwrap_or_default();
    Ok((address.to_string(), valid_nodes(nodes)))
}

fn own_address(dir: &Path) -> Result<String, CoreError> {
    Ok(client_core::Account::open(dir)?.address().to_string())
}

/// Adds a contact from a link or address, with the name given on this phone. The
/// link of someone already added only updates where to leave their messages.
/// Someone blocked has to be unblocked first.
pub fn add_contact(dir: String, name: String, link: String) -> Result<Contact, CoreError> {
    let dir = Path::new(&dir);
    let (address, nodes) = parse_link(&link)?;
    if address == own_address(dir)? {
        return Err(CoreError::from(ErrorCode::OwnAddress));
    }
    let name = name.trim();
    if name.is_empty() {
        return Err(CoreError::from(ErrorCode::EmptyName));
    }
    let mut book = Book::load(dir)?;
    if book.blocks(&address) {
        return Err(ErrorCode::Blocked.into());
    }
    if let Some(c) = book.contacts.iter_mut().find(|c| c.address == address) {
        if !nodes.is_empty() && c.nodes != nodes {
            c.nodes = nodes;
            let out = Contact::from(&*c);
            book.save(dir)?;
            return Ok(out);
        }
        return Err(CoreError::from(ErrorCode::AlreadyAdded));
    }
    let contact = StoredContact {
        name: name.to_owned(),
        address,
        added_at: contacts::now(),
        nodes,
    };
    book.contacts.push(contact.clone());
    book.save(dir)?;
    Ok((&contact).into())
}

/// The contacts, sorted by name, without those blocked.
pub fn list_contacts(dir: String) -> Result<Vec<Contact>, CoreError> {
    let book = Book::load(Path::new(&dir))?;
    let mut list: Vec<Contact> = book
        .contacts
        .iter()
        .filter(|c| !book.blocks(&c.address))
        .map(Contact::from)
        .collect();
    list.sort_by_key(|c| c.name.to_lowercase());
    Ok(list)
}

/// Changes a contact's name.
pub fn rename_contact(dir: String, address: String, name: String) -> Result<Contact, CoreError> {
    let dir = Path::new(&dir);
    let name = name.trim();
    if name.is_empty() {
        return Err(CoreError::from(ErrorCode::EmptyName));
    }
    let mut book = Book::load(dir)?;
    let c = book
        .contacts
        .iter_mut()
        .find(|c| c.address == address)
        .ok_or(CoreError::from(ErrorCode::UnknownContact))?;
    c.name = name.to_owned();
    let out = Contact::from(&*c);
    book.save(dir)?;
    Ok(out)
}

/// Removes a contact.
pub fn remove_contact(dir: String, address: String) -> Result<(), CoreError> {
    let dir = Path::new(&dir);
    let mut book = Book::load(dir)?;
    let before = book.contacts.len();
    book.contacts.retain(|c| c.address != address);
    if book.contacts.len() == before {
        return Err(CoreError::from(ErrorCode::UnknownContact));
    }
    book.save(dir)
}

/// Someone the user blocked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockedPerson {
    /// Their account address.
    pub address: String,
    /// The name they have in the contacts, if they are there.
    pub name: Option<String>,
}

/// Blocks an account, in the contacts or not (ADR 0021): what it writes from now
/// on is discarded, and nothing is sent to it. It is not told.
pub fn block_person(dir: String, address: String) -> Result<(), CoreError> {
    let dir = Path::new(&dir);
    let (address, _) = parse_link(&address)?;
    if address == own_address(dir)? {
        return Err(ErrorCode::OwnAddress.into());
    }
    let mut book = Book::load(dir)?;
    if book.blocks(&address) {
        return Ok(());
    }
    book.blocked.push(address);
    book.save(dir)
}

/// Lets an account write again. What it wrote while blocked does not come back.
pub fn unblock_person(dir: String, address: String) -> Result<(), CoreError> {
    let dir = Path::new(&dir);
    let mut book = Book::load(dir)?;
    book.blocked.retain(|b| *b != address);
    book.save(dir)
}

/// The people blocked, the last one first.
pub fn list_blocked(dir: String) -> Result<Vec<BlockedPerson>, CoreError> {
    let book = Book::load(Path::new(&dir))?;
    let name = |address: &str| {
        let contact = book.contacts.iter().find(|c| c.address == address);
        contact.map(|c| c.name.clone())
    };
    let people = book.blocked.iter().rev().map(|address| BlockedPerson {
        address: address.clone(),
        name: name(address),
    });
    Ok(people.collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::account::create_account;

    fn other() -> String {
        pq_crypto::IdentityKey::generate()
            .unwrap()
            .verifying_key()
            .address()
            .to_string()
    }

    #[test]
    fn links() {
        let a = other();
        assert_eq!(
            parse_contact_link(format!("{CONTACT_LINK_PREFIX}{a}")),
            Ok(a.clone())
        );
        assert_eq!(parse_contact_link(format!("  {a}\n")), Ok(a.clone()));
        assert_eq!(
            parse_contact_link("https://example.com/add#x".into()),
            Err(CoreError::from(ErrorCode::InvalidContact))
        );
        let mut bad = a.clone();
        bad.pop();
        bad.push(if a.ends_with('q') { 'p' } else { 'q' });
        assert_eq!(
            parse_contact_link(bad),
            Err(CoreError::from(ErrorCode::InvalidContact))
        );
    }

    #[test]
    fn links_with_nodes() {
        let tmp = tempfile::tempdir().unwrap();
        let (dir, d) = (tmp.path(), tmp.path().to_string_lossy().into_owned());
        create_account(d.clone()).unwrap();
        let bob = other();
        let node = "12D3KooWEyoppNCUx8Yx66oV9fJnriXwCcXwDDUA2kj6vnc6iDEp";
        let link = format!("{CONTACT_LINK_PREFIX}{bob}&x=1&n=nonsense,{node}");
        assert_eq!(parse_contact_link(link.clone()), Ok(bob.clone()));

        // Added long ago without nodes; the new link tells where to find them.
        add_contact(d.clone(), "Bob".into(), bob.clone()).unwrap();
        assert!(crate::outside::addresses(dir).unwrap().is_empty());
        let same = add_contact(d.clone(), "Other".into(), link.clone()).unwrap();
        assert_eq!(same.name, "Bob", "the name does not change");
        assert_eq!(
            crate::outside::addresses(dir).unwrap(),
            [format!("/p2p/{node}").parse().unwrap()]
        );
        assert_eq!(
            add_contact(d.clone(), "Bob".into(), link),
            Err(CoreError::from(ErrorCode::AlreadyAdded))
        );
        let mine = crate::api::account::contact_link(d, true).unwrap();
        assert!(mine.ends_with(&format!("&n={node}")), "{mine}");
    }

    #[test]
    fn block_and_unblock() {
        let tmp = tempfile::tempdir().unwrap();
        let (dir, d) = (tmp.path(), tmp.path().to_string_lossy().into_owned());
        let me = create_account(d.clone()).unwrap();
        let (bob, stranger) = (other(), other());
        let node = "12D3KooWEyoppNCUx8Yx66oV9fJnriXwCcXwDDUA2kj6vnc6iDEp";
        let link = format!("{CONTACT_LINK_PREFIX}{bob}&n={node}");
        add_contact(d.clone(), "Bob".into(), link.clone()).unwrap();
        let code = |r: Result<(), CoreError>| r.unwrap_err().code;
        assert_eq!(
            code(block_person(d.clone(), me.address)),
            ErrorCode::OwnAddress
        );
        for who in [&bob, &stranger, &bob] {
            block_person(d.clone(), who.clone()).unwrap();
        }
        let blocked = |address: &String, name: Option<&str>| BlockedPerson {
            address: address.clone(),
            name: name.map(str::to_owned),
        };
        assert_eq!(
            list_blocked(d.clone()).unwrap(),
            [blocked(&stranger, None), blocked(&bob, Some("Bob"))]
        );
        assert_eq!(list_contacts(d.clone()).unwrap(), []);
        assert!(
            crate::outside::addresses(dir).unwrap().is_empty(),
            "this device does not go to the node of someone blocked"
        );
        for who in [&link, &stranger] {
            let added = add_contact(d.clone(), "X".into(), who.clone());
            assert_eq!(added, Err(ErrorCode::Blocked.into()));
        }

        unblock_person(d.clone(), bob.clone()).unwrap();
        let contacts = list_contacts(d.clone()).unwrap();
        assert_eq!((contacts.len(), &*contacts[0].name), (1, "Bob"));
        assert_eq!(crate::outside::addresses(dir).unwrap().len(), 1);
        assert_eq!(list_blocked(d).unwrap(), [blocked(&stranger, None)]);
    }

    #[test]
    fn add_list_rename_remove() {
        let tmp = tempfile::tempdir().unwrap();
        let d = tmp.path().to_string_lossy().into_owned();
        let me = create_account(d.clone()).unwrap();
        let (bob, carol) = (other(), other());

        assert_eq!(
            add_contact(d.clone(), "Me".into(), me.contact_link),
            Err(CoreError::from(ErrorCode::OwnAddress))
        );
        assert_eq!(
            add_contact(d.clone(), "  ".into(), bob.clone()),
            Err(CoreError::from(ErrorCode::EmptyName))
        );
        add_contact(
            d.clone(),
            "carol".into(),
            format!("{CONTACT_LINK_PREFIX}{carol}"),
        )
        .unwrap();
        let b = add_contact(d.clone(), " Bob ".into(), bob.clone()).unwrap();
        assert_eq!(b.name, "Bob");
        assert_eq!(
            add_contact(d.clone(), "Bob 2".into(), bob.clone()),
            Err(CoreError::from(ErrorCode::AlreadyAdded))
        );

        let names: Vec<_> = list_contacts(d.clone())
            .unwrap()
            .into_iter()
            .map(|c| c.name)
            .collect();
        assert_eq!(names, ["Bob", "carol"]);

        assert_eq!(
            rename_contact(d.clone(), carol.clone(), "Aunt Carol".into())
                .unwrap()
                .name,
            "Aunt Carol"
        );
        remove_contact(d.clone(), bob.clone()).unwrap();
        assert_eq!(
            remove_contact(d.clone(), bob),
            Err(CoreError::from(ErrorCode::UnknownContact))
        );
        let left = list_contacts(d).unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].address, carol);
    }
}
