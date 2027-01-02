# client-core

What a Kemloop client does, shared by the command-line tool and, later, the app (through flutter_rust_bridge).

Today (phase 1):

| Item | Where |
|---|---|
| Account in a directory: ML-DSA-65 identity, one-time ML-KEM-768 receive keys, kept attestations | `Account` |
| Send: encrypt to the recipient's receive key, fragment for the current network, sign the receipt, place fragments on mailbox nodes | `Account::send` |
| Collect: check the receipt is for this account, fetch any k fragments, open, **delete the receive key** (forward secrecy), sign and confirm a `collected` attestation | `Account::collect` |
| Automatic delivery (spec/05 §7, ADR 0011): publish one-time receive keys on the account's directory nodes, send to every device of a contact by address alone, read the inbox from the saved position, collect what is for this device and top up keys | `Account::publish_receive_keys`, `Account::send_to`, `Account::check_inbox` (module `delivery`) |
| Sealed delivery (spec/05 §12, ADR 0028): the messages of a conversation go to inboxes that do not name anyone, if the contact and the nodes support it | Nothing to call: `Account::send_message` and `Account::receive` use it (modules `delivery`, `arrival`, `inboxes`) |
| Conversations by address (spec/06 §4): publish MLS key packages, start a conversation with contacts' key packages, send messages to every member's devices, apply welcomes and messages from the inbox | `Account::publish_key_packages`, `start_conversation`, `send_message`, `sync` (module `messenger`) |
| Reading without losing anything if the app stops: packets wait in `incoming/` until the app says that it stored their messages (ADR 0022) | `Account::receive`, `Account::received` |
| Packets that no node has now: set aside in `missing/` and looked for again until they expire (ADR 0025) | `InboxRun::missing`, `SyncRun::missing` |
| Photos without metadata, files and voice messages (spec/06 §3.3, ADR 0026) | `SharedFile`, `Account::encrypt_file`, `ChatEvent::File` |
| Edit or delete a message already sent (spec/06 §3.2, ADR 0027) | `Account::encrypt_change`, `ChatEvent::Changed` |
| Last-resort keys, renewed every 7 days, for a device that is off for long (ADR 0022) | module `last_resort` |

Account directory:

```text
identity.klik            identity secret key (KLIK), mode 0600
receive/<fp>.klsk        receive secret keys, named by fingerprint, mode 0600; deleted after use
attestations/<id>.klat   collected attestations, kept for submission to the chain
conversations.klcs       conversation state (written by `kemloop chat`), mode 0600
inbox.pos                last inbox entry handled by `check_inbox` (created_at and packet id)
```

A linked device (ADR 0009) holds `device.klik` (its own key) and `device.kldc` (its certificate, signed by the identity key) instead of `identity.klik`. `Account::create_device` and `Account::install_certificate` set it up; `Account::certify_device` issues a certificate on the device that holds the identity key. A linked device has the account's address; it signs receipts and attestations with its device key until phase 3 ties those to the account.

Planned: signed receive-key batches on the chain (spec/01 §3), light verification of the chain, wallet (phase 4), encrypted key storage (recovery).

`Account::receive` with `background` is for a check that the user did not start. It publishes one-time keys only when no other device seems to be using the account ([ADR 0019](../../docs/adr/0019-message-notifications.md)). It keeps two notes in the account directory: `other-device`, a message came for keys that this device never had, and `keys-low`, since when the nodes have few keys.

Tests: `tests/send_collect.rs` (two accounts, three local nodes); `tests/messenger.rs` (two accounts chat by address); `tests/delivery.rs` (automatic delivery through three nodes to an account with a linked laptop, and to an account that has not published keys yet).
