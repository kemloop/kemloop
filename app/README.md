# app/ — the Kemloop phone app

Flutter app on top of the Rust core (`crates/client-core`, `crates/pq-crypto`), linked with [flutter_rust_bridge](https://github.com/fzyzcjy/flutter_rust_bridge). Android first (phase 2), then iOS and desktop. No technical words for the user; English and Spanish.

Package name: **`com.kemloop.app`** (fixed forever once on Google Play). `minSdk` 26 (Android 8.0), `targetSdk` 36 (required by Google Play since 31 August 2026).

## What the app does (issue #41: v0.1 part A, v0.2 part C)

- **Welcome**: creates the account on the phone (an ML-DSA-65 identity key, no phone number or email).
- **Account backup** (Settings) and **"I already have an account"** (welcome): a file with a password brings the account, its contacts and, if wanted, its wallets to another device, and the chats go on there. Messages are not in it ([ADR 0020](../docs/adr/0020-account-backup-in-the-app.md)).
- **Chats**: every contact with the last message of the chat with them, unread counts, and chats started by people who are not contacts yet. Add a contact from a pasted link or address; rename and remove. Contact links (`https://kemloop.com/add#kem1…`) that the phone opens, for example from the camera app, open the add screen already filled in.
- **Blocking**: from the contact's details, or above the chat of someone who is not a contact. What they write is discarded and they are not told; Settings › Blocked people undoes it ([ADR 0021](../docs/adr/0021-blocking-people.md)).
- **Conversation**: messages with one contact, end-to-end encrypted with MLS (spec/06). The chat is created when the first message is sent; a contact who has never opened Kemloop cannot be reached yet, and the app says so. A message shows as soon as it is written and leaves through a queue ([ADR 0018](../docs/adr/0018-message-queue-and-acknowledgements.md)); its mark is a clock while it waits, one check when it is sent, two when it arrived, and two blue ones when it was read. After a minute without success it says "Not sent" and offers a button to try again. A notice warns when a contact links or removes a device, so the user can check it was them.
- **Photos and files**: the button next to the text chooses one, of up to 10 MB, and shows it before it is sent. A photo is drawn again from its pixels, so it leaves without the place or other data; other files go as they are. Touching a file saves a copy; touching a photo opens it ([ADR 0026](../docs/adr/0026-photos-and-files-in-chats.md)).
- **Editing and deleting**: a long press on a message, or a right click, opens a menu to copy it and, if the user wrote it, edit or delete it, also for the other person. Its marks then tell how far the change got ([ADR 0027](../docs/adr/0027-editing-and-deleting-messages.md)).
- **My node** (computers): one button turns the computer into a mailbox node that runs inside the app; afterwards it starts with the app. The tab shows its state, connected devices and nodes, messages waiting and delivered, and space used. Windows asks once to let the local network reach it ([ADR 0012](../docs/adr/0012-node-in-the-app.md)). On phones the tab shows the node in use.
- **Wallet**: wallets of test coins without value, separate from the chat account and each made with one touch. Pay from a link or address, show a QR code to be paid, ask for test coins, and see the payments. It needs a computer with the test chain on ([ADR 0017](../docs/adr/0017-test-chain-in-the-app.md)).
- **Rewards** (in "My node"): what a node earns now, and why it goes up or down. The user picks whether a wallet collects them.
- **Test chain** (in "My node", Windows): turns on the chain that payments use, changes how many nodes the network needs, and lists the errors, to copy or delete.
- **Recent activity** (in the node tab): what the app and its node did and what failed, newest first. "See all" opens the whole list, where it can be filtered to problems, copied and deleted. It stays on the device, in `activity.log` next to the account folder (last 500 events), and never holds message text, contacts, accounts or packet ids. To report a failure, copy the list and paste it in the issue.
- **Network**: the app enters the global network by itself and also uses the nodes on its Wi-Fi and those set in Settings › Network (one multiaddress per line, normally none). It tries again every 15 seconds while it is not connected. Once connected it reads new messages when it opens, every 15 seconds while it is on screen (every 5 with a chat open), and when the list is pulled down. Coming online publishes the phone's one-time keys and key packages (spec/05 §7).
- **Who sees what**: the welcome screen says that the public bridge sees the IP address and that nodes see which account writes to which; accounts from earlier versions read it in a card before connecting. Settings › Global network turns it off. The node tab draws the nodes that answer, without places. A node that is on serves the whole network ([ADR 0016](../docs/adr/0016-open-network.md)). Links from "My code" name up to two nodes ([ADR 0014](../docs/adr/0014-chat-between-homes.md)).
- **My code**: the account's QR code and contact link (share or copy), and the security code (identity key fingerprint) to compare in person.
- **Notifications**: the app asks once whether to tell about new messages while it is not on screen. On Android a service looks about every 2 minutes, with a fixed icon, or a job every 15 minutes or more; on Windows, closing the window leaves the app next to the clock. They say how many messages there are, never who wrote or what ([ADR 0019](../docs/adr/0019-message-notifications.md)).
- **Updates**: when there is a new version, a short notice above the chats and in the node tab offers it with one button, and opens to say what is new (`whats_new.json`). The app looks when it opens, every hour, and when the user comes back to it; Settings has a button to look now and a switch to stop the automatic check ([ADR 0013](../docs/adr/0013-app-updates.md)).
- **Settings**: text size (normal, large, largest; never smaller than the phone's own setting), network, my code, version.

The look follows [docs/brand.md](../docs/brand.md): colors and text styles in `lib/theme.dart`, icons in `lib/brand_icons.dart`, fonts in `assets/fonts/`. It has a light and a dark mode: it follows the device unless the user picks one in Settings.

Not yet: starting with Windows, group chats in the app, copies of sent messages on the account's other devices, scanning QR codes inside the app (an F-Droid-compatible scanner), keys wrapped by the Android Keystore, messages in the backup, using one account on several devices, money with value and My Roots (phases 3–4).

## Layout

| Path | What it is |
|---|---|
| `lib/main.dart` | Starts the Rust library, opens the app's private storage, runs the app |
| `lib/app.dart` | Theme, languages, text size, welcome or home |
| `lib/core.dart` | `Core`: what the screens need from Rust; `FfiCore` calls the bridge |
| `lib/messenger.dart` | `Messenger`: connects to the network and reads new messages while the app is on screen |
| `lib/node.dart` | `NodeController`: turns this computer's node on and off |
| `lib/notifications.dart` | `NotificationController`: the user's choice and the notifications. `Background.kt` and `Notifications.kt` do the Android part; `windows/runner/tray.cpp` the Windows one |
| `lib/wallet.dart`, `lib/test_chain.dart` | `WalletController` and `TestChainController`: wallets and rewards, and the chain this computer keeps |
| `lib/always_on.dart` | `AlwaysOnController`: opens with Windows and keeps the computer awake for its node; `always_on.cpp` does the Windows part |
| `lib/update.dart` | `UpdateController`: finds, downloads and installs new versions; `Updates.kt` does the Android part |
| `lib/backup.dart`, `lib/screens/backup_screen.dart`, `lib/screens/restore_screen.dart` | The account backup: the device's dialogs to save and open it, and its screens |
| `lib/photo.dart`, `lib/screens/attach.dart`, `lib/screens/chat_file.dart` | Photos and files: taking the pixels of a photo, choosing and showing what will be sent, and how it looks in the chat |
| `lib/screens/message_menu.dart` | The menu of a message, the question before deleting it, and the bar shown while editing |
| `lib/screens/block.dart` | Blocking: the question, the bar above a stranger's chat, and the list in Settings |
| `lib/activity.dart`, `lib/screens/activity_screen.dart` | The activity log on screen; it is kept by `rust/src/journal.rs` |
| `lib/screens/` | One file per screen |
| `lib/l10n/` | Strings (`app_en.arb`, `app_es.arb`); `generated/` is produced by `flutter gen-l10n` |
| `lib/links.dart` | Contact and wallet links handed over by `MainActivity.kt` |
| `lib/src/rust/` | Generated Dart bindings (do not edit) |
| `rust/` | The bridge crate `kemloop_bridge` (workspace member): `src/api/` is what Dart sees |
| `rust_builder/` | Builds the Rust library for each Android ABI during the Gradle build (cargokit) |
| `android/` | Android project; `app/src/main/res/xml/data_extraction_rules.xml` keeps keys out of Android backup |
| `test/` | Widget tests with an in-memory `FakeCore` (no Rust needed) |

## Build and test

Needs Flutter 3.50.3, the Rust toolchain of the repository, and for APKs the Android SDK and NDK.

```sh
cd app
flutter pub get
flutter analyze
flutter test                       # widget tests, no phone needed
scripts/check-android-notifications.sh APK PHONE_PEER   # on an emulator, from the repository root
cargo test -p kemloop_bridge       # the bridge's Rust tests (from the repository root)

go build -C ../chain -o /tmp/kemloopd ./cmd/kemloopd
KEMLOOPD=/tmp/kemloopd cargo test -p kemloop_bridge --test wallet   # payments on a real test chain

rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
flutter build apk --debug          # build/app/outputs/flutter-apk/app-debug.apk
```

After changing `rust/src/api/`, regenerate the bindings with `flutter_rust_bridge_codegen generate` (version 2.13.0) and run `cargo fmt --all`; after changing an `.arb` file, run `flutter gen-l10n`. CI fails if either is out of date.

## Windows

`flutter build windows --release` on Windows builds the app, and [`windows/installer.iss`](windows/installer.iss) (Inno Setup 6) packs it in an installer for the current user. The `app-release` workflow does both, installs the result and checks that the app opens. The account is in `%APPDATA%\Kemloop\Kemloop\account` and the node's data in `…\node`; wallets are in `…\wallets` and the test chain in `…\chain`; uninstalling keeps all of it, and the firewall rule ("Kemloop node …"). Contact links do not open the Windows app yet: paste them in the add screen. The installer is not signed yet, so Windows SmartScreen warns before running it.

The test chain is `kemloopd.exe`, next to `kemloop.exe`; without it the app does not offer the chain. The workflow builds it. To have it in a build of your own, run `go build` in `chain/` with `CGO_ENABLED=0 GOOS=windows`, or set the variable `KEMLOOPD` to its path.

## Test APK

Every CI run builds a debug APK and publishes it as the `kemloop-test-apk` artifact of the "Android app" job, with its SHA-256. It is signed with the CI runner's temporary debug key, so installing a newer test build may require uninstalling the previous one (which deletes the test account). Signed test versions for the website are made by the `app-release` workflow ([android-release-plan.md](../docs/android-release-plan.md) §7). Reproducible builds, Google Play and F-Droid come with issue #42.

## Storage and security

The account lives in the app's private storage (`<app support dir>/account`, the same layout as `kemloop --home`: `identity.klik`, `receive/`, `attestations/`, plus `contacts.json`, `conversations.klcs` with the MLS state and `history.json` with the messages, at most 5000 per chat). Wallets are in `<app support dir>/wallets`, one key each. Android backup and device transfer are turned off for all of it: moving an account uses the backup file (spec/09 §5), and `backup.json` remembers what the last one held. The key files and the message history are not yet encrypted with a Keystore key; until then a rooted phone or a forensic copy exposes them. Not audited: do not use it for anything important yet.
