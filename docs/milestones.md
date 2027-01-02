# Milestones and issues by phase

What is done and what is missing in each phase, reviewed against the code on 2026-12-26. Most lines have an issue on GitHub (its number is in parentheses where it is still open). Control gates close each phase.

| Phase | State | What is missing |
|---|---|---|
| 0. Foundations | **Done** | Nothing |
| 1. Specification and prototype | **Done** | Nothing |
| 2. Open network and chat | **In progress: this is the current phase** | More nodes, the missing parts of the app, sealed delivery, the trial with a closed group |
| 3. Identities, verification and Roots | Not started | Everything |
| 4. Payments and incentives | Not started as a phase; its rules are decided and a trial with test coins is in app v0.8.0 | Everything that has to resist people who cheat |
| 5. Audit and mainnet | Not started | Everything |
| 6. Organizations | Not started | Everything |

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
- [x] kemloo.com redirects to kemloop.com, with and without `www`
- [x] Add a code of conduct
- [x] Enable GitHub Discussions, private vulnerability reporting and the `main` ruleset ([repository-settings.md](repository-settings.md))
- [x] Files made by the original encryption tool (#12): closed without a converter. There are none that have to be opened (project lead, 2026-12-26)
- [x] **Gate:** ADRs approved and `pq-crypto` passes the vectors (met on 2026-12-13). Phase closed on 2026-12-26, with the redirect of kemloo.com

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
- [x] One open network that the app enters by itself (ADR 0016), which is also step 1 of [PRP-0003](proposals/PRP-0003-metadata-privacy.md) (bridge only). Tried with app v0.7.0 and a phone on mobile data
- [x] Google Play organization account and developer verification

**Next, in this order**
1. A network that does not depend on one computer
   - [ ] Three or more nodes in different homes, some always on (#48). Today there is one, and while it is off nobody can send or receive. The app can keep it on ([ADR 0024](adr/0024-node-always-on.md)), still to be tried on a real computer
   - [ ] Test between two homes and with two phones (#41)
   - [ ] Who runs the bridges for a public launch (#109, [open decision 17](open-decisions.md))
2. What the app still lacks for a family
   - [ ] Notifications while the app is closed (#101): built ([ADR 0019](adr/0019-message-notifications.md)), not tried on real devices yet
   - [x] No message lost when the app closes while reading, and no limit of messages for a contact who is off ([ADR 0022](adr/0022-no-message-lost-on-the-device.md)). Still to be tried on real phones
   - [x] A late message does not hold back the others, and an expired one can be sent again ([ADR 0025](adr/0025-late-and-expired-messages.md)). Still to be tried on real phones
   - [x] Account recovery in the app, from a file with a password ([ADR 0020](adr/0020-account-backup-in-the-app.md)). Still to be tried on real phones
   - [ ] Linked devices in the app: the same account on several devices at once, and moving it with a QR code (#102; they exist only in the command line)
   - [x] Photos and files in the app (#103, [ADR 0026](adr/0026-photos-and-files-in-chats.md)), without the place stored inside photos. Still to be tried on real phones
   - [ ] Group chats in the app (#104; they exist only in the command line). Whoever is invited accepts before receiving messages
   - [x] Block a person ([ADR 0021](adr/0021-blocking-people.md)). Still to be tried on real phones
   - [ ] Report a person (#105), once the content policy says where reports go (#52); the content goes with the report only if the user attaches it
   - [x] Edit and delete own messages (#106, [ADR 0027](adr/0027-editing-and-deleting-messages.md)) in one-to-one chats; groups in the app come with #104. The app says that this cannot remove copies already made. Still to be tried on real phones
   - [ ] Open the app with fingerprint or face (#107)
   - [ ] Keys and history encrypted with the phone's Keystore (#107)
3. Privacy and rules, before the network is offered to the general public
   - [x] Sealed delivery: nodes do not see who writes to whom (#108, [ADR 0028](adr/0028-sealed-delivery.md)). In app 0.10.0; still to be tried on real phones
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
- [x] Real payments of the test chain in the explorer, kemloop.com/scan
- [ ] Status page, public metrics, faucet (#49): with the public test chain
- [ ] Prometheus/Grafana dashboards (#51) and infrastructure as code in `infra/` (#47): only if the project comes to run servers
- [ ] Two hops for every request (PRP-0003): when there are several independent operators
- [ ] Measure phones as mini nodes, opt-in and without rewards ([PRP-0002](proposals/PRP-0002-mini-node.md) §7)
- [ ] iOS, macOS and Linux apps (#46): when usage justifies the cost

## Phase 3 — Identities, verification and Roots
In order: each group needs the one before it.

1. Identity on the chain
   - [ ] Complete `x/identity` (key batches, revocation, devices)
   - [ ] Recovery layer 3: guardians with a cancellable delay
   - [ ] Printed last-resort key, optional ([spec/09](../spec/09-recovery.md) leaves its encoding open)
2. Vouches between people
   - [ ] In-person QR vouches, mutual if both want, that can be withdrawn
   - [ ] Vouches and levels expire slowly when an account is not used, and renew by themselves with normal use
   - [ ] Vouches between several people at an event; many made at once count less
   - [ ] Shared task: a short optional exchange after scanning the QR code, which adds a small extra level to the vouch. Computed on the phones; no profile of anyone is kept, and it must be usable by people with impaired sight or movement
3. Roots
   - [ ] `crates/roots`: gravity, weighted blocks, decay, 1–100 score
   - [ ] Main spam signal: messages to strangers that nobody answers, in a recent window. Many strangers who do answer cost nothing
   - [ ] Chosen solution for counting blocks without revealing who blocked
   - [ ] `x/roots`: signed level on chain
   - [ ] "My Roots" screen: own tree, level and number, how many people blocked you, and simple advice to improve. Others see an organic image, the level and the number, never connections. Hidden connections do not add to the number
4. Anti-spam
   - [ ] `x/antispam`: first-contact deposit and levels
   - [ ] Voluntary deposit for more reach; it adds to vouches and never replaces them
5. Bots
   - [ ] Accounts declare that they are bots, and the profile shows it before the chat starts. Bots neither give nor receive vouches of humanity
   - [ ] Each person chooses whether to accept messages from bots
   - [ ] How to mark an assistant that acts for a person ([open decision 21](open-decisions.md))
6. Verified accounts
   - [ ] `x/credentials` with W3C VC 2.0 (`ssi` + ML-DSA suite)
   - [ ] Account levels 0 to 3 and what each allows. Anyone can be a verifier, and each user chooses which ones to trust; the badge shows only the level unless the person shows more

**Not tied to that order**
- [ ] Tor as a function the user turns on ([PRP-0003](proposals/PRP-0003-metadata-privacy.md) §4)
- [ ] Attack simulations (Mesa + NetworkX), including fake vouches at events and unanswered messages from a real shop
- [ ] **Gate:** simulations show that mass spam is not profitable

## Phase 4 — Payments and incentives
Decided ahead of the phase: payment privacy, separate wallets, the reserve of 15% for nodes and the rule for rewards. A trial of wallets and rewards with test coins is in app v0.8.0 ([ADR 0017](adr/0017-test-chain-in-the-app.md)). Its nodes prove only that they are on, not that they store anything, so the items below stay open.
- [ ] `x/mailbox`: deposit on send, payout on proof, bond and slashing
- [ ] Entry of a node without tokens: a bond that starts small, with little data, and grows as the node proves its work; then a small starting loan, limited per identity, after a trial period
- [ ] Money screen with payment protections: fingerprint, warnings, a daily limit set by the user, low limits for new accounts, and the "recently recovered" mode
- [ ] Issuance and genesis parameters (test tokens)
- [x] Payment privacy decision: public payments, without the IP address or place of anyone ([PRP-0003](proposals/PRP-0003-metadata-privacy.md) §5)
- [ ] Wallets apart from the chat account, as many as the user wants and each made with one tap, that use only the private network path; no chain record per message; test of a payer who wants to locate the receiver
- [ ] Economic simulation v2 with real data
- [ ] Business and bot API v0: scoped keys that can be revoked, signed webhooks. A connected system is one more device of the account, with its own keys, and the other person sees it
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
- [ ] Rules for changing the rules: who proposes, who decides, the majority needed and the delay before a change applies, for the software, the consensus rules and the parameters ([open decision 22](open-decisions.md))
- [ ] Development fund that needs several signatures, with public spending reports
- [ ] Incident procedure and roles written and practised
- [ ] Sunset clause for initial control
- [ ] Anchoring with OpenTimestamps
- [ ] Initial liquidity (in-network pool or payment in an existing currency)
- [ ] **Gate:** no open critical findings, incident drill completed

## Phase 6 — Organizations
Paid accounts for companies, on the same app and network. It needs groups (phase 2), credentials (phase 3), the API (phase 4) and the audits (phase 5). Messages, images and files only: no office suite and no video calls.

- [ ] Business account, with a visible sign that it belongs to an organization and which one
- [ ] Secure zones: closed groups for accounts with a credential of the organization, whose keys change when someone leaves
- [ ] Entry with a QR code or credential of the organization, removal of employees and lost phones, and the organization as recovery guardian
- [ ] Permissions by group and by person: enter, read, write, edit, delete
- [ ] Two administrators approve sensitive changes, and members are told when someone joins
- [ ] Audit log, off by default and kept only in the organization's own node. Members are told before they join what is kept and who can read it
- [ ] Business node, run by the organization or hosted for it ([open decision 23](open-decisions.md)), with update alerts
- [ ] Team inbox: several people answer for one account, with assigned conversations
- [ ] Connectors for customer and shop systems, on the API
- [ ] **Gate (proposed):** one real organization uses a secure zone for 2 months; removing a member works in practice; the business node passes an external audit
