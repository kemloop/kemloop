# Kemloop end-to-end plan: a decentralized post-quantum network for chat and payments

Version 0.2 · December 26, 2026 (first version: December 13, 2026) · based on the design document "Decentralized post-quantum network for data transfer and payments" (December 12, 2026).

> **How to read this plan.** Items marked **[A]** are assumptions that still need confirmation. Items marked **[V]** are facts about external projects verified on 2026-12-13; they change over time and must be re-checked at the start of each phase. Items marked **[O]** are open decisions already listed in the original design document.

---

## 1. What is being built, on one page

An open network with no owner, made of three parts that are built separately and connected through a public specification:

| Part | What it does | How it is built |
|---|---|---|
| **Client** (mobile and desktop app) | Keys, encrypted chat, sending and collecting packets, wallet, Roots reputation, account recovery | Rust core + Flutter UI |
| **Mailbox node** | Stores encrypted fragments for up to 72 h, answers proof-of-retention challenges, gets paid | Rust daemon on libp2p |
| **Chain** | Identities, delivery attestations (Merkle roots), payments, anti-spam deposits, credentials, Roots levels | Cosmos SDK v0.55 + CometBFT v0.40 with ML-DSA-65 keys |

The guiding rule from the original design: **write only what does not already exist** (expiring mailboxes, proofs of retention, payments and deposit-based anti-spam, Roots) and reuse everything else.

---

## 2. Open-source technology choices, component by component

### 2.1 The main decision: the chain

The design document proposed Rust for everything and "something like CometBFT". That changed in October 2026 **[V]**: **Cosmos SDK v0.55 with CometBFT v0.40 supports ML-DSA-65 (FIPS 204) natively**, for both user accounts and validator consensus keys ([documentation](https://docs.cosmos.network/sdk/latest/keys/post-quantum-keys)).

| Option | Pros | Cons |
|---|---|---|
| **A. Cosmos SDK v0.55 + CometBFT v0.40 (Go)** — *recommended* | Production-grade BFT consensus with finality in seconds; native ML-DSA-65; staking, slashing, governance, bank and fee market already built; existing explorers and tooling | The chain is in Go and the rest in Rust (two languages); with ML-DSA consensus keys **IBC does not work yet** (Hermes and light clients cannot verify those signatures), so bridges come later |
| B. Malachite (Rust, Apache-2.0) + custom application layer | All Rust, pluggable signatures | Alpha and not externally audited **[V]**; staking, payments and governance would have to be written from scratch: years of extra work |
| C. Custom chain from scratch | Full control | Exactly what the design document says to avoid |

**Recommendation: A.** It removes the most expensive and riskiest work (consensus and staking economics) and is already post-quantum for signatures. The cost of two languages is small: the chain is a bounded set of modules. Recorded as `docs/adr/0001-chain-cosmos-sdk.md`. The IBC limitation matches the original plan, which already put bridges last.

Size **[V]**: with 100 validators and 6-second blocks, ML-DSA signatures add up to ~1.8 TB/year of block data versus 56 GB with ed25519. Hence: a small validator set at first (e.g. 21–50) **[A]**, state pruning on non-archive nodes, and attestations batched into Merkle trees.

### 2.2 Full table

| Layer | Chosen open-source project | License | What we write ourselves | Status / note |
|---|---|---|---|---|
| Client and mailbox language | **Rust** (stable) | MIT/Apache | — | |
| Chain language | **Go** | BSD | `x/` modules | |
| Consensus and chain | **CometBFT v0.40 + Cosmos SDK v0.55** | Apache-2.0 | Custom modules (see `chain/README.md`) | Native ML-DSA-65 **[V]** |
| General signatures | ML-DSA-65: Cosmos (Go) on-chain; in Rust **RustCrypto `ml-dsa`** or **libcrux** | Apache/MIT | Crypto-agile wrapper | No Rust PQ library has an independent audit **[V]** |
| Long-lived signatures (releases, genesis) | **SLH-DSA**: RustCrypto `slh-dsa` | Apache/MIT | Release-signing tool | libcrux and aws-lc-rs do not implement SLH-DSA **[V]** |
| File encryption | **ML-KEM-768 + AES-256-GCM + HKDF-SHA256** | — | The `pq-crypto` crate | Done in phase 0 ([spec/02](spec/02-envelope.md)) |
| Cross-testing of crypto | **liboqs** (Open Quantum Safe) and NIST ACVP vectors | MIT | Compatibility tests between implementations | liboqs is not recommended for production **[V]**: tests only |
| Node-to-node channel | **rust-libp2p** over **QUIC (quinn + rustls)** with the **aws-lc-rs** provider and the **X25519MLKEM768** group | MIT / Apache / ISC | Configure the transport to require the hybrid group; disable classical Noise/TCP | rustls offers it with aws-lc-rs, not by default **[V]** |
| Mailbox discovery | **libp2p-kad** (Kademlia) | MIT | Per-mailbox record keys | |
| Notifications and broadcast | **libp2p-gossipsub** | MIT | Per-mailbox topics | |
| Fault tolerance | **reed-solomon-simd** | MIT | k/n parameters | **[A]** e.g. 10 of 16 |
| Mailbox storage | **redb** (pure Rust, crash-safe) with an expiry index; replaced RocksDB in phase 1, see decision log | MIT/Apache-2.0 | Deletion on expiry / on collection | |
| Merkle trees and digests | **BLAKE3** / **SHA3-256** (RustCrypto `sha3`) | Apache/CC0 | Receipt format | The design said SHA-256 or SHA3-256 **[O]** |
| 1:1 chat and groups (secure zones) | **OpenMLS** with PQ cipher suites (ML-KEM / hybrid X-Wing, IETF draft `draft-mahy-mls-pq`) | MIT | Integration with mailboxes | MLS rotates keys when a member is removed, which is what secure zones need **[V]** |
| Chat alternative | Signal's SPQR ratchet | **AGPL-3.0** **[A, verify]** | — | If the project license is MIT/Apache, AGPL forces AGPL; so OpenMLS is preferred and SPQR is used only as a design reference |
| Mobile and desktop app | **Flutter** + **flutter_rust_bridge** | BSD / MIT | The three screens (Chats, Money, Settings) and Roots | Alternative: UniFFI + native Kotlin/Swift |
| Secure storage on the phone | Android Keystore / iOS Keychain-Secure Enclave (via `flutter_secure_storage`) | BSD | Wrap PQ keys with an enclave key | The enclave does not do PQ: it protects the key that encrypts the PQ keys |
| Recovery | **argon2** (RustCrypto), Shamir over GF(2^8) in the crate (ADR 0010) | Apache/MIT | Guardians with a 1–3 day delay in a chain module | vsss-rs rejected (RUSTSEC-2026-0387 via crypto-bigint 0.5) |
| Verifiable credentials | **W3C VC 2.0** with the **`ssi`** library (SpruceID, Rust) | Apache-2.0 | Custom ML-DSA signature suite (no PQ standard for VC yet) | |
| Roots (on-device reputation) | **petgraph** (personalized PageRank) | MIT | All signal logic | |
| Economic and spam simulation | Plain Python in the **cadCAD** style (radCAD and cadCAD are unmaintained since 2024), **Mesa** (agents), **NetworkX** | MIT/BSD | Models for fees, issuance, deposits and attacks on Roots | See the decision log, 2026-12-13 |
| Formal protocol model | **Tamarin Prover** or **ProVerif** (security), **Quint** or **TLA+** (mailbox state machine) | GPL / BSD / Apache | Models | |
| Many-node network simulation | **Shadow** (network simulator) + `testnet/` with Docker Compose | BSD | Scenarios | |
| Testing | `proptest`, `cargo-fuzz`, Go tests, public test vectors | MIT/Apache | | |
| Reproducible builds | **Nix** (flakes); Go with `-trimpath`; optionally **StageX** | MIT | `flake.nix` | |
| Dependency security | `cargo-deny`, `cargo-audit`, `govulncheck`, **OpenSSF Scorecard** | Apache/MIT | | |
| Observability | **Prometheus** + **Grafana** (CometBFT already exports metrics) | Apache/AGPL | Dashboards | |
| Block explorer | **Own page, `kemloop.com/scan`** | Apache-2.0 | Static page and one scheduled task | Replaces the plan of adapting Ping.pub ([ADR 0015](docs/adr/0015-network-explorer.md)) |
| Anchoring on another chain | **OpenTimestamps** (Bitcoin) | LGPL-3.0 | Publish a state digest every N blocks | |
| Metadata privacy | **iroh** without direct connections, **ohttp** (Oblivious HTTP, X-Wing); Tor as a function the user turns on | MIT/Apache-2.0 (iroh, ohttp) | Sealed receipts, changing inboxes, requests in two hops | Accepted into the plan; bridge only and sealed receipts are built, [PRP-0003](docs/proposals/PRP-0003-metadata-privacy.md) |
| Documentation | **GitBook** (hosted service, synced from `gitbook/`) | Content: Apache-2.0 | Guides and project overview; the specification stays in `spec/` | |
| CI | **GitHub Actions** | — | Workflows | |

**Project license [O]:** Apache-2.0 is recommended (it includes a patent grant, useful for cryptography), or dual MIT/Apache-2.0, the Rust norm. Cosmos SDK and CometBFT are Apache-2.0, so either is compatible.

---

## 3. Architecture and flow

```
 Phone / PC (client)                       Mailbox nodes (Rust, libp2p)            Chain (Cosmos SDK + CometBFT)
 ┌──────────────────────┐   hybrid QUIC    ┌────────────────────────┐            ┌──────────────────────────────┐
 │ Flutter UI           │  X25519+ML-KEM   │ Kademlia: who holds    │  proofs    │ x/identity (keys, batches)   │
 │ client-core (Rust)   │ ───────────────▶ │ X's mailbox?           │ ─────────▶ │ x/attestations (Merkle roots)│
 │  · pq-crypto         │  RS fragments    │ redb, 72 h expiry      │ of         │ x/mailbox (deposits, payouts)│
 │  · OpenMLS (chat)    │ ◀─────────────── │ retention challenges   │ retention  │ x/antispam (first-contact    │
 │  · ML-DSA wallet     │                  └────────────────────────┘            │   deposit, levels)           │
 │  · Roots (local)     │ ───────── ML-DSA-65 signed transactions ─────────────▶ │ x/credentials, x/roots       │
 └──────────────────────┘                                                         └──────────────────────────────┘
```

Lifecycle of a delivery (summary of the design document, with concrete components):

1. The recipient publishes an ML-DSA signing key and a batch of one-time ML-KEM keys → `x/identity`.
2. The sender encrypts with `pq-crypto` (ML-KEM-768 + AES-256-GCM). For chat, the content is already encrypted by the MLS session.
3. The sender signs the receipt (packet digest) and locks the payment → `x/mailbox` (and, for a first contact, the deposit → `x/antispam`).
4. The sender splits the packet with `reed-solomon-simd` and spreads the fragments across the nodes that Kademlia points to.
5. Nodes store in redb and answer challenges (the hash of a random range, with a Merkle proof).
6. The recipient downloads, checks the digest against the receipt, decrypts, signs a collection attestation and deletes the one-time key used.
7. Nodes delete; `x/mailbox` releases the payment. On expiry: nodes delete, get paid for the proven time, and the sender resends.

---

## 4. Phased plan

**Where the project is (2026-12-26):** phases 0 and 1 are done, and phase 2 is in progress. [docs/milestones.md](docs/milestones.md) says what is done and what comes next.

A part of a later phase may be tried early with coins without value. A trial does not count for the gate of its phase, and nothing has real value before the gate of phase 5.

Timing assumptions **[A]**: a small team of 3 to 5 developers (Rust, Go, Flutter, one with a cryptography background) plus outside economic advice. For a single person, multiply by 3 or 4. The design document notes that QRL has taken years: this plan targets **2.5 to 4 years to a mainnet with real money**, but family chat without a token is usable from phase 2.

### Phase 0 — Foundations (1–2 months)

**Goal:** the project exists in public and decisions can be made with evidence.

Deliverables:
- Public repository with this structure, chosen license, `CONTRIBUTING.md`, `SECURITY.md`, code of conduct, mandatory signed commits.
- ADRs for the big decisions: 0001 chain, 0002 chat (OpenMLS), 0003 Rust crypto, 0004 license, 0005 hash.
- Minimal CI: formatting, lint, tests, `cargo-deny`, `govulncheck`.
- `flake.nix` for a reproducible development environment.
- Port the existing encryption tool into the `pq-crypto` crate, with an algorithm-version header (crypto agility) and test vectors cross-checked against liboqs and NIST.
- First draft of the specification (`spec/`): packet, receipt, attestation and address formats.

Exit gate: ADRs approved by the project lead; `pq-crypto` passes cross-checked test vectors.

### Phase 1 — Specification and local prototype (4–6 months)

**Goal:** demonstrate the full delivery flow on a single machine.

Deliverables:
- `packet`: format, Reed-Solomon fragmentation, Merkle tree, receipts.
- `mailbox-node` v0: libp2p + hybrid QUIC + Kademlia + redb with expiry; simple retention challenges.
- `client-core` v0 + `cli`: create identity, send a file, collect, verify.
- Local chain (`chain/`) with `x/identity` and `x/attestations` in a 4-validator ML-DSA `localnet`.
- Formal model v0: Tamarin/ProVerif for send and collect; Quint for the mailbox lifecycle (created → held → collected/expired).
- Economic simulation v0: fees, issuance, node cost ([sim/economics](sim/economics/README.md)).
- Specification v0.1 published with test vectors.

Gate: a file travels from A to B through 5 nodes, survives 2 of them going down, is deleted on collection, and the attestation lands on the chain. The formal model finds no attacks on confidentiality or authenticity.

### Phase 2 — Open network and family chat (6–9 months)

**Goal:** a group of families can really chat, still without money.

Deliverables:
- Chat with **OpenMLS** (PQ suite) over mailboxes: 1:1 and groups, multiple devices per account (linked by QR).
- Flutter app (Android and Windows first; iOS, macOS and Linux when usage justifies them): Chats and Settings, invite by QR/link, key-change warning, large text.
- Recovery layers 1 and 2: multiple devices and passphrase backup (Argon2 + Shamir).
- An open network of nodes on volunteers' computers, which the app enters by itself ([ADR 0016](docs/adr/0016-open-network.md)): at least three nodes in different homes, some always on. No rented servers (decided 2026-12-25); renting them is considered again only if measured use justifies it ([deployment-and-gaps.md](docs/deployment-and-gaps.md) §2.0).
- A public test chain, at first with one validator on a computer of the project ([ADR 0015](docs/adr/0015-network-explorer.md)), and its explorer.
- Account recovery, linked devices, groups, photos and files in the app, not only in the command line; notifications, blocking and reporting, editing and deleting own messages, and opening the app with fingerprint or face.
- Load tests with Shadow (hundreds of simulated nodes).
- Content and node-operator liability policy **[O]**.
- Privacy of who, with whom and from where ([PRP-0003](docs/proposals/PRP-0003-metadata-privacy.md), accepted 2026-12-26): bridge only, then sealed delivery before the network is offered to the general public, then two hops. In phase 3, Tor as a function the user turns on.

Gate (the design's first control gate): sustained real use by a closed group (e.g. 50–200 people **[A]**) for 2 months, delivery > 99%, no security incidents.

### Phase 3 — Identity registry, verification and Roots (4–6 months)

**Goal:** trust without documents and working anti-spam, still with test tokens.

Deliverables:
- Complete `x/identity`: receive-key batches, revocation, devices.
- In-person QR vouches (the voucher's ML-DSA signature) and "verified by N people".
- `x/credentials`: registration and revocation of W3C VC 2.0 credential digests (`ssi` library with a custom ML-DSA suite).
- `roots` on the phone: personalized PageRank ("gravity"), weighted blocks, decay, 1–100 score and plain-word level; only the signed level goes to `x/roots`.
- `x/antispam`: first-contact deposit, green/yellow/red levels, burn or node fund.
- Attack simulations on Roots and anti-spam (Mesa + NetworkX): bot farms, coordinated blocking, throwaway accounts.
- Recovery layer 3 (guardians with a cancellable delay) as a chain module, and an optional printed key.
- "My Roots" screen, slow expiry of vouches, vouches at events, the shared task, and unanswered messages to strangers as the main spam signal.
- Bots that say they are bots, and a setting to accept them or not.
- Account levels 0 to 3 and rules for verifiers; voluntary deposit for more reach.

Gate: simulations show that mass messaging is not profitable and that a false-blocking attack does not sink a legitimate account. The open problem of **counting blocks without revealing who blocked whom** **[O]** has at least one chosen solution (e.g. aggregate counting on the blocked user's device, or commitments with proofs).

### Phase 4 — Payments and incentives (6–9 months)

**Goal:** nodes are paid for proven retention and people pay each other in chat, with test tokens.

Deliverables:
- `x/mailbox`: payment locked on send, payouts against retention proofs, node bond with slashing, release on collection or expiry.
- Money screen: one balance, "Send money" from the chat, fingerprint confirmation, warnings for new contacts or unusual amounts, limits that rise with use, "recently recovered" mode.
- Reserve for node rewards (15% of all tokens, PRP-0004), issuance for validators if any, development fund with gradual vesting, tester allocation with per-device limits: genesis parameters **[O]**.
- Payments are public (wallets, amount and time), but never the IP address or place of anyone: decided 2026-12-26. The wallet uses only the private network path and the chain holds no record per message. Wallets have keys apart from the chat account, and a user makes as many as they want with one tap ([PRP-0003](docs/proposals/PRP-0003-metadata-privacy.md) §5).
- Entry of nodes without tokens: a bond that starts small and grows, and a small starting loan.
- Economic simulation v2 with real data from the network.
- API for businesses and bots v0 (scoped keys, signed webhooks) — may move to phase 5.
- **Proposed:** encrypted vault (PRP-0001): spec, `x/storage` sharing code with `x/mailbox`, testnet prototype; compare first with existing storage networks. Paid launch with mainnet (phase 5).
- **Proposed:** mini node (PRP-0002): phones that choose to help keep extra encrypted copies of vault files while charging on Wi-Fi, and earn for what they prove. Prototype after the vault's. A test without rewards can measure phones earlier, in phase 2.
- Adaptive rewards (PRP-0004, accepted): the reward of each service rises when the capacity in use passes 60% and falls when there is too much, and never pays more than customers' payments plus a limited reserve.

Gate (the design's second control gate): simulation v2 shows profitable nodes under realistic traffic without relying only on issuance.

### Phase 5 — Audit and mainnet (6–12 months)

**Goal:** open the network with real money without losing value to a bug.

Deliverables:
- External audits with public reports: `pq-crypto`, `mailbox-node`, chain modules, app. Budget for at least two different firms **[A]**.
- Bug bounty program.
- Reproducible builds verified by two independent people; releases signed with SLH-DSA, 3 of 5 release managers.
- Public genesis with the distribution published before launch; seed nodes with a declared cap.
- Legal entity to steward the project (foundation or association) **[O]**.
- Rules for changing the software, the consensus rules and the parameters: who decides, with what majority and delay. A development fund that needs several signatures.
- Sunset clause for the initial signing control, written into the code.
- Periodic anchoring with OpenTimestamps.
- Liquidity: first an in-network exchange pool or direct payment in an existing currency as a bridge (routes A/B in the design); IBC bridges only once Cosmos supports relayers with ML-DSA **[V]**.

Gate: no open critical audit findings; incident drill and signing-key rotation drill completed.

### Phase 6 — Organizations (no date)

**Goal:** an organization uses Kemloop for its internal messages, on its own terms, and pays for it.

Deliverables: business accounts, secure zones with credentials of the organization, permissions by group and person, approval by two administrators, an optional audit log that members know about, business nodes (own or hosted), a team inbox, connectors and the full commercial API. The list is in [docs/milestones.md](docs/milestones.md).

Gate (proposed): one real organization uses a secure zone for 2 months, removing a member works in practice, and the business node passes an external audit.

### After phase 6 (no date)

Protection against someone who watches the whole network (mixnet), bridges, exchanges, the Roots "immune system".

---

## 5. What we write ourselves (and where the effort goes)

| Custom component | Crate / module | Estimated weight **[A]** |
|---|---|---|
| Expiring mailbox and proofs of retention | `mailbox-node`, `x/mailbox` | High |
| Deposit-based anti-spam | `x/antispam`, client | Medium |
| Roots (vouches, gravity, blocks, level) | `roots`, `x/roots` | High (more research than code) |
| Formats and receipts | `packet`, `spec/` | Medium |
| Crypto-agile wrapper | `pq-crypto` | Low–medium |
| Guardian recovery | `recovery`, chain module | Medium |
| App | `app/` | High (simple UX is hard) |
| OpenMLS + mailbox integration | `client-core` | Medium |

---

## 6. Main risks and responses

| Risk | Impact | Response in the plan |
|---|---|---|
| PQ libraries without independent audits **[V]** | Implementation bugs or timing leaks | Crypto-agile wrapper, cross-tests with liboqs and NIST vectors, prefer libcrux (formally verified) where it applies, audit in phase 5 |
| ML-DSA breaks IBC today **[V]** | No bridges or Cosmos exchanges at first | In-network liquidity or route A first; bridges once supported |
| Signature size (3.3 KB) | Low throughput and heavy blocks | Small validator set, attestations batched in Merkle trees, pruning |
| libp2p without a hybrid channel by default | Classical node-to-node channel | QUIC only, with rustls + aws-lc-rs and X25519MLKEM768 required; tests that reject any other group |
| AGPL license of SPQR **[A]** | Conflict with MIT/Apache | OpenMLS as the base |
| No real demand (the Filecoin lesson) | Nodes without income | Phase 2 without a token, with measured usage before scaling |
| Roots has no appeals and can be wrong | Legitimate users penalized | Slow changes, many signals, decay, simulation before launch |
| Visible metadata | Times, sizes and connections are observable; up to app 0.9.0, who talks to whom too | State it openly; PRP-0003 step by step |
| Regulation: token, payments, nodes | Blocking or sanctions | No public sale |
| Recovery for ordinary people | Loss of account and funds | Layers 1–2 from phase 2, guardians in phase 3 |
| Small team | Long timelines | Phases usable without a token; seek development-fund financing |

---

## 7. Repository governance

- Protected `main` branch, two reviews per change, signed commits.
- Numbered improvement proposals in `docs/proposals/` (BIP-style): `PRP-0001`, etc.
- Technical decisions in `docs/adr/`.
- Releases: reproducible build + SLH-DSA signatures from several release managers + digests in `VERIFICATION.md`.

---

## 8. Step-by-step path to launch

Each step points to the document that explains it in detail. Steps are in order; record each completed step in [docs/milestones.md](docs/milestones.md) and each decision in [docs/decision-log.md](docs/decision-log.md).

| # | Step | Phase | Guide |
|---|---|---|---|
| 1 | Move the repository to the `kemloop` GitHub organization, make it public, choose the license | 0 | [GUIDELINES.md](GUIDELINES.md), [ADR 0004](docs/adr/0004-license.md) |
| 2 | Approve ADRs 0001 (chain) and 0002 (chat); load the milestones as issues | 0 | [docs/adr/](docs/adr/), [docs/milestones.md](docs/milestones.md) |
| 3 | Publish the website (done: downloads, how it works, network explorer) | 0 | [docs/website-plan.md](docs/website-plan.md) |
| 4 | Bring the encryption tool into `pq-crypto`; draft the specification | 0 | [spec/](spec/) |
| 5 | Build the local prototype: packet, mailbox node, client core, chain modules, formal models | 1 | §4 above, [docs/chain-deployment.md](docs/chain-deployment.md) stages 0–1 |
| 6 | Open network on volunteers' computers: three or more nodes in different homes, some always on | 2 | [ADR 0016](docs/adr/0016-open-network.md), [docs/milestones.md](docs/milestones.md) |
| 7 | Public test chain, at first with one validator | 2 | [ADR 0015](docs/adr/0015-network-explorer.md), [docs/chain-deployment.md](docs/chain-deployment.md) stage 2 |
| 8 | Release the app: test versions from kemloop.com (done), then Google Play closed testing and F-Droid | 2 | [docs/android-release-plan.md](docs/android-release-plan.md) |
| 9 | Family chat in real use for 2 months (first gate) | 2 | §4 above |
| 10 | Identity, verification, Roots and anti-spam on the testnet | 3 | §4 above |
| 11 | Payments and incentives with test tokens (second gate) | 4 | §4 above |
| 12 | Audits, bug bounty, legal entity, genesis ceremony, mainnet | 5 | [docs/chain-deployment.md](docs/chain-deployment.md) stage 4, [docs/architecture.md](docs/architecture.md) |

The resources needed for the first version, and what is missing for a complete, scalable and secure network, are in [docs/deployment-and-gaps.md](docs/deployment-and-gaps.md).

## Sources verified (2026-12-13)

- Cosmos SDK, post-quantum keys: https://docs.cosmos.network/sdk/latest/keys/post-quantum-keys
- Cosmos SDK v0.55: https://docs.cosmos.network/sdk/latest/upgrade/v0.55-release
- rustls defaults (X25519MLKEM768 with aws-lc-rs): https://docs.rs/crate/rustls/latest/source/src/manual/defaults.rs
- State of PQ cryptography in Rust (Project Eleven, Jul 2025): https://www.projecteleven.com/blog/the-state-of-post-quantum-cryptography-in-rust-the-belt-is-vacant
- Post-quantum OpenMLS (Cryspen): https://cryspen.com/post/pq-openmls/
- MLS with ML-KEM (IETF): https://datatracker.ietf.org/doc/draft-mahy-mls-pq/
- Signal SPQR: https://signal.org/blog/spqr/
- Malachite: https://github.com/informalsystems/malachite
