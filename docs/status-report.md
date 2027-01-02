# Status report

A dated summary of where the project stands: what is done, how it was checked, and what comes next. It complements the [changelog](../CHANGELOG.md) (what changed), the [decision log](decision-log.md) and [ADRs](adr/README.md) (why), and the [milestones](milestones.md) (the plan). Newest report first.

## 2027-01-02: app v0.10.0 prepared

Version 0.10.0 gathers what was written after 0.9.0: photos, files and voice notes ([ADR 0026](adr/0026-photos-and-files-in-chats.md), [ADR 0029](adr/0029-voice-notes-and-chat-design.md)), editing and deleting ([ADR 0027](adr/0027-editing-and-deleting-messages.md)), sealed delivery ([ADR 0028](adr/0028-sealed-delivery.md)), late and expired messages ([ADR 0025](adr/0025-late-and-expired-messages.md)), a node that stays on ([ADR 0024](adr/0024-node-always-on.md)), short notices, the changes to payments and Chats, and the choice of language. It is published only with the project lead's approval.

None of it has been tried on real phones. The [list of tests](../gitbook/project/help-test.md) has five new ones, 17 to 21.

## 2027-01-01: photos and files in chats

Written, not released ([ADR 0026](adr/0026-photos-and-files-in-chats.md)). A chat carries photos and files of up to 10 MB, and photos leave without the place where they were taken. Checked with two devices and a node on one computer: a file of 10 MB was sent in 2.6 seconds and had arrived 2.9 seconds after the start. The screens were checked with an in-memory core. Not checked yet: a real phone with a real computer, and a slow connection.

## 2027-01-01: editing and deleting messages

Written, not released ([ADR 0027](adr/0027-editing-and-deleting-messages.md)). The author of a message can correct it or delete it, and it changes on the other device too. Checked with two devices and a node in a test, and the screens with an in-memory core. Not checked yet: real phones, and a chat with someone who has an earlier version.

## 2027-01-01: sealed delivery

Written, not released ([ADR 0028](adr/0028-sealed-delivery.md)): step 2 of [PRP-0003](proposals/PRP-0003-metadata-privacy.md).

| Check | Result |
|---|---|
| The gate of step 2: nothing that three nodes store about messages has an address, key or fingerprint of the two people who write (`crates/client-core/tests/sealed.rs`) | Passed |
| Accounts and nodes of app 0.9.0 and of this version, in twelve combinations, updating each side in the middle of a chat | Passed, by hand |
| Formal models: who can deliver and delete, and that nodes cannot tell who writes to whom | Proven; with signed receipts, the model finds the difference |

Not checked yet: real phones.

## 2027-01-01: a node that stays on

Written, not released ([ADR 0024](adr/0024-node-always-on.md)). The Windows app can open by itself when the user signs in and keep the computer awake, if the user chooses it. The checks are listed there.

Not checked yet: a real restart, a real computer left alone for hours, and how much power it uses.

## 2027-01-01: payments with app v0.9.0

The project lead received 3 TKEM and paid 2 TKEM with v0.9.0 on a Windows computer. The balance, 97 TKEM, matches the list of payments, which kept those made with v0.8.2. The names, the scanner and the button in chats were not mentioned, so they stay as not checked.

Found in that test: the wallet and the amount could be changed while the app said "Sending…". The payment itself used what was there when it started. The next version closes those fields until there is an answer.

## 2027-01-01: late and expired messages

Written, not released ([ADR 0025](adr/0025-late-and-expired-messages.md)). A packet whose nodes are off does not hold back the others, and a message that nobody confirmed in 72 hours can be sent again. A test with the earlier code received none of the nine messages that came after a missing one; now all arrive. Not checked yet: real phones, and nodes that really go off and come back.

## 2027-01-01: two ways to lose messages, fixed

A review of the project found that messages were lost if the app closed while reading them, and that a contact who was off could receive only 9 messages in a network with one node. Both were reproduced with tests, and corrected for app 0.9.0 ([ADR 0022](adr/0022-no-message-lost-on-the-device.md)).

| Check | Result |
|---|---|
| The app stops after reading and before storing, twice, and another message arrives: everything comes back in order, once (`crates/client-core/tests/offline.rs`) | Passed |
| The app stops after storing and before the core notes it: nothing shows twice, and the chat goes on (`app/rust/tests/chat.rs`) | Passed |
| One node, a device that is off: 6 chats and 15 messages arrive when it returns (`offline.rs`) | Passed |

Not checked yet: real phones, and a network that mixes versions.

## 2027-01-01: notifications with the app closed

Written, not released ([ADR 0019](adr/0019-message-notifications.md)). The checks are listed there; they run in CI, on an Android 14 emulator and on Windows.

Not checked yet: real phones, where some makers end apps in the background; how much battery the fast notifications use; and how the notification looks on Windows.

## 2027-01-01: first real payments, and what they asked for

The project lead tried payments with app v0.8.2, on a Windows computer: 100 test coins arrived, a payment of 1 TKEM came in, one of 5 TKEM went out, and the balance was 96 TKEM. So making a wallet works again on a real device. Not known: on which device the other wallet was, and whether node rewards were tried.

From that test came four changes for the next version, v0.9.0: only the address when sharing a wallet, a scanner when paying, a button to pay a wallet that arrives in a message, and names for other people's wallets.

| Check | Result |
|---|---|
| Names are saved, removed and travel in the backup; addresses are found in a text, and contact links are left out (`cargo test`) | Passed |
| A wallet pays another through the node that keeps the chain (`app/rust/tests/wallet.rs`, real chain) | Passed |
| App tests: only the address is copied; the button in a message opens the payment, and does not show for accounts or for own messages; a chat account cannot be paid; a code that is not of a wallet is refused | Passed |
| The scanner with a real camera | **Not checked**: it needs a phone |

## 2027-01-01: making a wallet failed in 0.8.0 and 0.8.1

The project lead tried to make the first wallet on an Android phone and the app said "Something went wrong". It fails on every new installation, on Android and Windows: wallets are saved in a folder of their own, and nothing made that folder. The automatic tests gave the code a folder that already existed, so they passed.

App v0.8.2 makes the folder. The tests now start without it, as the app does, and failed before the fix. Until someone updates, payments and rewards cannot be tried. Not checked yet: v0.8.2 on a real device.

## 2026-12-26: payments and rewards to try out in the app

Written for app v0.8.0 ([ADR 0017](adr/0017-test-chain-in-the-app.md)), with test coins that have no value and a chain kept by one computer.

| Check | Result |
|---|---|
| A wallet on one device gets coins, pays, and reads its payments through the node of another computer that keeps the chain (`app/rust/tests/wallet.rs`, real chain) | Passed |
| The node earns after its first period; the price rises when more nodes are wanted; a refused payment appears in the list of errors; balances survive a restart (`crates/payments/tests/chain.rs`, real chain) | Passed |
| Genesis has 15 % in the reward fund and no inflation; the rule stays within its limits (`go test ./...` in `chain/`) | Passed |
| App tests: one touch makes a wallet, unclear amounts are refused, an unconfirmed payment warns before paying again, another chain is used only if the user says so | Passed |

Not checked yet: real devices, and a chain that runs for weeks. A node proves only that it is on, not that it stores anything, so these rewards must not have value.

## 2026-12-26: app v0.7.0 on mobile data, and v0.6.1

The project lead updated the Windows laptop (with its node) and the Android phones to app v0.7.0, turned off the Wi-Fi of one phone, and wrote in both directions. **The messages arrived both ways on mobile data.**

It also showed a problem: messages sent from the phone take much longer to leave than those from the laptop. The cause is not known yet. The project lead asks that a message appears at once when sent, shows whether it was sent, received and read, and offers a small button to try again when it fails.

With v0.6.1, the same day: the laptop and the phone were updated, the messages were kept and the node connected again. The notice of a new version had appeared on the phone for the first time with v0.6.0.

Not confirmed: that the laptop updated with the button and opened again by itself. Not tried yet: a new account on a phone that was never on the Wi-Fi of a node (the chat of this test already existed), and nodes in more than one home.

## 2026-12-26: entering the global network without a Wi-Fi

The code for one open network that the app enters by itself is written ([ADR 0016](adr/0016-open-network.md), accepted, for app v0.7.0).

| Check | Result |
|---|---|
| Two new accounts that share no Wi-Fi and no node in their link chat through a stranger's node (`app/rust/tests/outside.rs`, local bridge) | Passed |
| A new device finds 1 and then 3 nodes knowing none; one leaves, and the next device still enters (`crates/mailbox-node/tests/entry.rs`) | Passed |
| Neither end of a connection outside the own network learns the IP address of the other (the gate of step 1 of [PRP-0003](proposals/PRP-0003-metadata-privacy.md)), a node tells a stranger none, and a device refuses to connect directly to an address that a peer told | Passed |
| App tests: nothing connects before the notice, earlier accounts read it first, the node tab has no switch | Passed |
| The first one, through the real public bridges, from GitHub (`public-bridges.yml`) | Passed (2026-12-26, in a test network of its own) |

**What is missing for a network that is always available:** nodes. Today there is one, on the project lead's laptop, and while it is off nobody can send or receive. Three or more in different homes, some always on, are the next step; then bridges of the project or of volunteers.

Not checked when this was written: real phones (see the report above). Not checked yet: how many people the public bridges carry before limiting the traffic.

## 2026-12-26: first real test on mobile data

The project lead tried app v0.6.0 with a Windows laptop at home, its node on, and an Android phone on mobile data. After connecting the phone once to the home Wi-Fi with "Chat outside this Wi-Fi" on, **it worked on mobile data**.

It also showed two problems, corrected for the next version:

- The first attempts failed: the phone found no node and the message was not sent. A phone that was allowed outside only after leaving home had not kept its node, and a failed way through the bridge could cancel the one through the Wi-Fi. Both were reproduced or found in the code; the phone's log was not available to tell which one it met.
- After the update, the node of the laptop was off and had to be turned on by hand. The cause is not confirmed. The app now tries again when the node cannot start.

The project lead finds the steps impractical: people should reach the network by themselves, without a Wi-Fi first.

Not tried yet: two different homes, and whether the connection was direct or through the bridge.

## 2026-12-26: chat between different homes, ready to try

The code for chats between homes without servers of the project is written ([ADR 0014](adr/0014-chat-between-homes.md), app v0.6.0).

| Check | Result |
|---|---|
| Two people in separate networks that reach only a bridge, Ben with nothing but Ana's link | Connected in 2.3 s; messages arrived both ways |
| The same on one computer, with a local bridge (`app/rust/tests/outside.rs`, in CI) | Passed |
| Through the real public bridges, from GitHub (`public-bridges.yml`) | Passed |
| App tests: asks once, nothing goes out without permission, the link names the node | Passed |

Not checked yet: two real homes, phones on mobile data, and the direct connection between two routers (the tests above keep the traffic on the bridge).

## 2026-12-26: updates inside the app

The project lead asked how people find out about a new version. Until now they did not. App v0.5.0 tells them and installs it with one button (ADR 0013). It is checked by widget and Rust tests, and by CI, which updates the installed Windows app while it is open. Still to be seen: an update from a published release, and the Android installation on a real phone. Both need v0.5.0 installed and a later version published.

## 2026-12-26: first real test, computer and phone on one Wi-Fi

The project lead ran the test planned for the app's chats, with the published app v0.4.0: a Windows laptop with its node on, and an Android phone on the same home Wi-Fi.

| Step | Result |
|---|---|
| The node turned on in the Windows app | On, and reachable by other devices |
| The phone finds the node with no address typed | Yes: the phone reported "Connected through 1 node", and "My node" on the laptop showed 1 other device |
| Messages between the two accounts | Delivered in both directions |

Reported by the project lead, with screenshots of the laptop. Not tried yet: a message sent while the other device is off, the laptop sleeping and waking, more than two devices, other phones or routers, and long use.

## 2026-12-26: the node inside the app

The project lead tried the Windows app and asked for the node to be offered by the app itself. App v0.3.0 does it (ADR 0012): one button, no addresses, and a "My node" section. It is checked by tests on Linux and Windows; the first test between a computer and a phone on a real Wi-Fi is in the entry above. Chatting between different homes still needs a node reachable from the internet (open decision 17).

## 2026-12-25: development resumed

The project lead resumed development. Following the plan below: first the dependency updates (OpenMLS final releases, `bech32`, `rand_chacha`, `tracing`), then the public testnet (#48), whose servers the project lead is choosing.

## 2026-12-20: development paused after the app's chats

Development is paused at the project lead's request once the app's chats (#41 part C, pull request #68) are merged. Work resumes, in this order, when the project lead says so.

### Done since 2026-12-19

| Item | Pull request | Decisions | How it is checked |
|---|---|---|---|
| Android app v0.1: account, contacts, my code, text size, English and Spanish; first test APK from CI | #61 | Decision log 2026-12-19 | Widget tests; Rust bridge tests; CI job "Android app (analyze, test, APK)" |
| Automatic delivery: directory nodes, one-time keys (`KLPR`), inbox with signed queries (`KLIQ`) | #62 | [ADR 0011](adr/0011-automatic-delivery.md) (accepted) | `client-core` delivery test through 3 nodes; `directory-v1.json` checked in Rust, Go (CIRCL) and Python |
| Security update of `go-jose` (indirect, chain) | #63 | Changelog "Security" | Go tests, Nix build |
| CI action updates (Dependabot) | #64 | — | CI |
| App v0.2.0: chats by address, device-change notice, network setting; fix for inbox entries missed in the same second | #68 | Decision log 2026-12-19 and 2026-12-20 | Chat tests in `client-core` and through the bridge functions; 13 widget tests |

### Next steps, in order

1. **Dependency updates** that Dependabot proposed in #65, #66 and #67, done together by hand: OpenMLS family to `0.10.0-rc.3` / `0.5.0-rc.3` / `0.7.0-rc.3` (Dependabot moved only part of it), `bech32` 0.12, `rand_chacha` 0.10 (the recovery vectors stay byte for byte the same), `tracing` patch releases. ADR 0008's pinned versions get a decision-log entry. Close #65 to #67 when merged.
2. **Public testnet** (#48): three Oracle Cloud Always Free ARM machines run mailbox nodes and validators; their addresses become the app's default network nodes, replacing the empty list in `app/lib/settings.dart`.
3. **Two-phone test** over the testnet with the test APK, then the closed test group (#53) through Google Play's internal testing, which needs a signed release build (#42).
4. **Open points of the chats** (spec/06): copies of sent messages on the account's own other devices, message order within one second, notifications while the app is closed (a design that keeps Google out of the message path), Keystore encryption of keys and history.
5. Remaining phase 2 issues: #42 (signing, F-Droid), #47, #49 to #52.

### Waiting on the project lead

- The testnet servers in Oracle Cloud (#48); the account exists, the machines are not created yet.
- Apple developer account (#46), only when iOS starts.

## 2026-12-19: development resumed with the Android app

The project lead resumed development. The Google Play developer account is an organization account, fully verified; the app (`com.kemloop.app`) will be created in Play Console once there is a test build worth sharing.

The Android app (#41) is built in three parts:

| Part | What | Status |
|---|---|---|
| A | App shell: account on the phone, contacts, my QR code and link, Settings with text size, English and Spanish; Rust core through flutter_rust_bridge; test APK from CI | Merged (#61) |
| B | Automatic delivery through mailbox nodes: published one-time receive keys and an inbox of receipts, so phones no longer exchange keys and receipts by hand ([ADR 0011](adr/0011-automatic-delivery.md), accepted; spec/05 §7; vectors `directory-v1.json` checked in Rust, Go and Python) | Merged (#62) |
| C | Conversations in the app (OpenMLS over part B), device-change warning, network setting (app v0.2.0). Test on two phones over the public testnet waits for its servers (#48) | Merged (#68) |

## 2026-12-17: phase 2, development paused after account recovery

Development is paused at the project lead's request once issue #40 (account recovery) is merged. Work resumes from the next open phase 2 item when the project lead says so.

### Done in phase 2

| Item | Issue | Pull requests | Decisions | How it is checked |
|---|---|---|---|---|
| Conversations (1:1 and groups) with OpenMLS 0.10 and the post-quantum suite `MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65` | #37 | #54, #56 | [ADR 0008](adr/0008-mls-suite-and-identity-binding.md) (accepted) | `crates/conversations` tests; saved state (`KLCS` v1); `kemloop chat`; `scripts/chat-demo.sh` in CI carries every frame through 3 mailbox nodes |
| Specification chapter 06 (conversations) v0.1 | #38 | #55 | ADR 0008 | `conversations-v1.json`, checked in Rust, Python and Go (signatures with CIRCL) |
| Several devices per account, linked by QR | #39 | #57, #58 | [ADR 0009](adr/0009-device-keys.md) (accepted) | Device certificates (`KLDC`) with vectors in Rust, Python and Go; `kemloop device`; linking and unlinking in `scripts/chat-demo.sh` |
| Account recovery, layers 1 and 2 | #40 | #59, #60 | [ADR 0010](adr/0010-recovery-layers-1-and-2.md) (accepted) | `crates/recovery` tests; `recovery-v1.json` checked in Rust and by an independent Python checker; `kemloop recovery`; `scripts/recovery-demo.sh` in CI |

Every pull request passed the 8 required CI checks (Rust, crypto cross-checks, formal models, Nix reproducibility, dependencies, vectors, Go chain, end-to-end gate) and was squash-merged with the project lead's approval.

Notable decision during this work: the Shamir library first chosen (`vsss-rs`) was replaced by a small constant-time implementation in `crates/recovery`, because it depends on `crypto-bigint` 0.5, affected by RUSTSEC-2026-0387. The dependency check in CI caught it before merge (ADR 0010, alternatives).

### Specification

| Chapter | Status |
|---|---|
| 00 conventions, 01 identities, 03 packets, 04 chain, 05 mailbox | v0.1 (phase 1) |
| 02 envelope | stable v1 |
| 06 conversations | v0.1 (with device certificates) |
| 09 recovery | v0.1 (layers 1 and 2) |

### Open in phase 2

| Item | Issue | Who |
|---|---|---|
| Flutter Android app v0 | #41 | Maintainers |
| Reproducible Android build, signed APK, F-Droid metadata | #42 | Maintainers |
| Google Play developer account and package name; internal and closed testing | #43, #44 | Project lead (accounts), then maintainers |
| Website download page | #45 | Project lead (website) |
| iOS and desktop apps | #46 | Deferred until after the Android launch |
| Infrastructure as code (`infra/`) | #47 | Maintainers |
| Public testnet on 2–3 low-cost servers | #48 | Project lead (servers), then maintainers |
| Status page, explorer, metrics, faucet | #49 | Maintainers |
| Load tests with Shadow | #50 | Maintainers |
| Prometheus and Grafana dashboards | #51 | Maintainers |
| Content and node-operator responsibility policy (draft) | #52 | Maintainers draft, project lead decides |
| Gate: a closed group uses the chat for 2 months | #53 | Project lead (test group) |

### Known limits

- Nothing here is audited; do not protect real data with it yet. Audits come before mainnet ([deployment-and-gaps.md](deployment-and-gaps.md)).
- Key files on a device are stored unencrypted with mode 0600; recovery backups and shares are separate files.
- A linked device signs receipts and attestations with its own key until phase 3 ties them to the account on chain.
- Recovery layer 3 (guardians with a cancellable delay) and revoking lost devices on chain are phase 3.
