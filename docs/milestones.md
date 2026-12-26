# Milestones and issues by phase

Each line is an issue to create on GitHub with its phase label. Control gates close each phase.

## Phase 0 — Foundations
- [x] Choose the license (ADR 0004)
- [x] Approve ADR 0001 (chain), 0002 (chat), 0003 (crypto), 0005 (hash)
- [x] CI: formatting, lint, tests, cargo-deny, govulncheck
- [x] Reproducible environment with Nix (`flake.nix`)
- [x] Port the encryption tool into `crates/pq-crypto` with a version header
- [x] Test vectors cross-checked against liboqs and NIST ACVP
- [x] Draft of `spec/`: packet, receipt, attestation, address
- [x] Create the `kemloop` GitHub organization, transfer and rename the repository, make it public
- [ ] Website v1 on kemloop.com (AI Studio → `kemloop/website` → GitHub Pages), kemloo.com redirect
- [x] Add a code of conduct
- [x] Enable GitHub Discussions, private vulnerability reporting and the `main` ruleset ([repository-settings.md](repository-settings.md))
- [ ] Confirm byte compatibility with files made by the original encryption tool
- [ ] **Gate:** ADRs approved and `pq-crypto` passes the vectors

## Phase 1 — Specification and local prototype
- [x] `packet`: format, Reed-Solomon, Merkle, receipts (and ML-DSA-65 identities and addresses in `pq-crypto`)
- [x] `mailbox-node` v0: libp2p + hybrid QUIC + Kademlia + redb store with 72 h expiry
- [x] Retention challenges v0 (format in `packet`, served by `mailbox-node`, checked by the client)
- [x] `client-core` v0 and `cli`: identity, send, collect, verify
- [x] `chain/`: Cosmos SDK app with `x/identity` and `x/attestations`, 4-validator ML-DSA localnet
- [x] Tamarin model of send and collect
- [x] Quint model of the mailbox lifecycle
- [x] Economic simulation v0 (standard-library Python in the cadCAD style)
- [x] Specification v0.1 published with vectors
- [x] **Gate:** file A→B through 5 nodes, tolerates 2 failures, deleted on collection, attestation on chain ([phase1-gate.md](phase1-gate.md), `scripts/phase1-gate.sh`, run in CI)

## Phase 2 — Transport on a testnet and family chat
Progress and what is open are summarised in [status-report.md](status-report.md).
- [x] OpenMLS integration with a PQ suite over mailboxes (1:1 and groups): `crates/conversations` with saved state, and the `kemloop chat` commands (app in a later item)
- [x] Specification chapter 06 (conversations) v0.1 with test vectors
- [x] Link multiple devices by QR: device certificates, multi-device conversations with unlinking, `kemloop device` commands
- [ ] Flutter Android app: Chats, Settings, QR/link invite, key-change warning (part A done: app shell, account, contacts, my QR code and link, text size, test APK in CI; next: automatic delivery and conversations)
- [x] Node inside the desktop app, found on the local network without typing addresses, with a "My node" section (ADR 0012)
- [ ] Google Play organization account, developer verification, package `com.kemloop.app` registered
- [ ] Reproducible Android build; signed APK in GitHub Releases; F-Droid submission
- [ ] Play internal and closed testing (≥ 14 days)
- [ ] Website download page with digests and verification guide
- [ ] iOS and desktop app (after the Android launch, when usage justifies the cost)
- [ ] Chat between different homes through public bridges, without servers of the project (ADR 0014); done in code, to be tried by two real homes
- [x] Recovery layers 1 and 2 (devices, Argon2 + Shamir): library, spec/09, vectors, `kemloop recovery` and `scripts/recovery-demo.sh`
- [ ] Infrastructure as code in `infra/` (OpenTofu + Ansible)
- [ ] Public testnet (`networks/kemloop-testnet-1/`), lean launch: 2–3 low-cost servers with validators and mailbox nodes together, plus volunteer nodes; 3–5 seed nodes as it grows
- [ ] Status page, explorer, public metrics, faucet
- [ ] Load tests with Shadow
- [ ] Prometheus/Grafana dashboards
- [ ] Content and node-operator liability policy
- [ ] Measure phones as mini nodes, opt-in and without rewards (proposed, [PRP-0002](proposals/PRP-0002-mini-node.md) §7)
- [ ] Metadata privacy ([PRP-0003](proposals/PRP-0003-metadata-privacy.md)): bridge only; sealed delivery before the network is offered to the general public; two hops when there are several independent operators
- [ ] **Gate:** closed group using the chat for 2 months, delivery > 99%

## Phase 3 — Identities, verification and Roots
- [ ] Complete `x/identity` (key batches, revocation, devices)
- [ ] In-person QR vouches
- [ ] `x/credentials` with W3C VC 2.0 (`ssi` + ML-DSA suite)
- [ ] `crates/roots`: gravity, weighted blocks, decay, 1–100 score
- [ ] `x/roots`: signed level on chain
- [ ] `x/antispam`: first-contact deposit and levels
- [ ] Attack simulations (Mesa + NetworkX)
- [ ] Recovery layer 3: guardians with a cancellable delay
- [ ] Chosen solution for counting blocks without revealing who blocked
- [ ] Tor as a function the user turns on ([PRP-0003](proposals/PRP-0003-metadata-privacy.md) §4)
- [ ] **Gate:** simulations show that mass spam is not profitable

## Phase 4 — Payments and incentives
- [ ] `x/mailbox`: deposit on send, payout on proof, bond and slashing
- [ ] Money screen with payment protections
- [ ] Issuance and genesis parameters (test tokens)
- [x] Payment privacy decision: public payments, without the IP address or place of anyone ([PRP-0003](proposals/PRP-0003-metadata-privacy.md) §5)
- [ ] Wallets apart from the chat account, as many as the user wants and each made with one tap, that use only the private network path; no chain record per message; test of a payer who wants to locate the receiver
- [ ] Economic simulation v2 with real data
- [ ] Business and bot API v0
- [ ] Encrypted vault prototype on testnet (proposed, PRP-0001; compare with existing storage networks first)
- [ ] Mini node prototype with test rewards, after the vault prototype (proposed, [PRP-0002](proposals/PRP-0002-mini-node.md))
- [ ] Rewards that follow the need for capacity, with test tokens (proposed, [PRP-0004](proposals/PRP-0004-adaptive-rewards.md))
- [ ] **Gate:** profitable nodes in simulation

## Phase 5 — Audit and mainnet
- [ ] External audits (crypto, mailbox, chain, app)
- [ ] Bug bounty program
- [ ] Reproducible build verified by two people
- [ ] Releases signed with SLH-DSA, 3 of 5
- [ ] Genesis and distribution published
- [ ] Legal entity incorporated
- [ ] Sunset clause for initial control
- [ ] Anchoring with OpenTimestamps
- [ ] Initial liquidity (in-network pool or payment in an existing currency)
- [ ] **Gate:** no open critical findings, incident drill completed
