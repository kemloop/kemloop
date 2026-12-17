# kemloop-cli

Command-line tool. Binary name: `kemloop`.

> Pre-alpha and not audited. Do not protect real data with it yet.

## File encryption (phase 0)

A port of the original encryption tool onto [`pq-crypto`](../pq-crypto/).

```sh
kemloop keygen alice          # writes alice.sk (mode 0600) and alice.pk, prints the fingerprint
kemloop fingerprint alice.pk  # SHA3-256 of the public key, to compare out of band
kemloop encrypt --to alice.pk photo.jpg photo.jpg.klpe
kemloop decrypt --key alice.sk photo.jpg.klpe photo.jpg
```

Use `-` as the input or output path for standard input or output. Formats: [spec/02-envelope.md](../../spec/02-envelope.md).

## Accounts, sending and collecting (phase 1)

An account lives in a directory: `--home DIR`, or `$KEMLOOP_HOME`, or `~/.kemloop` (layout in [`client-core`](../client-core/)).

```sh
kemloop identity new                       # creates the ML-DSA-65 identity, prints the address (kem1…)
kemloop identity show                      # address and fingerprint, to compare in person
kemloop identity export me.klvk            # identity public key

# The recipient creates a one-time receive key and gives the .pk file to the sender:
kemloop receive-key bob-receive.pk

# The sender encrypts, fragments and stores the file on mailbox nodes:
kemloop send --to kem1… --key bob-receive.pk --node /ip4/…/udp/4100/quic-v1/p2p/12D3Koo… \
             --receipt packet.klrc photo.jpg

# The recipient collects it with the receipt; nodes delete the fragments afterwards:
kemloop collect packet.klrc --node /ip4/…/p2p/12D3Koo… --out photo.jpg

# Check any Kemloop object (receipt, attestation, fragment, key):
kemloop verify packet.klrc
```

In phase 1 the receipt goes from sender to recipient by hand (any channel; it holds no content). With the chain it will be published there.

[`scripts/local-demo.sh`](../../scripts/local-demo.sh) runs the whole flow on one machine: three mailbox nodes, two accounts, one file.

## Conversations (phase 2)

Group and 1:1 chats with MLS and a post-quantum suite ([spec/06](../../spec/06-conversations.md), [`conversations`](../conversations/)). Each `chat` command reads or writes a conversation frame (`.klcm`); the frames travel with `send` and `collect` like any file, so the mailbox nodes see only encrypted packets.

```sh
kemloop chat key-package --out bob.kp      # Bob: give this to whoever will add him (one use)
kemloop chat create                        # Alice: prints the conversation id
kemloop chat add <id> bob.kp carol.kp --commit add.commit --welcome add.welcome
kemloop chat join add.welcome              # Bob and Carol: prints the id
kemloop chat send <id> "hello" --out m1    # send m1 to every other member
kemloop chat receive m1                    # prints "[<id>] kem1…: hello"
kemloop chat remove <id> kem1… --out rm    # send rm to every member, the removed one too
kemloop chat list                          # conversations and members
```

The state (MLS secrets and the list of conversations) is kept in `conversations.klcs` in the account directory, next to the identity key, and rewritten after every command. Messages are not stored: `receive` prints them.

[`scripts/chat-demo.sh`](../../scripts/chat-demo.sh) runs a whole group conversation on one machine: three mailbox nodes, three accounts, every frame carried as a packet, and a member removed who then cannot read the next message. CI runs it.

## Several devices (phase 2)

A second device gets its own key, certified by the device that holds the identity key ([ADR 0009](../../docs/adr/0009-device-keys.md)):

```sh
# On the new device (a new account directory): prints a QR code with the key fingerprint
kemloop --home ~/.kemloop device new --out laptop.klvk
# On the device with the identity key: check the carried key against the scanned QR text
kemloop device link laptop.klvk --fingerprint kemloop:link:3f9a… --out laptop.kldc
# Back on the new device
kemloop device install laptop.kldc
kemloop device show                        # same address, its own device fingerprint
```

Then the new device sends a key package (`chat key-package`) and any device of the account adds it to each conversation (`chat add`). `chat list` shows every device; `chat unlink <id> <fingerprint> --out commit` removes one device (for example a lost phone) while the account stays a member. `scripts/chat-demo.sh` covers linking, a message reaching both devices, and unlinking.

## Recovery (phase 2)

If the device that holds the identity key is lost, the account can come back in three ways ([spec/09](../../spec/09-recovery.md), [ADR 0010](../../docs/adr/0010-recovery-layers-1-and-2.md)). Each restores into a new, empty account directory, and every recovered key is checked against the account address.

```sh
# 1. Move the identity key to a new phone (both devices at hand).
kemloop --home ~/.kemloop recovery receive --out phone.pk          # new phone: shows a QR code
kemloop recovery send phone.pk --fingerprint kemloop:transfer:… --out id.sealed   # old phone
kemloop --home ~/.kemloop recovery accept id.sealed --account kem1…           # new phone

# 2. A passphrase backup (Argon2id + AES-256-GCM, 123 bytes); asks for the passphrase.
kemloop recovery backup --out kemloop.klbk
kemloop --home ~/.kemloop recovery restore-backup kemloop.klbk

# 3. Shares for trusted people or places: any 3 of 5 rebuild the key, fewer reveal nothing.
kemloop recovery split --threshold 3 --shares 5 --out-dir shares/
kemloop --home ~/.kemloop recovery combine share-1.klsh share-4.klsh share-5.klsh
```

Backups and shares can only be made on the device that holds the identity key. `--passphrase-file` reads the passphrase from a file (for scripts). A backup with its passphrase, or enough shares, control the account. [`scripts/recovery-demo.sh`](../../scripts/recovery-demo.sh) runs all three, and the refusals (wrong fingerprint, account or passphrase; too few, repeated or mixed shares), on one machine. CI runs it.

## Limits

- Secret keys and the conversation state are stored **unencrypted** (file mode 0600). Passphrase backups (`kemloop recovery backup`) are separate files; encrypting the key files on the device itself is left to the app and the operating system.
- A linked device signs receipts and attestations with its device key, not the identity key, until phase 3.
- Conversation frames are carried by hand (receive keys and receipts are exchanged out of band); the app automates this.
- Whole files are held in memory; single packets are limited to 64 MiB (streaming suite planned).
