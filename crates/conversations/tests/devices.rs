//! Accounts with several devices (spec/06 §2, spec/01 §6): a linked device signs
//! with its own key and carries a certificate from the account's identity key.

use conversations::{Event, Frame, FrameKind, Participant};
use pq_crypto::{DeviceCertificate, IdentityKey};

fn message(from: &Participant, body: &[u8]) -> Event {
    Event::Message {
        from: from.address(),
        body: body.to_vec(),
    }
}

#[test]
fn a_message_reaches_every_device_and_an_unlinked_device_stops_receiving() {
    // Alice's phone holds her identity key; her laptop gets a device key and a
    // certificate (in the app, after scanning a QR code).
    let alice_id = IdentityKey::generate().unwrap();
    let laptop_key = IdentityKey::generate().unwrap();
    let cert = DeviceCertificate::issue(&alice_id, &laptop_key.verifying_key(), 1).unwrap();
    let phone = Participant::new(&alice_id).unwrap();
    let laptop = Participant::new_device(&laptop_key, &cert).unwrap();
    assert_eq!(laptop.address(), phone.address());
    assert_ne!(laptop.device(), phone.device());
    let bob = Participant::new(&IdentityKey::generate().unwrap()).unwrap();

    let mut on_phone = phone.create().unwrap();
    let (_commit, welcome) = on_phone
        .add(
            &phone,
            &[bob.key_package().unwrap(), laptop.key_package().unwrap()],
        )
        .unwrap();
    let mut on_bob = bob.join(&welcome).unwrap();
    let mut on_laptop = laptop.join(&welcome).unwrap();
    assert_eq!(on_bob.members().len(), 2, "two accounts");
    assert_eq!(on_bob.devices().len(), 3, "three devices");

    // Bob writes to Alice: both of her devices read it.
    let m = on_bob.send(&bob, b"hi Alice").unwrap();
    assert_eq!(
        on_phone.receive(&phone, &m).unwrap(),
        message(&bob, b"hi Alice")
    );
    assert_eq!(
        on_laptop.receive(&laptop, &m).unwrap(),
        message(&bob, b"hi Alice")
    );

    // Alice answers from the laptop: Bob sees Alice, and her phone sees it too.
    let m = on_laptop.send(&laptop, b"from my laptop").unwrap();
    assert_eq!(
        on_bob.receive(&bob, &m).unwrap(),
        message(&phone, b"from my laptop")
    );
    assert_eq!(
        on_phone.receive(&phone, &m).unwrap(),
        message(&phone, b"from my laptop")
    );

    // The laptop is lost: the phone unlinks it; Alice stays a member.
    let commit = on_phone.unlink(&phone, &laptop.device()).unwrap();
    assert_eq!(on_laptop.receive(&laptop, &commit).unwrap(), Event::Removed);
    assert!(matches!(
        on_bob.receive(&bob, &commit).unwrap(),
        Event::Membership { .. }
    ));
    assert_eq!(on_bob.members().len(), 2);
    assert_eq!(on_bob.devices().len(), 2);

    let m = on_bob.send(&bob, b"after the unlink").unwrap();
    assert_eq!(
        on_phone.receive(&phone, &m).unwrap(),
        message(&bob, b"after the unlink")
    );
    assert!(
        on_laptop.receive(&laptop, &m).is_err(),
        "unlinked device reads nothing new"
    );
}

#[test]
fn removing_an_account_removes_all_its_devices() {
    let alice_id = IdentityKey::generate().unwrap();
    let laptop_key = IdentityKey::generate().unwrap();
    let cert = DeviceCertificate::issue(&alice_id, &laptop_key.verifying_key(), 1).unwrap();
    let phone = Participant::new(&alice_id).unwrap();
    let laptop = Participant::new_device(&laptop_key, &cert).unwrap();
    let bob = Participant::new(&IdentityKey::generate().unwrap()).unwrap();

    let mut on_bob = bob.create().unwrap();
    let (_c, welcome) = on_bob
        .add(
            &bob,
            &[phone.key_package().unwrap(), laptop.key_package().unwrap()],
        )
        .unwrap();
    let mut on_phone = phone.join(&welcome).unwrap();
    let mut on_laptop = laptop.join(&welcome).unwrap();
    let commit = on_bob.remove(&bob, &[phone.address()]).unwrap();
    assert_eq!(on_phone.receive(&phone, &commit).unwrap(), Event::Removed);
    assert_eq!(on_laptop.receive(&laptop, &commit).unwrap(), Event::Removed);
    assert_eq!(on_bob.devices().len(), 1);
}

#[test]
fn certificates_must_match_the_signing_key() {
    let alice_id = IdentityKey::generate().unwrap();
    let laptop_key = IdentityKey::generate().unwrap();
    let other_key = IdentityKey::generate().unwrap();
    let cert = DeviceCertificate::issue(&alice_id, &laptop_key.verifying_key(), 1).unwrap();
    // A participant cannot use a certificate issued for another key.
    assert!(matches!(
        Participant::new_device(&other_key, &cert),
        Err(conversations::Error::BadCredential)
    ));

    // A key package that copies Alice's laptop certificate but is signed by
    // another key is refused by the member who would add it.
    use openmls::prelude::tls_codec::Serialize as _;
    use openmls::prelude::*;
    use openmls_traits::signatures::{Signer, SignerError};
    struct S(IdentityKey);
    impl Signer for S {
        fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignerError> {
            Ok(self.0.sign(payload, b"").unwrap().as_bytes().to_vec())
        }
        fn signature_scheme(&self) -> SignatureScheme {
            SignatureScheme::MLDSA65
        }
    }
    let mallory = S(other_key);
    let provider = openmls_libcrux_crypto::Provider::new().unwrap();
    let forged = CredentialWithKey {
        credential: BasicCredential::new(cert.to_bytes()).into(),
        signature_key: mallory.0.verifying_key().as_raw().to_vec().into(),
    };
    let bundle = KeyPackage::builder()
        .build(conversations::CIPHERSUITE, &provider, &mallory, forged)
        .unwrap();
    let frame = Frame {
        kind: FrameKind::KeyPackage,
        mls: MlsMessageOut::from(bundle.key_package().clone())
            .tls_serialize_detached()
            .unwrap(),
    }
    .to_bytes();
    let bob = Participant::new(&IdentityKey::generate().unwrap()).unwrap();
    let mut c = bob.create().unwrap();
    assert!(matches!(
        c.add(&bob, &[frame]),
        Err(conversations::Error::BadCredential)
    ));
}

#[test]
fn a_device_state_survives_a_restart() {
    let alice_id = IdentityKey::generate().unwrap();
    let laptop_key = IdentityKey::generate().unwrap();
    let cert = DeviceCertificate::issue(&alice_id, &laptop_key.verifying_key(), 1).unwrap();
    let phone = Participant::new(&alice_id).unwrap();
    let laptop = Participant::new_device(&laptop_key, &cert).unwrap();
    let kp = laptop.key_package().unwrap();
    let laptop =
        Participant::from_state_device(&laptop_key, &cert, &laptop.state().unwrap()).unwrap();
    let mut on_phone = phone.create().unwrap();
    let (_c, welcome) = on_phone.add(&phone, &[kp]).unwrap();
    let id = laptop.join(&welcome).unwrap().id();
    let m = on_phone.send(&phone, b"note to self").unwrap();
    assert_eq!(
        laptop.receive(&m).unwrap(),
        (id, message(&phone, b"note to self"))
    );
}

/// What sealed delivery needs of a conversation (spec/06 §4.1).
#[test]
fn members_agree_on_delivery_secrets_and_outsiders_do_not() {
    let people: Vec<_> = (1..=3u8)
        .map(|n| Participant::new(&IdentityKey::from_seed(&[n; 32])).unwrap())
        .collect();
    let (alice, bob, carol) = (&people[0], &people[1], &people[2]);
    let mut a = alice.create().unwrap();
    let (_, welcome) = a.add(alice, &[bob.last_key_package().unwrap()]).unwrap();
    let mut b = bob.join(&welcome).unwrap();
    let (to_alice, to_bob) = (alice.device().fingerprint, bob.device().fingerprint);

    let both = [to_alice, to_bob].into_iter().collect();
    assert_eq!(a.sealed_devices(), both);
    assert_eq!(b.sealed_devices(), both);
    let before = a.delivery_secret(alice, &to_bob).unwrap();
    assert_eq!(before, b.delivery_secret(bob, &to_bob).unwrap());
    assert_ne!(before, a.delivery_secret(alice, &to_alice).unwrap());

    // A new member learns the secrets from then on, not the earlier ones.
    let (commit, welcome) = a.add(alice, &[carol.key_package().unwrap()]).unwrap();
    let c = carol.join(&welcome).unwrap();
    let after = c.delivery_secret(carol, &to_bob).unwrap();
    assert_ne!(before, after);
    assert_eq!(after, a.delivery_secret(alice, &to_bob).unwrap());
    b.receive(bob, &commit).unwrap();
    assert_eq!(after, b.delivery_secret(bob, &to_bob).unwrap());
}
