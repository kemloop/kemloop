# Changelog

All notable changes to this repository are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions will follow [Semantic Versioning](https://semver.org/) once code is released.

## [Unreleased]

### Added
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

### Changed
- `spec/00`, `01`, `03`, `04` updated with the phase 1 encodings: new magics `KLVK`, `KLIK`, `KLFR`; suites `0x0101` (now stable) and `0x0301`; address derivation now follows the Cosmos SDK (was a domain-separated SHA3-256 draft).
- Dev shell and CI install the Python `blake3` package for the packet vector checker.
- `flake.nix` rewritten: pinned toolchain through `rust-overlay`, reproducible package, checks; `flake-utils` dropped.
- `deny.toml` extended: source and wildcard checks, documented advisory exception.
- CI: actions pinned to commit SHAs, `--locked` builds, Go job reads its version from `chain/go.mod`.

### Fixed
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
