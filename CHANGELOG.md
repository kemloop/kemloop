# Changelog

All notable changes to this repository are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions will follow [Semantic Versioning](https://semver.org/) once code is released.

## [Unreleased]

### Added
- `gitbook/`: the public documentation, 37 pages for GitBook: project status, app guides, running a node, the command line, how the protocol works, security and privacy, and the project. Each page has its own title and search description. Setup and rules in `docs/documentation-site.md`.
- The app for Windows 10 and later (part of #46): the same Flutter app and Rust core, with an installer that needs no administrator (`app/windows/installer.iss`). The `app-release` workflow builds it, installs it and checks that it opens. It is not signed yet, so Windows warns before running it.
- Workflow `app-release.yml`: builds the optimized APK for phones (arm64 and armv7) and the Windows installer, and, started by hand on `main`, signs the APK with the test key and drafts a GitHub release for the download buttons of the website (docs/android-release-plan.md §7). Without the test key, the release has only the Windows installer, and a later run on the same commit adds the APK.
- Phase 2, app part C: chats in the Android app (v0.2.0). The chat list shows every contact with the last message and unread count, and chats started by people who are not contacts yet; a conversation screen sends and shows messages, with a notice when a contact links or removes a device; Settings › Network sets the mailbox nodes; the app reads new messages when it opens, every 15 seconds while on screen, and on pull-down. `client-core` gained module `messenger` (`publish_key_packages`, `start_conversation`, `send_message`, `sync`, `conversation_devices`) and `InboxRun::key_packages_left`; the bridge gained `api::chats` and a message history file (`history.json`). Tests: two accounts chat through three local nodes in `client-core` and through the bridge functions the app calls; widget tests for sending, receiving, an unreachable contact and the network setting.
- Phase 2, app part B: automatic delivery (spec/05 §7, ADR 0011 accepted). Each account has 3 directory nodes, the mailbox nodes closest to `SHA3-256("kemloop/directory/v1" ‖ address)`. Devices publish signed one-time keys there (`KLPR`: ML-KEM-768 receive keys and MLS key packages, signed by the device key, with its certificate for a linked device); nodes hand each key out once, one per device. Senders put each receipt in the recipient's inbox (`Notify`); a device lists its account's inbox with a signed query (`KLIQ`) and collects what was encrypted to its own keys. New in `packet`: module `directory`. New in `mailbox-node`: requests `PublishPrekeys`, `TakePrekeys`, `Notify`, `Inbox` and responses `Prekeys`, `Inbox`, three store tables with expiry, client methods. New in `client-core`: `Account::publish_receive_keys`, `publish_prekeys`, `send_to` (every device of a contact, by address alone) and `check_inbox` (position saved in `inbox.pos`, keys topped up when low). New vectors `directory-v1.json`, checked by `packet`, by the chain with Cloudflare CIRCL (byte for byte) and by the new `tools/check_directory.py`; `mailbox-v1.json` gained one frame of each new message. Magics `KLPR` and `KLIQ` registered in spec/00.
- Phase 2, app part A: the Flutter Android app v0.1 in `app/` (`com.kemloop.app`, `minSdk` 26, `targetSdk` 36): welcome screen that creates the account, contact list with add (from a pasted link or a `https://kemloop.com/add#…` link that opens the app), rename and remove, my QR code and contact link, security code, text size, English and Spanish. The Rust core is linked with flutter_rust_bridge 2.13 through the new bridge crate `app/rust` (`kemloop_bridge`, workspace member). Android backup is off for the account. Widget tests and a new CI job "Android app (analyze, test, APK)" that checks the generated bindings and strings, runs the tests and publishes a debug test APK with its SHA-256.
- `docs/status-report.md`: a dated report of phase 2 so far (done items with their issues, pull requests, decisions and checks; open items and who they wait on; known limits).
- Phase 2: `kemloop recovery` commands: `receive`/`send`/`accept` (identity transfer with a QR fingerprint), `backup`/`restore-backup` (passphrase from the terminal or a file) and `split`/`combine` (threshold shares); `Account::restore` in client-core; `scripts/recovery-demo.sh` in CI. ADR 0010 accepted. Closes #40.
- Phase 2: `crates/recovery` v0: identity transfer to another own device (envelope with associated data `kemloop/identity-transfer/v1`), passphrase backups (`KLBK`: Argon2id + AES-256-GCM) and threshold shares (`KLSH`: Shamir over GF(2^8), a small constant-time implementation in the crate; `vsss-rs` was dropped because it pulls `crypto-bigint` 0.5, affected by RUSTSEC-2026-0387). Specification chapter 09 v0.1; vectors `recovery-v1.json` checked by the crate and by the new `tools/check_recovery.py` in CI (which now installs `cryptography>=44` for Argon2id). ADR 0010 (proposed). Argon2 is optimised in debug builds so tests stay fast.
- Phase 2: `kemloop device new|link|install|show` link a device by the QR code of its key fingerprint (rendered in the terminal with the `qrcode` crate); `Account` supports linked devices (`device.klik` + `device.kldc`); `kemloop chat list` shows devices and `kemloop chat unlink` removes one. `scripts/chat-demo.sh` now links a laptop, delivers a message to both devices and unlinks it.
- Phase 2: several devices per account. `pq_crypto::DeviceCertificate` (`KLDC`, spec/01 §6): a device key signed by the identity key. Conversations accept a device certificate as a member's credential (spec/06 v0.2 §2), list devices, and unlink one device. New vectors `device-v1.json` (checked by `pq-crypto`, by the chain with Cloudflare CIRCL byte for byte, and by the new `tools/check_device.py` in CI); `conversations-v1.json` gained a device key package and a forged one. ADR 0009 (proposed).
- Phase 2: conversations keep their state between runs (`Participant::state` / `from_state`, format `KLCS` v1, bound to the identity), load by id, and route a received frame to its conversation. New `kemloop chat` commands (`key-package`, `create`, `list`, `add`, `join`, `remove`, `send`, `receive`) with the state in `conversations.klcs`. `scripts/chat-demo.sh` runs a three-person conversation with a removal through three local mailbox nodes, every frame carried as a packet; CI runs it in the end-to-end job.
- Phase 2: specification chapter 06 (conversations) v0.1: MLS profile, identity binding, `KLCM` frames, transport over mailboxes. New vectors `conversations-v1.json` (frames, key packages, a forged key package, a two-person transcript), checked by `crates/conversations`, by the chain's tests (key package signatures with Cloudflare CIRCL) and by the new `tools/check_conversations.py`, run in CI.
- Phase 2, part A: `crates/conversations`: 1:1 and group chats with OpenMLS 0.10.0-rc.2 and the post-quantum suite `MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65`; members sign with their Kemloop identity key and their credential (address) is checked against it; `KLCM` frames (magic and suite `0x0401` registered in spec/00); tests in memory and through five mailbox nodes. `client-core`: `Account::identity_key`. ADR 0008 (proposed).
- Phase 1 gate: `scripts/phase1-gate.sh` sends a 1 MiB file through 5 mailbox nodes, stops 2, collects, checks every store, and puts the attestation on a 4-validator chain; then runs the formal models. New CI job "Phase 1 gate (end to end)"; results in `docs/phase1-gate.md`. `scripts/local-demo.sh` gained `NODES` and `DOWN` and checks deletion in every store; `chain/scripts/localnet.sh` passes them on, with `DEMO_FILE`. `kemloop-mailbox --stats` prints what a store holds; store statistics count tombstones; the node stops cleanly on SIGTERM.
- Phase 1: specification v0.1. Chapters 00, 01, 03, 04 and 05 are at v0.1 (02 stays stable v1), with a definition of the status levels in `spec/README.md`. New test vectors, all checked in CI: `identity-v1.json` (keys, encodings, fingerprints, addresses, deterministic signatures; checked by `pq-crypto`, by the chain with Cloudflare CIRCL and the Cosmos SDK, and by `tools/check_identity.py`), `mailbox-v1.json` (code parameters, placement keys, retention proofs, wire frames; checked by `mailbox-node` and `tools/check_mailbox.py`) and `attestation-batch-v1.json` (batch Merkle trees; generated by the chain, checked by `tools/check_batch.py`).
- Phase 1, part E: formal models and economic simulation v0. `formal/tamarin/send_collect.spthy` proves secrecy, forward secrecy, sender authenticity, no replay and attestation authenticity of send and collect; `formal/quint/mailbox.qnt` checks the mailbox life cycle (expiry, tombstones, availability with node failures, the code parameters for 1 to 32 nodes); `formal/check.sh` runs both. `sim/economics/` models traffic, node and validator costs, fees, vault plans and issuance over five scenarios, with committed results. New CI job for both; `tamarin-prover` and `quint` added to the Nix dev shell.
- Phase 1, part D: the chain. `chain/` is a Cosmos SDK v0.55.2 application (`kemloopd`) with ML-DSA-65 validators and accounts, the `kem` address prefix and the `utkem` placeholder denomination, and two modules: `x/identity` (address → ML-DSA-65 key, published ML-KEM-768 receive keys, revocation) and `x/attestations` (on-chain verification of `KLAT` attestations, batch roots and inclusion proofs). Go tests check the Rust test vectors and run a 4-validator ML-DSA network; `chain/scripts/localnet.sh` runs 4 validators and puts a collected attestation from `scripts/local-demo.sh` on chain; Nix package `kemloopd` built reproducibly in CI. `scripts/local-demo.sh` gained `OUT_DIR`. `chain/scripts/govulncheck.sh` with a documented exception list. Specs 01 and 04 describe the on-chain rules and the batch tree.
- Phase 1, part C: `crates/client-core` v0 (`Account`: identity, one-time receive keys, send, collect with forward secrecy and collection confirmation) and new `kemloop` commands: `identity new|show|export`, `receive-key`, `send`, `collect`, `verify`; `scripts/local-demo.sh` runs the full flow on one machine.
- Phase 1, part B: `crates/mailbox-node` v0: the `/kemloop/mailbox/1` protocol, a redb store with exact 72-hour expiry and tombstones, acceptance rules, a libp2p node (QUIC with X25519MLKEM768, Kademlia, identify, ping), the `kemloop-mailbox` binary, and a client (placement, fetch, collection, retention challenges). End-to-end test with five local nodes and two failures. `spec/05` completed (placement, acceptance, messages, transport).
- PRP-0001 (encrypted vault, under discussion) and `docs/business-model.md`.
- Phase 1 (specification and local prototype), part A:
  - `crates/pq-crypto`: ML-DSA-65 identity keys and signatures (`KLVK`, `KLIK`, suite `0x0101`) with `libcrux-ml-dsa`; account addresses (`kem1…`, SHA-256 truncated, Bech32) matching the chain.
  - NIST ACVP vectors for ML-DSA-65 (`spec/test-vectors/nist-acvp/ml-dsa-65.json`); `extract_acvp.py` gained `ml-kem` and `ml-dsa` subcommands; ML-DSA cross-checks against liboqs.
  - `crates/packet`: Reed-Solomon fragments (`KLFR`, suite `0x0301`), BLAKE3 Merkle trees, signed receipts (`KLRC`) and attestations (`KLAT`), proofs of retention.
  - Packet vectors (`spec/test-vectors/kemloop/packet-v1.json`) and an independent checker (`tools/check_packet.py`), run in CI.
  - `spec/05-mailbox-protocol.md` (draft); ADR 0007 (addresses, accepted).
- Repository settings applied and documented: Discussions, private vulnerability reporting, Dependabot, secret scanning with push protection, `main` ruleset with required checks and signed commits.
- Phase 0 (foundations):
  - `crates/pq-crypto`: envelope v1 (ML-KEM-768 + HKDF-SHA256 + AES-256-GCM) with algorithm-version header, seed-based keys, fingerprints, `hazmat` module for test vectors.
  - `kemloop` command (`crates/cli`): `keygen`, `fingerprint`, `encrypt`, `decrypt`. Port of the original encryption tool.
  - Test vectors: NIST ACVP ML-KEM-768 (`spec/test-vectors/nist-acvp/`) and Kemloop envelope v1 (`spec/test-vectors/kemloop/`), with extraction and OpenSSL check scripts.
  - `crates/pq-crypto-interop`: cross-checks against liboqs and RustCrypto `ml-kem`.
  - Specification drafts: `spec/00-conventions.md`, `01-identities-and-addresses.md`, `02-envelope.md` (stable), `03-packets-and-receipts.md`, `04-attestations.md`.
  - ADR 0006 (envelope format); ADRs 0001–0005 accepted.
  - `LICENSE` (Apache-2.0), `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1).
  - CI jobs: crypto cross-checks, OpenSSL vector check, docs, Nix build with bit-for-bit reproducibility check; OpenSSF Scorecard workflow; Dependabot.
  - `rust-toolchain.toml` (Rust 1.97.0), `flake.lock`, `Cargo.lock`, Nix package `kemloop-cli`.
  - `.github/CODEOWNERS`, pull request template, bug report template, issue chooser with a private security link.
  - `docs/reproducible-builds.md`, `docs/repository-settings.md`.
- Repository moved to `github.com/kemloop/kemloop` and made public.
- Rebrand to **Kemloop** (domains kemloop.com and kemloo.com; GitHub organization `kemloop`).
- `docs/architecture.md`: auditable and transparent architecture, with what anyone can verify and how.
- `docs/infrastructure.md`: catalog of nodes and services, DNS plan, security baseline, monitoring.
- `docs/chain-deployment.md`: step-by-step chain runbook from local network to mainnet.
- `docs/android-release-plan.md`: APK, Google Play and F-Droid distribution, step by step.
- `docs/website-plan.md`: kemloop.com specification, deployment and Google AI Studio prompts.
- `VERIFICATION.md`, `infra/`, `networks/`, `release-keys/`, `audits/` placeholders.
- Step-by-step path to launch in `PLAN.md` §8; new website, Android and infrastructure milestones.
- `GUIDELINES.md` with the project rules: English only, traceability, commits, documentation, security, openness.
- `docs/decision-log.md`: chronological record of project-level decisions.
- `CHANGELOG.md` (this file).

### Security
- Chain: `github.com/go-jose/go-jose/v4` (indirect, through the Cosmos SDK) updated from 4.1.4 to 4.1.6 for GHSA-mgcc-cww5-fp2q, GHSA-vvm8-gf78-28g4 and GHSA-4w3g-jfj2-cw2q (panics and denial of service when parsing JOSE objects); Nix `vendorHash` updated. Replaces Dependabot's PR #33, whose Nix build failed on the old hash.

### Changed
- Dependencies: OpenMLS moved from release candidates to its final releases (`openmls` 0.10.0, `openmls_libcrux_crypto` 0.5.0, `openmls_traits` and `openmls_memory_storage` 0.7.0, published 2026-12-22), as ADR 0008 planned; the storage format version is unchanged (1), so saved conversation state keeps loading. `bech32` 0.12, `rand_chacha` 0.10 (test-only; the recovery vectors are byte for byte the same), `tracing` patch releases. Replaces Dependabot's #65 (which moved only part of the OpenMLS family), #66 and #67.
- ADR 0009 (device keys) accepted by the project lead.
- Receipts are signed with the key of the device that sends them (on a linked device, its device key).
- ADR 0008 (MLS suite and identity binding) accepted by the project lead.
- Deployment plan: lean launch first. The phase 2 testnet starts on 2–3 low-cost servers with validators and mailbox nodes together (target under USD 100 per month), Android only at first, audits before mainnet funded with grants; the full layout stays as the target for scaling (`docs/deployment-and-gaps.md` §2.0, `PLAN.md`, milestones).
- `spec/00`, `01`, `03`, `04` updated with the phase 1 encodings: new magics `KLVK`, `KLIK`, `KLFR`; suites `0x0101` (now stable) and `0x0301`; address derivation now follows the Cosmos SDK (was a domain-separated SHA3-256 draft).
- Dev shell and CI install the Python `blake3` package for the packet vector checker.
- `flake.nix` rewritten: pinned toolchain through `rust-overlay`, reproducible package, checks; `flake-utils` dropped.
- `deny.toml` extended: source and wildcard checks, documented advisory exception.
- CI: actions pinned to commit SHAs, `--locked` builds, Go job reads its version from `chain/go.mod`.

### Fixed
- The Android app now declares the `INTERNET` permission for every build. It was only in the debug and profile manifests, so a release build would have opened but never connected to a node.
- Automatic delivery could miss an inbox entry created in the same second as the last one a device handled, or a little earlier by another sender's clock: devices now re-read 30 minutes before their saved position (`client_core::INBOX_LOOKBACK_SECS`), and nodes refuse to notify receipts older than 15 minutes (`Limits::max_notify_age_secs`). Found by the new chat test in CI (spec/05 §7.3).
- Mailbox client: when the recipient needed fragments from fewer nodes than hold the packet (for example 3 nodes, where 2 of them hold enough), the other nodes were never told about the collection and kept their fragments until expiry. The client now looks up every holder after rebuilding the packet and confirms to all of them. Found by the phase 1 gate script; covered by a new test in `crates/mailbox-node/tests/network.rs`.
- Crypto cross-check job failed on the `ubuntu-26.04` runner (bindgen with the host libclang generated broken liboqs bindings); it now runs inside `nix develop`, whose devShell sets up bindgen through `bindgenHook`.
- CI never ran: `hashFiles()` in a job-level `if` made the workflow file invalid. The Go job now checks for `chain/go.mod` in a step.
- Workspace: shared dependencies and lints, `rust-version = 1.89`, deterministic release profile.
- Entire repository translated to English: documentation, file names, crate names, chain module names, issue templates.
- Crates renamed: `pq-cripto` → `pq-crypto`, `paquete` → `packet`, `nodo-buzon` → `mailbox-node`, `cliente-nucleo` → `client-core`, `raices` → `roots`, `recuperacion` → `recovery`. 
- Chain modules renamed: `x/identidad` → `x/identity`, `x/constancias` → `x/attestations`, `x/buzon` → `x/mailbox`, `x/credenciales` → `x/credentials`, `x/raices` → `x/roots`.
- Project name: **ML-KEM Network** (`mlkem-network`), then **Kemloop**. CLI package renamed to `kemloop-cli`, binary `kemloop`.

## 2026-12-13 — Initial structure

### Added
- End-to-end plan (`PLAN.md`): open-source technology per component, architecture, six phases with deliverables and gates, risks.
- Deployment resources and remaining work (`docs/deployment-and-gaps.md`).
- ADRs 0001–0005, open decisions, milestones, threat model draft, glossary, PRP template.
- Rust workspace skeleton (seven crates), `chain/`, `app/`, `sim/`, `formal/`, `testnet/`, `spec/` directories.
- CI workflow, `cargo-deny` configuration, Nix development shell, issue templates.
