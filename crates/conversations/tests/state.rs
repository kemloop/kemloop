//! Saving and restoring a participant's state between runs.

use conversations::{Error, Event, Participant};
use pq_crypto::IdentityKey;

/// Saves and restores a participant, as a program would between two runs.
fn reopen(key: &IdentityKey, p: Participant) -> Participant {
    let state = p.state().unwrap();
    drop(p);
    Participant::from_state(key, &state).unwrap()
}

#[test]
fn a_conversation_survives_restarts() {
    let (ka, kb, kc) = (
        IdentityKey::generate().unwrap(),
        IdentityKey::generate().unwrap(),
        IdentityKey::generate().unwrap(),
    );
    let alice = Participant::new(&ka).unwrap();
    // Bob and Carol publish key packages, then their programs exit.
    let bob = Participant::new(&kb).unwrap();
    let bob_kp = bob.key_package().unwrap();
    let bob = reopen(&kb, bob);
    let carol = Participant::new(&kc).unwrap();
    let carol_kp = carol.key_package().unwrap();
    let carol = reopen(&kc, carol);

    let mut a = alice.create().unwrap();
    let id = a.id();
    let (_commit, welcome) = a.add(&alice, &[bob_kp, carol_kp]).unwrap();
    // The key package secrets were restored, so the welcome can be opened.
    bob.join(&welcome).unwrap();
    carol.join(&welcome).unwrap();
    let (alice, bob, carol) = (reopen(&ka, alice), reopen(&kb, bob), reopen(&kc, carol));
    assert_eq!(alice.conversations(), vec![id.clone()]);
    assert_eq!(bob.conversations(), vec![id.clone()]);

    let m = alice
        .conversation(&id)
        .unwrap()
        .send(&alice, b"hi")
        .unwrap();
    let alice = reopen(&ka, alice);
    for p in [&bob, &carol] {
        assert_eq!(
            p.receive(&m).unwrap(),
            (
                id.clone(),
                Event::Message {
                    from: alice.address(),
                    body: b"hi".to_vec()
                }
            )
        );
    }
    let (bob, carol) = (reopen(&kb, bob), reopen(&kc, carol));

    // Alice removes Carol; Carol's state forgets the conversation.
    let commit = alice
        .conversation(&id)
        .unwrap()
        .remove(&alice, &[carol.address()])
        .unwrap();
    assert_eq!(
        carol.receive(&commit).unwrap(),
        (id.clone(), Event::Removed)
    );
    assert!(carol.conversations().is_empty());
    let carol = reopen(&kc, carol);
    assert!(matches!(
        carol.conversation(&id),
        Err(Error::UnknownConversation(_))
    ));
    assert!(matches!(
        bob.receive(&commit).unwrap().1,
        Event::Membership { .. }
    ));

    // Later messages reach Bob, not Carol.
    let alice = reopen(&ka, alice);
    let m = alice
        .conversation(&id)
        .unwrap()
        .send(&alice, b"bye")
        .unwrap();
    assert!(bob.receive(&m).is_ok());
    assert!(carol.receive(&m).is_err());
}

#[test]
fn state_is_bound_to_its_identity() {
    let k = IdentityKey::generate().unwrap();
    let p = Participant::new(&k).unwrap();
    p.create().unwrap();
    let state = p.state().unwrap();
    let other = IdentityKey::generate().unwrap();
    assert!(matches!(
        Participant::from_state(&other, &state),
        Err(Error::BadState(_))
    ));
    assert!(matches!(
        Participant::from_state(&k, &state[..state.len() - 1]),
        Err(Error::BadState(_))
    ));
    assert_eq!(
        Participant::from_state(&k, &state)
            .unwrap()
            .conversations()
            .len(),
        1
    );
}
