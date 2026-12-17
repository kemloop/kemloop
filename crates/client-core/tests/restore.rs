//! An account restored from a recovered identity key (spec/09).

use client_core::{Account, AccountError};
use pq_crypto::IdentityKey;

#[test]
fn restore_into_an_empty_directory_only() {
    let old = tempfile::tempdir().unwrap();
    let account = Account::create(old.path()).unwrap();
    let seed = *account.identity_key().seed();

    // A new device gets the same account from the recovered key.
    let new = tempfile::tempdir().unwrap();
    let dir = new.path().join("kemloop");
    let restored = Account::restore(&dir, IdentityKey::from_seed(&seed)).unwrap();
    assert_eq!(restored.address(), account.address());
    let reopened = Account::open(&dir).unwrap();
    assert_eq!(reopened.address(), account.address());
    assert!(reopened.device_certificate().is_none());

    // Never over an existing account or device.
    assert!(matches!(
        Account::restore(old.path(), IdentityKey::from_seed(&seed)),
        Err(AccountError::Exists(_))
    ));
    let device = tempfile::tempdir().unwrap();
    Account::create_device(device.path()).unwrap();
    assert!(matches!(
        Account::restore(device.path(), IdentityKey::from_seed(&seed)),
        Err(AccountError::Exists(_))
    ));
}
