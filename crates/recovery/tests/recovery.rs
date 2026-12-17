//! Recovery layers 1 and 2: identity transfer, passphrase backups and shares.

use pq_crypto::{IdentityKey, SecretKey};
use recovery::backup::{self, Cost};
use recovery::{shares, transfer, Error};

fn same(a: &IdentityKey, b: &IdentityKey) -> bool {
    a.seed() == b.seed()
}

#[test]
fn transfer_to_another_device() {
    let id = IdentityKey::generate().unwrap();
    let device = SecretKey::generate().unwrap();
    let sealed = transfer::seal(&id, &device.public_key()).unwrap();
    assert!(same(&transfer::open(&device, &sealed).unwrap(), &id));
    // Another device's key, or an ordinary file envelope, does not open it.
    let other = SecretKey::generate().unwrap();
    assert!(transfer::open(&other, &sealed).is_err());
    let file = pq_crypto::envelope::seal(&device.public_key(), &id.to_bytes(), b"").unwrap();
    assert!(transfer::open(&device, &file).is_err());
}

#[test]
fn passphrase_backup() {
    let id = IdentityKey::generate().unwrap();
    let b = backup::seal(&id, b"correct horse battery staple", Cost::MINIMUM).unwrap();
    assert_eq!(b.len(), backup::LEN);
    assert_eq!(backup::address(&b).unwrap(), id.verifying_key().address());
    assert!(same(
        &backup::open(&b, b"correct horse battery staple").unwrap(),
        &id
    ));
    assert_eq!(
        backup::open(&b, b"correct horse battery stapler").unwrap_err(),
        Error::Decryption
    );

    // Any change is detected: header (authenticated) or ciphertext.
    for i in [8, 40, 60, 70, backup::LEN - 1] {
        let mut t = b.clone();
        t[i] ^= 1;
        assert!(
            backup::open(&t, b"correct horse battery staple").is_err(),
            "byte {i}"
        );
    }
    // Weak cost is refused when sealing; absurd cost is refused when opening.
    let weak = Cost {
        m_kib: 1024,
        t: 1,
        p: 1,
    };
    assert_eq!(
        backup::seal(&id, b"x", weak).unwrap_err(),
        Error::BadParameters
    );
    let mut huge = b.clone();
    huge[27..31].copy_from_slice(&u32::MAX.to_be_bytes());
    assert_eq!(backup::open(&huge, b"x").unwrap_err(), Error::BadParameters);
    assert!(backup::open(&b[..b.len() - 1], b"x").is_err());
}

#[test]
fn threshold_shares() {
    let id = IdentityKey::generate().unwrap();
    let s = shares::split(&id, 3, 5).unwrap();
    assert_eq!(s.len(), 5);
    // Any 3 of the 5 rebuild the key, in any order.
    for a in 0..5 {
        for b in a + 1..5 {
            for c in b + 1..5 {
                let pick = [s[c].clone(), s[a].clone(), s[b].clone()];
                assert!(same(&shares::combine(&pick).unwrap(), &id));
            }
        }
    }
    // All five work too.
    assert!(same(&shares::combine(&s).unwrap(), &id));
    // Two are not enough.
    assert_eq!(
        shares::combine(&s[..2]).unwrap_err(),
        Error::NotEnoughShares { have: 2, need: 3 }
    );
    // The same share twice does not count twice.
    let dup = [s[0].clone(), s[0].clone(), s[1].clone()];
    assert!(matches!(shares::combine(&dup), Err(Error::MixedShares(_))));
    // Shares of two accounts are refused.
    let other = shares::split(&IdentityKey::generate().unwrap(), 3, 5).unwrap();
    let mixed = [s[0].clone(), s[1].clone(), other[2].clone()];
    assert!(matches!(
        shares::combine(&mixed),
        Err(Error::MixedShares(_))
    ));
    // A corrupted share gives another key, which the address check catches.
    let mut bytes = s[2].to_bytes().to_vec();
    bytes[40] ^= 1;
    let bad = shares::Share::from_bytes(&bytes).unwrap();
    let pick = [s[0].clone(), s[1].clone(), bad];
    assert!(matches!(
        shares::combine(&pick),
        Err(Error::WrongAccount(_))
    ));
    // Encoding round trip, and bad parameters.
    assert_eq!(shares::Share::from_bytes(&s[4].to_bytes()).unwrap(), s[4]);
    assert_eq!(shares::split(&id, 1, 5).unwrap_err(), Error::BadParameters);
    assert_eq!(shares::split(&id, 4, 3).unwrap_err(), Error::BadParameters);
}
