# Status report

A dated summary of where the project stands: what is done, how it was checked, and what comes next. It complements the [changelog](../CHANGELOG.md) (what changed), the [decision log](decision-log.md) and [ADRs](adr/README.md) (why), and the [milestones](milestones.md) (the plan). Newest report first.

## 2026-12-19: development resumed with the Android app

The project lead resumed development. The Google Play developer account is an organization account, fully verified; the app (`com.kemloop.app`) will be created in Play Console once there is a test build worth sharing.

The Android app (#41) is built in three parts:

| Part | What | Status |
|---|---|---|
| A | App shell: account on the phone, contacts, my QR code and link, Settings with text size, English and Spanish; Rust core through flutter_rust_bridge; test APK from CI | Merged (#61) |
| B | Automatic delivery through mailbox nodes: published one-time receive keys and an inbox of receipts, so phones no longer exchange keys and receipts by hand ([ADR 0011](adr/0011-automatic-delivery.md), accepted; spec/05 §7; vectors `directory-v1.json` checked in Rust, Go and Python) | Merged (#62) |
| C | Conversations in the app (OpenMLS over part B), device-change warning, network setting (app v0.2.0). Test on two phones over the public testnet waits for its servers (#48) | In review |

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
