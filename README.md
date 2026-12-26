<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/kemloop-on-dark.svg">
    <img src="brand/kemloop-on-light.svg" alt="Kemloop" height="72">
  </picture>
</p>

# Kemloop

**[Download the app](https://kemloop.com)** · [Guides](https://kemloop.gitbook.io/kemloop-docs/) · [Discussions](https://github.com/kemloop/kemloop/discussions) · [Brand](docs/brand.md)

An open, ownerless network for messages, files and payments between people, built on NIST post-quantum cryptography (ML-KEM-768, ML-DSA-65, SLH-DSA). Files travel encrypted and wait in mailboxes that expire after 72 hours; the chain stores only identities, delivery attestations and payments, never content.

> **Status: phase 2 (open network and chat), test versions.** The app for Android and Windows chats one to one through nodes on volunteers' computers. The chain is a local prototype, and there are no real payments. Nothing here has been **independently audited**: do not use this project with real data or real money. What is done and what is missing in each phase: [docs/milestones.md](docs/milestones.md).

## Documentation: where to start

| You want to… | Go to |
|---|---|
| Use the app or run a node | [Guides](https://kemloop.gitbook.io/kemloop-docs/) (source: [gitbook/](gitbook/README.md)) |
| Know what works today and what does not | [Project status](gitbook/get-started/project-status.md) |
| Try something that nobody has tried yet | [Help test Kemloop](gitbook/project/help-test.md) |
| See what is done, what is missing and what comes next, by phase | [docs/milestones.md](docs/milestones.md) |
| Understand the design | [PLAN.md](PLAN.md), [spec/](spec/) and the [threat model](docs/threat-model.md) |
| Know why something was decided | [Decision log](docs/decision-log.md) and [ADRs](docs/adr/README.md) |
| Contribute | [CONTRIBUTING.md](CONTRIBUTING.md) and [GUIDELINES.md](GUIDELINES.md) |

Every other document is in the [index of docs/](docs/README.md), which says whether it describes today, a plan or the past.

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
| `crates/conversations` | Encrypted chats with OpenMLS | Rust |
| `crates/roots` | On-device reputation (planned, phase 3) | Rust |
| `crates/recovery` | Argon2, Shamir secret sharing, guardians | Rust |
| `crates/cli` | Command-line tool | Rust |
| `chain/` | Chain: Cosmos SDK v0.55 + CometBFT v0.40 with custom modules | Go |
| `app/` | Phone and desktop app | Flutter |
| `sim/` | Economic, spam and reputation simulations | Python |
| `formal/` | Formal models (Tamarin/ProVerif, Quint) | — |
| `site/` | The website, kemloop.com | HTML / JavaScript |
| `testnet/` | Local networks and testnets (planned; the scripts are in `scripts/` and `chain/scripts/`) | — |
| `infra/` | Infrastructure as code (planned, if the project runs servers) | OpenTofu / Ansible |
| `networks/` | Genesis files and parameters per chain (planned) | JSON / Markdown |
| `release-keys/` | Public release-signing keys (planned) | — |
| `audits/` | External audit reports (none yet) | — |
| `gitbook/` | Public documentation site: guides and overview, published with GitBook | Markdown |
| `docs/` | ADRs, proposals (PRP), guides | Markdown |
| `brand/` | Logos, icons, images and design tokens ([docs/brand.md](docs/brand.md)) | SVG / JSON |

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
