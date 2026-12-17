# conversations

1:1 and group chats for Kemloop: MLS (RFC 9420) with [OpenMLS](https://github.com/openmls/openmls) and the post-quantum cipher suite `MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65` ([ADR 0002](../../docs/adr/0002-chat-openmls.md), [ADR 0008](../../docs/adr/0008-mls-suite-and-identity-binding.md)).

```rust
let alice = Participant::new(alice_account.identity_key())?;
let bob = Participant::new(bob_account.identity_key())?;

let mut chat = alice.create()?;                          // a conversation with only Alice
let (_commit, welcome) = chat.add(&alice, &[bob.key_package()?])?;
let mut bobs = bob.join(&welcome)?;                      // checks every member's address
let msg = chat.send(&alice, b"hello")?;
assert_eq!(bobs.receive(&bob, &msg)?, Event::Message { from: alice.address(), body: b"hello".to_vec() });
```

- Members sign with their Kemloop identity key; a member's MLS credential is its address, and it must match the signature key.
- Everything this crate returns is a `KLCM` frame (key package, welcome or message). The caller sends each frame to each recipient as a mailbox packet (`client-core`), encrypted again to the recipient's one-time receive key.
- Removing a member starts a new epoch: the removed member cannot read later messages.
- `Participant::state()` encodes the MLS secrets and the list of conversations (format `KLCS` v1, documented on the function); `Participant::from_state()` restores them and refuses a state saved by another identity. `Participant::conversation(id)` loads a conversation, and `Participant::receive(frame)` finds the conversation a frame belongs to and deletes it when this participant was removed. The `kemloop chat` commands keep this state in the account directory.
- Several devices per account: a linked device signs with its own key and carries a device certificate (`pq_crypto::DeviceCertificate`, spec/01 §6) as its credential: `Participant::new_device(&device_key, &certificate)`. `members()` lists accounts, `devices()` lists every device, `unlink(me, &device)` removes one device and `remove` removes every device of an account ([ADR 0009](../../docs/adr/0009-device-keys.md), proposed).
- The app (issue #41) comes next.

Specification: [spec/06](../../spec/06-conversations.md).

Tests: `tests/groups.rs` (1:1, add, remove, replay, forged credential), `tests/over_mailboxes.rs` (a three-person group through five local mailbox nodes), `tests/state.rs` (a group that survives restarts of every member, removal included), `tests/devices.rs` (a message reaches both devices of an account, an unlinked device stops receiving, forged certificates) and `tests/conversation_vectors.rs` (generates and checks `spec/test-vectors/kemloop/conversations-v1.json`).
