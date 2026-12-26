<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/kemloop-on-dark.svg">
    <img src="brand/kemloop-on-light.svg" alt="Kemloop" height="72">
  </picture>
</p>

# Kemloop

**[Download the app](https://kemloop.com)** · [Guides](https://kemloop.gitbook.io/kemloop-docs/) · [Discussions](https://github.com/kemloop/kemloop/discussions) · [Brand](docs/brand.md)

An open, ownerless network for messages, files and payments between people, built on NIST post-quantum cryptography (ML-KEM-768, ML-DSA-65, SLH-DSA). Files travel encrypted and wait in mailboxes that expire after 72 hours; the chain stores only identities, delivery attestations and payments, never content.

> **Status: phase 0 (foundations).** The encryption layer (ML-KEM-768 + HKDF-SHA256 + AES-256-GCM, crate `pq-crypto` and the `kemloop` command) is implemented and cross-checked against NIST vectors, liboqs and RustCrypto, but it has **not been independently audited**. Everything else is design. Do not use this project with real data or real money.

## Documentation: where to start

New here? The user and node guides, with an overview of the project, are at [kemloop.gitbook.io/kemloop-docs](https://kemloop.gitbook.io/kemloop-docs/) (source: [gitbook/](gitbook/README.md)). The documents below are for contributors.

| Order | Document | Contents |
|---|---|---|
| 1 | [PLAN.md](PLAN.md) | End-to-end plan: chosen technology, architecture, phases, deliverables and risks |
| 2 | [docs/deployment-and-gaps.md](docs/deployment-and-gaps.md) | Resources needed to deploy the first version, and what is missing for a complete, scalable and secure network |
| 3 | [docs/adr/](docs/adr/) | Technical decisions with their alternatives (chain, chat, cryptography, license, hashing) |
| 4 | [docs/open-decisions.md](docs/open-decisions.md) | What still has to be decided, and in which phase |
| 5 | [docs/milestones.md](docs/milestones.md) | Tasks for each phase, ready to be loaded as issues |
| 6 | [docs/threat-model.md](docs/threat-model.md) | What is protected, from whom, and how |
| 7 | [docs/glossary.md](docs/glossary.md) | Project terminology |
| 8 | [spec/](spec/) | Public protocol specification (in progress) |
| 9 | [docs/architecture.md](docs/architecture.md) | Auditable and transparent architecture: what anyone can verify, and how |
| 10 | [docs/infrastructure.md](docs/infrastructure.md) | Every node and service: purpose, size, DNS, security, monitoring |
| 11 | [docs/chain-deployment.md](docs/chain-deployment.md) | Step-by-step chain runbook: local network, testnet, upgrades, mainnet |
| 12 | [docs/android-release-plan.md](docs/android-release-plan.md) | APK download, Google Play and F-Droid, step by step |
| 13 | [docs/website-plan.md](docs/website-plan.md) | kemloop.com built with Google AI Studio: specs, deployment and prompts |
| 14 | [GUIDELINES.md](GUIDELINES.md) | Project rules: English only, traceability, commits, documentation |
| 15 | [docs/decision-log.md](docs/decision-log.md) · [CHANGELOG.md](CHANGELOG.md) · [docs/status-report.md](docs/status-report.md) | Record of every decision and change, and dated status reports |
| 16 | [docs/reproducible-builds.md](docs/reproducible-builds.md) | How to rebuild a binary and check it is bit-for-bit identical |
| 17 | [docs/repository-settings.md](docs/repository-settings.md) | GitHub settings that enforce the rules (rulesets, signed commits) |
| 18 | [docs/local-test.md](docs/local-test.md) | Try the app with two phones and nodes on your own computer, without servers |
| 19 | [docs/brand.md](docs/brand.md) | Visual identity: logo, colors, typography, icons, images and how to use them |

## How it works, in three parts

| Part | What it does | Technology |
|---|---|---|
| **Client** (phone and desktop) | Keys, encrypted chat, sending and collecting, wallet, reputation, recovery | Rust + Flutter, OpenMLS |
| **Mailbox node** | Holds encrypted fragments for up to 72 h and proves it still holds them | Rust, libp2p over hybrid QUIC, Kademlia, Reed-Solomon, redb |
| **Chain** | Identities, attestations, payments and deposits; never content | Cosmos SDK v0.55 + CometBFT v0.40 with ML-DSA-65 |

## Repository layout

| Directory | Contents | Language |
|---|---|---|
| `spec/` | Public protocol specification and test vectors | Markdown |
| `crates/pq-crypto` | Crypto-agile wrapper: ML-KEM, ML-DSA, SLH-DSA, AES-GCM, HKDF | Rust |
| `crates/packet` | Packet format, Reed-Solomon, Merkle trees, receipts | Rust |
| `crates/mailbox-node` | Mailbox node: libp2p/hybrid QUIC, Kademlia, redb store, proofs of retention | Rust |
| `crates/client-core` | Client core: identity, OpenMLS, send/collect, wallet | Rust |
| `crates/payments` | Wallets of test coins, their transactions, and the test chain of the app | Rust |
| `crates/roots` | On-device reputation (vouches, gravity, blocks) | Rust |
| `crates/recovery` | Argon2, Shamir secret sharing, guardians | Rust |
| `crates/cli` | Command-line tool | Rust |
| `chain/` | Chain: Cosmos SDK v0.55 + CometBFT v0.40 with custom modules | Go |
| `app/` | Phone and desktop app | Flutter |
| `sim/` | Economic, spam and reputation simulations | Python |
| `formal/` | Formal models (Tamarin/ProVerif, Quint) | — |
| `testnet/` | Local networks and testnets | Docker / scripts |
| `infra/` | Infrastructure as code for every public service | OpenTofu / Ansible |
| `networks/` | Genesis files, parameters and seed lists per chain | JSON / Markdown |
| `release-keys/` | Public release-signing keys | — |
| `audits/` | External audit reports | — |
| `gitbook/` | Public documentation site: guides and overview, published with GitBook | Markdown |
| `docs/` | ADRs, proposals (PRP), guides | Markdown |
| `brand/` | Logos, icons, images and design tokens ([docs/brand.md](docs/brand.md)) | SVG / JSON |

## Links

- Website: https://kemloop.com (in preparation)
- Website source: https://github.com/kemloop/website (in preparation)

## Development

Requirements: [Nix](https://nixos.org/download) with flakes enabled, or stable Rust and Go installed manually.

```sh
nix develop                         # reproducible environment (pinned Rust, Go, Python, cargo-deny, mdBook)
cargo build                         # build the crates
cargo test                          # unit tests and NIST / Kemloop test vectors
cargo test -p pq-crypto-interop     # cross-checks against liboqs and RustCrypto (needs cmake, clang)
cargo deny check                    # dependency licenses, advisories and sources
nix build .#kemloop-cli             # reproducible build of the command-line tool
```

Try the encryption tool:

```sh
cargo run -p kemloop-cli -- keygen alice
cargo run -p kemloop-cli -- encrypt --to alice.pk notes.txt notes.txt.klpe
cargo run -p kemloop-cli -- decrypt --key alice.sk notes.txt.klpe notes.txt
```

## License

[Apache-2.0](LICENSE). Contributions are accepted under the same license. See also [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

Contributions follow [GUIDELINES.md](GUIDELINES.md) and [CONTRIBUTING.md](CONTRIBUTING.md). Vulnerabilities are reported as described in [SECURITY.md](SECURITY.md).

## License

Pending decision (see ADR 0004). Proposed: Apache-2.0.
