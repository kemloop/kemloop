# Milestones and issues by phase

What is done and what is missing in each phase, reviewed against the code on 2026-12-26. Most lines have an issue on GitHub (its number is in parentheses where it is still open). Control gates close each phase.

| Phase | State | What is missing |
|---|---|---|
| 0. Foundations | Goal met, two small items open | The redirect of kemloo.com, and what to do about files of the original encryption tool |
| 1. Specification and prototype | **Done** | Nothing |
| 2. Open network and chat | **In progress: this is the current phase** | More nodes, the missing parts of the app, sealed delivery, the trial with a closed group |
| 3. Identities, verification and Roots | Not started | Everything |
| 4. Payments and incentives | Not started as a phase; its rules are decided and a trial with test coins is in preparation | Everything that has to resist people who cheat |
| 5. Audit and mainnet | Not started | Everything |

**Trials of later phases.** A part of a later phase may be tried early, to learn from it. A trial uses coins without value, does not count for the gate of its phase, and does not replace what the phase has to build. Nothing has real value before the gate of phase 5.

## Phase 0 — Foundations
- [x] Choose the license (ADR 0004)
- [x] Approve ADR 0001 (chain), 0002 (chat), 0003 (crypto), 0005 (hash)
- [x] CI: formatting, lint, tests, cargo-deny, govulncheck
- [x] Reproducible environment with Nix (`flake.nix`)
- [x] Port the encryption tool into `crates/pq-crypto` with a version header
- [x] Test vectors cross-checked against liboqs and NIST ACVP
- [x] Draft of `spec/`: packet, receipt, attestation, address
- [x] Create the `kemloop` GitHub organization, transfer and rename the repository, make it public
- [x] Website v1 on kemloop.com: static site in [`site/`](../site/), on GitHub Pages with HTTPS (it replaced the AI Studio site in a separate repository)
- [ ] kemloo.com redirects to kemloop.com (#13): on 2026-12-26 it still shows the registrar's page. Project lead, in the registrar's settings ([website-plan.md](website-plan.md), the GoDaddy steps)
- [x] Add a code of conduct
- [x] Enable GitHub Discussions, private vulnerability reporting and the `main` ruleset ([repository-settings.md](repository-settings.md))
- [ ] Confirm byte compatibility with files made by the original encryption tool (#12): needs its source code, or the project lead's decision that no old files have to be opened. Nothing in later phases depends on it
- [ ] **Gate** (#15): ADRs approved and `pq-crypto` passes the vectors. Both conditions are met since 2026-12-13; it closes with the two items above, done or deferred by the project lead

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

## Phase 2 — Open network and chat
The network runs on computers of volunteers, without rented servers (decision log, 2026-12-25 and 2026-12-26). Dated summaries are in [status-report.md](status-report.md).

**Done**
- [x] OpenMLS integration with a PQ suite over mailboxes (1:1 and groups): `crates/conversations` with saved state, and the `kemloop chat` commands
- [x] Specification chapter 06 (conversations) v0.1 with test vectors
- [x] Link multiple devices by QR: device certificates, multi-device conversations with unlinking, `kemloop device` commands
- [x] Recovery layers 1 and 2 (devices, Argon2 + Shamir): library, spec/09, vectors, `kemloop recovery` and `scripts/recovery-demo.sh`
- [x] Automatic delivery to people who are offline (ADR 0011)
- [x] App with one-to-one chats, contacts by QR or link, notice when a contact's devices change, and text size
- [x] The app for Windows, ahead of the Android launch
- [x] Node inside the desktop app, found on the local network without typing addresses, with a "My node" section (ADR 0012). Tried with a laptop and a phone on one Wi-Fi
- [x] New versions offered and installed inside the app (ADR 0013)
- [x] Chat outside the own Wi-Fi through public bridges, without servers of the project (ADR 0014). Tried with a phone on mobile data
- [x] One open network that the app enters by itself (ADR 0016), which is also step 1 of [PRP-0003](proposals/PRP-0003-metadata-privacy.md) (bridge only). In the code for app v0.7.0; to be tried on real phones
- [x] Google Play organization account and developer verification

**Next, in this order**
1. A network that does not depend on one computer
   - [ ] Three or more nodes in different homes, some always on (#48). Today there is one, and while it is off nobody can send or receive
   - [ ] Test between two homes and with two phones (#41)
   - [ ] Who runs the bridges for a public launch ([open decision 17](open-decisions.md))
2. What the app still lacks for a family
   - [ ] Notifications while the app is closed
   - [ ] Account recovery and linked devices in the app (they exist only in the command line)
   - [ ] Group chats in the app (they exist only in the command line)
   - [ ] Keys and history encrypted with the phone's Keystore
3. Privacy and rules, before the network is offered to the general public
   - [ ] Sealed delivery: nodes do not see who writes to whom ([PRP-0003](proposals/PRP-0003-metadata-privacy.md))
   - [ ] Content and node-operator liability policy (#52)
   - [ ] Load tests with Shadow (#50)
4. Distribution
   - [ ] Signed releases with the final key, reproducible Android build, F-Droid (#42). Test versions are already signed with a test key
   - [ ] Download page: it is online with SHA-256 codes; missing, the guide to verify a reproducible build (#45)
   - [ ] Package `com.kemloop.app` registered with the first build uploaded to Google Play (#43), then internal and closed testing (#44)
5. The trial
   - [ ] **Gate** (#53): a closed group uses the chat for 2 months, delivery > 99%, no security incidents

**When there is a reason**
- [ ] Public test chain, at first with one validator on a computer of the project ([open decision 19](open-decisions.md)); `networks/kemloop-testnet-1/` with several validators when there are people to run them (#48)
- [ ] Live data in the explorer (its page, kemloop.com/scan, is done), status page, public metrics, faucet (#49): with the public test chain
- [ ] Prometheus/Grafana dashboards (#51) and infrastructure as code in `infra/` (#47): only if the project comes to run servers
- [ ] Two hops for every request (PRP-0003): when there are several independent operators
- [ ] Measure phones as mini nodes, opt-in and without rewards ([PRP-0002](proposals/PRP-0002-mini-node.md) §7)
- [ ] iOS, macOS and Linux apps (#46): when usage justifies the cost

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
Decided ahead of the phase: payment privacy, separate wallets, the reserve of 15% for nodes and the rule for rewards. A trial of wallets and rewards with test coins is in preparation. Its nodes prove only that they are on, not that they store anything, so the items below stay open.
- [ ] `x/mailbox`: deposit on send, payout on proof, bond and slashing
- [ ] Money screen with payment protections
- [ ] Issuance and genesis parameters (test tokens)
- [x] Payment privacy decision: public payments, without the IP address or place of anyone ([PRP-0003](proposals/PRP-0003-metadata-privacy.md) §5)
- [ ] Wallets apart from the chat account, as many as the user wants and each made with one tap, that use only the private network path; no chain record per message; test of a payer who wants to locate the receiver
- [ ] Economic simulation v2 with real data
- [ ] Business and bot API v0
- [ ] Encrypted vault prototype on testnet (proposed, PRP-0001; compare with existing storage networks first)
- [ ] Mini node prototype with test rewards, after the vault prototype ([PRP-0002](proposals/PRP-0002-mini-node.md))
- [ ] Rewards that follow the need for capacity, with test tokens and proofs of work done ([PRP-0004](proposals/PRP-0004-adaptive-rewards.md))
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
