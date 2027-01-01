# ADR 0020: One file with a password brings the account to another device

Status: **accepted** (2027-01-01, project lead). The number 0019 belongs to the work on notifications (#101).

## Context

Whoever loses the phone, or uninstalls the app on Android, loses the account (#102). The command line has three recovery methods ([ADR 0010](0010-recovery-layers-1-and-2.md)), but they bring back only the identity key. In the app that is not enough, for two reasons:

- **The contacts and the wallets are lost**, and wallets hold keys of their own ([ADR 0017](0017-test-chain-in-the-app.md)).
- **The chats stop working, and nobody is told.** The conversation keys (MLS) were only on the lost device. Besides, that device left one-time keys on the nodes, for up to 30 days. A contact who writes takes one of them, and the message stays at one check forever because nobody can open it.

## Decision

1. **One file with a password** (`KLBA`, suite `0x0503`, [spec/09 §5](../../spec/09-recovery.md)). It holds the identity seed, the contacts, the addresses of the people with a chat and, if the user wants, the keys of the wallets. The encryption is that of the passphrase backup: Argon2id (64 MiB, 3 passes) and AES-256-GCM. People keep these files in cloud storage, so nothing in clear says whose it is, and padding hides how many contacts there are.
2. **The password** has at least 12 characters, and the app can suggest one of 99 bits. Spaces around it do not count, and accents are normalized, because phones and computers write them differently.
3. **Wallets go in the file, and can be left out.** They stay separate from the chat account for everyone else: only who opens the file sees them together.
4. **The device's own dialogs** save and open the file (`file_picker`, MIT), without asking for permissions. On Android they also reach Google Drive and similar services.
5. **The recovered device takes the old one-time keys away** from each directory node, the first time that the node answers, and publishes its own. It uses a request that nodes already have, so nodes do not change.
6. **It starts each chat again by itself**, so that contacts do not go on writing to keys that are lost. The contact's app goes on in the same chat, sends again what had not arrived, and shows a notice: "Ana now uses their account on a new device. If you did not expect this, check with Ana in person." Strangers whom the user never answered are not told.
7. **Settings says when the last backup was made**, and warns if there is none or if it lacks contacts or wallets added later.

## Alternatives considered

- **The `KLBK` file of the command line.** It holds only the identity seed, and shows the address in clear.
- **Messages in the backup.** People expect them, but the file would have to be made again every day to be useful, and one leaked password would open every past conversation. It can be added as a separate choice.
- **Moving the account with a QR code, and using it on two devices at once.** Both need a QR scanner in the app and, for two devices, copies of sent messages among them. They come later in #102. The file also covers changing phones.
- **Shares for trusted people in the app.** Useful, but harder to explain. They stay in the command line for now.
- **Android's own backup.** It would hand the keys to the phone's cloud account.
- **Asking the nodes to delete the old keys** with a new signed request. Cleaner, but it needs every node to update first.

## Consequences

- Old messages do not come back: they are only on the device that had them.
- **The file and its password control the account.** Losing the password means losing the backup; nobody can reset it.
- **One device at a time.** If the old one is still in use, both hold the same key: messages reach only the new one, and the old one may publish keys that the new one cannot use. The app says so. Using several at once is what linked devices are for ([ADR 0009](0009-device-keys.md)).
- Whoever steals the key can also start the chats again and receive what had not arrived. The notice is what gives it away.
- A directory node that is off during the recovery is cleaned when it answers. Until then, a contact could still take an old key from it.
- The contact needs this version to go on in the same chat. Earlier ones show the recovered account as a second chat.
- Contacts and wallets added after the last backup are not in it.
- The account's linked devices lose a few one-time keys in the cleaning, and publish more when they run low.
