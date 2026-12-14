//! Conversations between participants in memory: 1:1, groups, removal, and the
//! identity binding of credentials.

use conversations::{Error, Event, Frame, FrameKind, Participant};
use pq_crypto::IdentityKey;

fn participant() -> Participant {
    Participant::new(&IdentityKey::generate().unwrap()).unwrap()
}

#[test]
fn one_to_one() {
    let (alice, bob) = (participant(), participant());
    let mut a = alice.create().unwrap();
    let (_commit, welcome) = a.add(&alice, &[bob.key_package().unwrap()]).unwrap();
    let mut b = bob.join(&welcome).unwrap();
    assert_eq!(a.id(), b.id());
    assert_eq!(a.members(), b.members());
    assert_eq!(a.members().len(), 2);

    let m = a.send(&alice, b"hello Bob").unwrap();
    assert_eq!(
        b.receive(&bob, &m).unwrap(),
        Event::Message {
            from: alice.address(),
            body: b"hello Bob".to_vec()
        }
    );
    let r = b.send(&bob, b"hi Alice").unwrap();
    assert_eq!(
        a.receive(&alice, &r).unwrap(),
        Event::Message {
            from: bob.address(),
            body: b"hi Alice".to_vec()
        }
    );
    // A message is processed once: a replay is refused.
    assert!(a.receive(&alice, &r).is_err());
}

#[test]
fn group_add_and_remove() {
    let (alice, bob, carol) = (participant(), participant(), participant());
    let mut a = alice.create().unwrap();
    let (_c1, w1) = a.add(&alice, &[bob.key_package().unwrap()]).unwrap();
    let mut b = bob.join(&w1).unwrap();

    // Alice adds Carol; Bob processes the commit, Carol joins.
    let (c2, w2) = a.add(&alice, &[carol.key_package().unwrap()]).unwrap();
    assert_eq!(
        b.receive(&bob, &c2).unwrap(),
        Event::Membership {
            added: vec![carol.address()],
            removed: vec![]
        }
    );
    let mut c = carol.join(&w2).unwrap();
    assert_eq!(c.members().len(), 3);

    let m = b.send(&bob, b"hello all").unwrap();
    for (conv, who) in [(&mut a, &alice), (&mut c, &carol)] {
        assert_eq!(
            conv.receive(who, &m).unwrap(),
            Event::Message {
                from: bob.address(),
                body: b"hello all".to_vec()
            }
        );
    }

    // Alice removes Carol. Bob sees it; Carol learns she was removed.
    let c3 = a.remove(&alice, &[carol.address()]).unwrap();
    assert_eq!(
        b.receive(&bob, &c3).unwrap(),
        Event::Membership {
            added: vec![],
            removed: vec![carol.address()]
        }
    );
    assert_eq!(c.receive(&carol, &c3).unwrap(), Event::Removed);
    assert!(!c.is_active());

    // Carol cannot read what is sent after her removal (new epoch keys).
    let secret = a.send(&alice, b"after Carol left").unwrap();
    assert!(c.receive(&carol, &secret).is_err());
    assert_eq!(
        b.receive(&bob, &secret).unwrap(),
        Event::Message {
            from: alice.address(),
            body: b"after Carol left".to_vec()
        }
    );
}

#[test]
fn frames_are_typed() {
    let alice = participant();
    let kp = alice.key_package().unwrap();
    let f = Frame::from_bytes(&kp).unwrap();
    assert_eq!(f.kind, FrameKind::KeyPackage);
    assert_eq!(&kp[..7], b"KLCM\x01\x04\x01");
    // A key package is not a welcome.
    assert!(matches!(alice.join(&kp), Err(Error::BadFrame)));
    assert!(Frame::from_bytes(b"KLPE\x01\x00\x01\x03").is_err());
}

#[test]
fn messages_are_post_quantum_sized() {
    // ML-DSA-65 signatures (3309 bytes) and ML-KEM-768 keys (1184 bytes) are in
    // every key package; this guards against silently falling back to another suite.
    let kp = participant().key_package().unwrap();
    assert!(
        kp.len() > 1952 + 1184 + 3309,
        "key package is {} bytes",
        kp.len()
    );
}

/// A key package whose credential claims another person's address is refused.
#[test]
fn forged_credential_is_refused() {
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

    let (alice, bob) = (participant(), participant());
    let mallory = S(IdentityKey::generate().unwrap());
    let provider = openmls_libcrux_crypto::Provider::new().unwrap();
    let forged = CredentialWithKey {
        credential: BasicCredential::new(bob.address().as_bytes().to_vec()).into(),
        signature_key: mallory.0.verifying_key().as_raw().to_vec().into(),
    };
    let bundle = KeyPackage::builder()
        .build(conversations::CIPHERSUITE, &provider, &mallory, forged)
        .unwrap();
    let mls = MlsMessageOut::from(bundle.key_package().clone())
        .tls_serialize_detached()
        .unwrap();
    let frame = Frame {
        kind: FrameKind::KeyPackage,
        mls,
    }
    .to_bytes();

    let mut a = alice.create().unwrap();
    assert!(matches!(
        a.add(&alice, &[frame]),
        Err(conversations::Error::BadCredential)
    ));
    assert_eq!(a.members().len(), 1);
}
