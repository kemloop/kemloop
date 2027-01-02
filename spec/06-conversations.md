# 06 — Conversations

Status: **v0.4** (2027-01-01: changes of a message, §3.2, photos, files and voice messages, §3.3, and sealed delivery, §4.1; v0.3 on 2026-12-26 with acknowledgements, §3.1; v0.2 on 2026-12-17 with devices); §4 gained key packages on directory nodes on 2026-12-19 ([ADR 0011](../docs/adr/0011-automatic-delivery.md)). Implemented by `crates/conversations` ([ADR 0002](../docs/adr/0002-chat-openmls.md), [ADR 0008](../docs/adr/0008-mls-suite-and-identity-binding.md)). Test vectors: [`test-vectors/kemloop/conversations-v1.json`](test-vectors/kemloop/conversations-v1.json), checked by `crates/conversations/tests/conversation_vectors.rs` (OpenMLS), by the chain (`chain/x/identity/types/keypackage_vectors_test.go`: key package signatures with Cloudflare CIRCL) and by `tools/check_conversations.py` (structure and identity binding, from this chapter and RFC 9420 alone).

A **conversation** is a chat between two or more accounts. Kemloop does not define its own group protocol: a conversation is an MLS group ([RFC 9420](https://www.rfc-editor.org/rfc/rfc9420)). This chapter fixes the MLS profile Kemloop uses, how a member is tied to its Kemloop identity, and how MLS messages travel through mailboxes. A two-person chat is a group of two.

## 1. MLS profile

| Item | Value |
|---|---|
| Protocol version | MLS 1.0 |
| Cipher suite | `MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65`: KEM ML-KEM-768, AEAD AES-256-GCM, hash SHA-384, signatures ML-DSA-65 (pure mode, empty context). Defined in [draft-ietf-mls-pq-ciphersuites-06](https://datatracker.ietf.org/doc/draft-ietf-mls-pq-ciphersuites/); MLS code point `0x0021` until IANA assigns the final one. Kemloop suite id `0x0401` ([00](00-conventions.md)) |
| Credential | Basic credential (type `0x0001`). Its identity is the member's 20-byte address ([01](01-identities-and-addresses.md)), or, for a linked device, its device certificate (`KLDC`, [01](01-identities-and-addresses.md) §6) |
| Signature key | The account's identity key (the raw 1952-byte ML-DSA-65 public key behind its address), or the device key named by the certificate |
| Wire format | Every group message (application messages and commits) is a `PrivateMessage`. `PublicMessage` is refused |
| Welcome | Carries the ratchet tree extension, so a new member needs nothing else to join |
| Key package lifetime | 84 days from creation, valid from one hour before it (clock skew margin); the default of the reference implementation |
| Proposals | Sent only inside commits. Standalone proposals are refused in v0.1 |

Sizes with this suite: a key package is about 11 KB (two ML-KEM-768 keys, an ML-DSA-65 key and two signatures), a welcome for one new member about 19 KB, a short chat message about 3.4 KB (one ML-DSA-65 signature inside the ciphertext).

## 2. Identity binding

Each device of an account is its own member of the group (its own leaf). A leaf (in a key package, a welcome's ratchet tree or a commit) is accepted only if its credential is bound to its signature key:

```text
if len(credential.identity) == 20:      # the identity key signs
    credential.identity == SHA-256(signature_key)[0..20]
else:                                   # a linked device signs
    cert = KLDC(credential.identity)    # 01 §6: exact length, valid signature by cert.account_key
    cert.device_key == signature_key
```

The leaf then speaks for the account `SHA-256(signature_key)[0..20]`, or `SHA-256(cert.account_key)[0..20]` for a device. Messages from any device of an account are shown as from that account. An implementation MUST check this for every key package before adding it, for every member of a group it joins from a welcome, and for the sender of every message it accepts. A key package with valid MLS signatures but a credential that is not bound to its key (for example one signed by Mallory's key that claims Alice's address, or that carries Alice's laptop certificate) MUST be refused; the vectors include both.

The binding proves only that the member holds the key of that address. Whether the address belongs to the person the user means is checked out of band (fingerprint or QR comparison) and against the chain, where `x/identity` maps an address to its registered key.

## 3. Frames (`KLCM`)

Every MLS message that Kemloop sends is wrapped in a frame:

| Field | Size | Meaning |
|---|---|---|
| prefix | 7 | `"KLCM" ‖ 0x01 ‖ 0x0401` (magic, format version, suite) |
| `kind` | 1 | `0x01` key package, `0x02` welcome, `0x03` group message, `0x04` acknowledgements, `0x05` file, `0x06` change |
| `mls` | rest | The TLS-encoded `MLSMessage` (RFC 9420 §6) |

A frame with another magic, version or suite, an unknown kind, fewer than 8 bytes, an MLS message of a different type than `kind` states, or bytes after the MLS message MUST be refused.

| Kind | MLS wire format | Sent to |
|---|---|---|
| key package | `mls_key_package` (5) | Whoever will add the sender to a conversation |
| welcome | `mls_welcome` (3) | Each new member |
| group message | `mls_private_message` (2), content type application or commit | Every current member except the sender; for a commit that removes members, also the removed members |
| acknowledgements | `mls_private_message` (2), content type application | Every current member except the sender |
| file | `mls_private_message` (2), content type application | Every current member except the sender |
| change | `mls_private_message` (2), content type application | Every current member except the sender |

### 3.1 Acknowledgements (`KLAK`)

A device tells the others which messages arrived and which were read with a frame of kind `0x04`. Inside the MLS message:

```text
KLAK = "KLAK" ‖ 0x01 ‖ n × (status u8 ‖ message_id(16))        0 ≤ n ≤ 100
message_id = SHA3-256(KLCM frame of the message)[0..16]
```

| `status` | Meaning |
|---|---|
| `0x01` | Delivered: a device collected and decrypted the message |
| `0x02` | Read: the user had the chat open with the message in it. It implies delivered |

The id is never sent with the message: both sides compute it from the frame, so messages keep their format. A sender that tries again MUST send the same frame, which keeps its id and which MLS refuses if it had already arrived, unless the epoch changed in between.

A receiver accepts an acknowledgement only from another member, ignores ids it does not know and statuses it does not know, and never moves a message back (read to delivered). A content of another length or version is ignored. Acknowledgements are not acknowledged. A client SHOULD NOT send them to accounts that its user has neither added nor written to: they show that the account is in use. A client that does not know kind `0x04` refuses the frame, as §3 says, and loses nothing else.

### 3.2 Changes of a message (`KLED`)

The author of a message edits or deletes it with a frame of kind `0x06` ([ADR 0027](../docs/adr/0027-editing-and-deleting-messages.md)). Inside the MLS message:

```text
KLED = "KLED" ‖ 0x01 ‖ op u8 ‖ revision u32 ‖ message_id(16) ‖ text
```

| `op` | Meaning | `text` |
|---|---|---|
| `0x01` | Edit | The whole new text, UTF-8, not empty |
| `0x02` | Delete | Empty |

`message_id` is that of the first frame of the message (§3.1), also in later changes of the same message. `revision` is 1 in the first change of a message and increases by one in each.

- A receiver MUST ignore a change unless its sender is the author of the message it names.
- It applies a change only if its `revision` is greater than the last one applied, and none after a deletion. When it deletes a message it MUST also delete what it stored of its content.
- If it does not have the message, which may be late, it shows the change in its place, and discards the message if it arrives afterwards.
- It acknowledges a change like a message (§3.1), by the id of the change's own frame, also one it had already applied. It says "read" only once the user had the chat open with the change in it.
- A content of another length or version, or with an unknown `op`, is ignored. A client that does not know kind `0x06` refuses the frame and goes on showing the message as it was.

A deletion is a request to the other devices: nothing proves that they kept no copy, and a client MUST NOT tell its user otherwise.

### 3.3 Photos, files and voice messages (`KLFL`)

A photo, a file or a voice message is a message with a frame of kind `0x05` ([ADR 0026](../docs/adr/0026-photos-and-files-in-chats.md)). Inside the MLS message:

```text
KLFL = "KLFL" ‖ 0x01 ‖ kind u8 ‖ meta_len u16 ‖ meta ‖ data        1 ≤ |data| ≤ 10 485 760
```

Integers are big-endian.

| `kind` | What it is | `meta` | `data` |
|---|---|---|---|
| `0x01` | Photo | Empty | A JPEG image, with the restrictions below |
| `0x02` | File | Its name, UTF-8 | Its bytes, unchanged |
| `0x03` | Voice message | `duration_ms u32 ‖ levels`, 0 to 64 bytes of `levels` | The recording |

- **Photos carry only the image.** Before the scan data, a photo MUST have no segments other than a 14-byte JFIF header without a thumbnail (`APP0`), tables (`DQT`, `DHT`, `DRI`) and one frame header (`SOF0`, `SOF1` or `SOF2`) with sides of 1 to 4096 pixels, and it MUST end with `EOI`. A client SHOULD make it from the pixels of the original instead of removing data from it. A receiver MUST discard any other photo. This check covers the header; it cannot stop a modified client from hiding data in the image itself.
- **Names** are for showing and for suggesting where to save. Sender and receiver MUST reduce a name to its last part after `/` or `\`, remove control characters and invisible ones that change the direction of the text, and keep it within 200 bytes.
- `levels` is how loud the recording is along its length, evenly spaced, from 0 to 255, to draw it. `duration_ms` comes from the sender and can be false.
- It is acknowledged, and can be deleted (§3.2), like any message. It cannot be edited.
- A content of another version, size or `kind` is ignored. A client that does not know kind `0x05` refuses the frame.
- A client MUST NOT open a received file by itself, and SHOULD NOT decode a photo of someone who is not a contact before the user asks.

## 4. Transport over mailboxes

A frame is the content of an ordinary mailbox packet ([03](03-packets-and-receipts.md), [05](05-mailbox-protocol.md)). Each recipient gets its own packet, encrypted with the envelope of [02](02-envelope.md) to one of that recipient's one-time receive keys, so a mailbox node sees neither the conversation nor the group size. A message to a group of *n* therefore costs *n − 1* packets; the MLS ciphertext inside is the same for everyone.

Between devices that support it, a frame travels sealed instead (§4.1), and nodes do not learn whose it is.

With automatic delivery ([05](05-mailbox-protocol.md) §7), a client starts a conversation by taking one key package (`KLPR` of kind 2) per device of each contact from their directory nodes, and sends the welcome and every later frame with one packet per device of each other member, through the recipient's inbox. A device keeps `3` key packages on each of its directory nodes and publishes more when fewer than `2` are left on any of them. The reference client (`client-core`, module `messenger`) does this; it does not yet send frames to the account's own other devices (open point below).

MLS needs group messages to be processed in epoch order. A client that collects a message for a later epoch before the commit that starts that epoch keeps it and retries after the next commit; it does the same with a message of a conversation whose welcome has not arrived (at most for 72 hours). Within an epoch, the reference implementation reads a message up to 200 generations older than the last one it read from the same sender (ADR 0025). The reference implementation keeps no keys of past epochs, so a message that arrives after a later commit was processed cannot be decrypted (see the open points).

### 4.1 Sealed delivery

Each device of a conversation has a **delivery secret**, from which the members derive its inboxes and the keys of its envelopes ([05](05-mailbox-protocol.md) §12.3). It is an MLS exported secret (RFC 9420 §8.5) of the current epoch:

```text
S = MLS-Exporter("kemloop/sealed-delivery/v1", fingerprint(32) of the device's signature key, 32)
```

- It changes with each commit. A device goes on reading the inboxes of the secret before for 72 hours.
- Linked devices of one account have different secrets, so each has its own inboxes.
- A device that reads its sealed inboxes lists the extension type `0xf4b1` (private use) in the `capabilities.extensions` of its leaf. No message carries an extension of that type. Devices whose leaf does not list it may say so later with a hello ([05](05-mailbox-protocol.md) §12.5).
- Welcomes, and frames for an account with a device that does not support it, go through the inbox of the account.

## 5. Group operations

- **Create**: one member creates the group (random group id) at epoch 0.
- **Add**: a member collects key packages from the new members (one per new member, each used once), sends a commit to the existing members and a welcome to the new ones. The epoch increases by one.
- **Remove**: a member sends a commit removing the given leaves. Removing an account removes every device of it; **unlinking** removes one device (for example a lost phone) and leaves the account's other devices in the group. A removed device learns it was removed and cannot decrypt anything sent afterwards.
- **Send**: an application message encrypted for the current epoch.

The vectors' transcript shows one of each, frame by frame: Alice creates a group, adds Bob (commit at epoch 0, welcome), then Alice and Bob exchange one message each at epoch 1.

## 6. Test vectors

`conversations-v1.json` has three parts:

- `frames`: valid and invalid frame headers with the expected result.
- `key_packages`: key packages of the identities with seeds `a1…` and `b0…` of `identity-v1.json` (their `signature_key` equals the raw key in that file's `KLVK`), one of Alice's laptop (device key `d1…`, credential = its certificate in `device-v1.json`), and two forged key packages that must fail the identity binding. Each states its credential, the account it speaks for and whether it is valid. `generated_at` is the time at which every lifetime must be valid.
- `transcript`: the frames of §5 with the group id, epoch and content type of each group message, and the plaintext of each application message.

MLS output is randomised (HPKE encapsulation, hedged signatures, fresh group secrets), so these vectors cannot be reproduced byte for byte: an implementation checks that it accepts or refuses each item as stated. Decrypting the transcript needs the private keys of its members, which the vectors do not contain (see the open points).

## Open points

- **[O]** Decryptable transcripts: vectors that an independent implementation can decrypt need the members' HPKE private keys and a deterministic random source in the reference code.
- **[O]** Final IANA code points for the suite; a change of the wire format gets a new Kemloop suite id.
- **[O]** Order within a second: inboxes order entries by the sender's `created_at` in seconds. The app gives each frame a later second than the one before, so its messages keep their order; another client that does not may see two messages of the same second in either order. For the same reason a message can come before the welcome of its conversation: a device must try again, after the other packets of the same inbox reading, the frames it could not apply.
- **[O]** Sending frames to the account's own other devices, so that every device of the sender sees the conversation.
- **[O]** Late messages: how many past epochs a client keeps decryptable, weighed against forward secrecy.
- **[O]** Adding a newly linked device to every conversation of the account automatically (any device of the account can add it; the app will do it after linking).
