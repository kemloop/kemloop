# Architecture decision records (ADR)

Each important technical decision has a file `NNNN-title.md` with: context, decision, alternatives and consequences. Status: proposed, accepted, superseded.

| ADR | Title | Status |
|---|---|---|
| [0001](0001-chain-cosmos-sdk.md) | Chain on Cosmos SDK v0.55 + CometBFT v0.40 | Accepted |
| [0002](0002-chat-openmls.md) | Conversations with OpenMLS and PQ suites | Accepted |
| [0003](0003-rust-crypto.md) | Cryptographic implementations in Rust | Accepted |
| [0004](0004-license.md) | License: Apache-2.0 | Accepted |
| [0005](0005-hash.md) | Hash functions: SHA3-256 and BLAKE3 | Accepted |
| [0006](0006-envelope-format.md) | Envelope format v1 | Accepted |
| [0007](0007-addresses.md) | Account addresses follow the Cosmos SDK derivation | Accepted |
| [0008](0008-mls-suite-and-identity-binding.md) | MLS cipher suite and identity binding for conversations | Accepted |
| [0009](0009-device-keys.md) | Device keys certified by the identity key | Accepted |
| [0010](0010-recovery-layers-1-and-2.md) | Account recovery, layers 1 and 2 | Accepted |
| [0011](0011-automatic-delivery.md) | Automatic delivery with directory nodes, one-time keys and an inbox | Accepted |
| [0012](0012-node-in-the-app.md) | The node runs inside the desktop app and is found on the local network | Accepted |
| [0013](0013-app-updates.md) | The app updates itself from signed releases | Accepted |
| [0014](0014-chat-between-homes.md) | Homes reach each other through public bridges (iroh) | Accepted; partly changed by 0016 |
| [0015](0015-network-explorer.md) | The network explorer is a page of the website that reads a summary file | Accepted |
| [0016](0016-open-network.md) | One open network that devices enter by themselves | Accepted |
| [0017](0017-test-chain-in-the-app.md) | Wallets and rewards are tried out on a test chain kept by one computer | Accepted |
| [0018](0018-message-queue-and-acknowledgements.md) | Messages wait in a queue, and the other side acknowledges them | Accepted |
| [0019](0019-message-notifications.md) | The device itself looks for new messages, without a push service | Accepted |
| [0020](0020-account-backup-in-the-app.md) | One file with a password brings the account to another device | Accepted |
| [0021](0021-blocking-people.md) | Blocking happens on the user's device, and nobody is told | Accepted |
| [0022](0022-no-message-lost-on-the-device.md) | Messages are stored before they are forgotten, and last-resort keys | Accepted |
| [0024](0024-node-always-on.md) | The node stays on if the user chooses it | Accepted |
| [0025](0025-late-and-expired-messages.md) | A late message does not hold back the others, and an expired one can be sent again | Accepted |
| [0026](0026-photos-and-files-in-chats.md) | Photos are drawn again before they are sent, and files go as they are | Accepted |
| [0027](0027-editing-and-deleting-messages.md) | The author of a message can edit or delete it on both sides | Accepted |
| [0028](0028-sealed-delivery.md) | Nodes deliver a message without knowing whose it is | Accepted |
| [0029](0029-voice-notes-and-chat-design.md) | Voice notes are sound without a container, and the chat gets one writing box | Accepted |
