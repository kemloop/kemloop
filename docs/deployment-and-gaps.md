# Deploying the first version, and remaining work

This document answers two questions:

1. What resources are needed to deploy the **first version** (v0.1)?
2. What is missing for the network to be **complete, scalable and secure**?

Figures marked **[A]** are reference estimates and must be confirmed with real quotes.

---

## 1. What the first version (v0.1) is

v0.1 is the end of **phases 1 and 2** of the [plan](../PLAN.md): an **open network** where a closed group of families can chat and send files with post-quantum encryption, **without a token of real value**. The chain runs on test tokens and only records identities and attestations.

It includes:

- A test chain with ML-DSA-65 keys, at first with one validator.
- Three or more mailbox nodes in different homes, some always on.
- An app for Android and Windows (iOS and others later) with 1:1 and group chat, QR invitations and basic recovery.
- A CLI to operate nodes and run tests.
- Specification v0.1 with test vectors.

It does not include: payments with real value, deposit-based anti-spam, Roots, bridges, a business API.

---

## 2. Resources to deploy v0.1

### 2.0 No rented servers (chosen path)

The network starts on computers that people already have, measures real use, and rents servers only if that use justifies it (project lead, 2026-12-25). This replaces the first plan of 2–3 low-cost servers.

| Item | Now | If use justifies it (§2.1) |
|---|---|---|
| Mailbox nodes | The Windows app of volunteers, with one button ([ADR 0012](adr/0012-node-in-the-app.md), [ADR 0016](adr/0016-open-network.md)). Goal: three or more in different homes, some always on | Dedicated mailbox nodes |
| Connection between homes | Public bridges of the iroh project, free and without guarantee ([ADR 0014](adr/0014-chat-between-homes.md)) | Bridges of the project or of volunteers (open decision 17) |
| Test chain | One validator on a computer of the project (open decision 19) | Four or more validators of different people |
| Explorer and website | Static pages on GitHub Pages ([ADR 0015](adr/0015-network-explorer.md)) | The same |
| Apps | Android and Windows, from kemloop.com; then Google Play (USD 25, paid once) and F-Droid | iOS (USD 99/year), macOS and Linux |
| External audits | Not before the trial with a closed group; planned before mainnet and funded with grants (for example NLnet, the Open Technology Fund, or the Interchain Foundation) | Full audits with public reports before real funds |

Monthly cost: none, apart from the domains, which are paid yearly.

Trade-offs accepted for the trial: the network works only while someone's node is on, and today there is one. With three, messages survive one of them leaving (spec/05 §2). The bridges belong to one company, which sees IP addresses. A chain with one validator is not decentralized, and stops when its computer is off. None of this holds real value, and the gate of phase 2 measures whether it is enough.

### 2.1 Infrastructure (full layout, only if use justifies it)

The full catalog of nodes and services, DNS names and security rules is in [infrastructure.md](infrastructure.md). Summary:

Spread the servers across at least **two providers and two regions** so the network does not depend on one.

| Resource | Quantity | Minimum spec **[A]** | Reference monthly cost **[A]** |
|---|---|---|---|
| Testnet validators | 4 | 4 vCPU, 16 GB RAM, 500 GB NVMe, 1 Gbps | USD 40–80 each |
| Sentry nodes in front of the validators | 4 | 2 vCPU, 4 GB RAM, 100 GB | USD 10–20 each |
| Seed mailbox nodes | 3–5 | 4 vCPU, 8 GB RAM, 1–2 TB disk, unmetered or high traffic | USD 40–80 each |
| Public RPC/API node + block explorer | 1–2 | 4 vCPU, 16 GB RAM, 1 TB NVMe | USD 40–80 each |
| Monitoring (Prometheus, Grafana, Loki, Alertmanager) | 1 | 2 vCPU, 4 GB RAM, 200 GB | USD 15–30 |
| libp2p relays (for phones behind NAT) | 2 | 2 vCPU, 4 GB RAM, good bandwidth | USD 10–20 each |
| **Approximate total** | | | **~USD 400–900/month** |

Additional services:

| Service | Purpose | Reference cost **[A]** |
|---|---|---|
| Domains kemloop.com (primary) and kemloo.com (redirect), DNS with DNSSEC | Website, seed nodes, documentation | Purchased Dec 2026; ~USD 13/year each |
| Documentation site | GitBook, synced from `gitbook/` ([documentation-site.md](documentation-site.md)) | Free plan |
| Backups of configuration and chain snapshots | Recovery from failures | Object storage, USD 5–20/month |

### 2.2 Accounts and tooling

| Resource | Purpose | Cost |
|---|---|---|
| GitHub organization (instead of a personal account) | Repositories, team permissions, branch rules | Free or Team plan |
| GitHub Actions | CI and reproducible builds | Included up to a usage limit |
| Branch protection, Dependabot, secret scanning, private vulnerability reporting | Repository security | Free |
| Google Play Console (organization account) | Publish the Android app; see [android-release-plan.md](android-release-plan.md) | USD 25 one-time |
| Google AI Studio | Build the website; see [website-plan.md](website-plan.md) | Free tier |
| Apple Developer Program | Publish on iOS (TestFlight) | USD 99/year |
| A Mac or macOS runners | Build the iOS app | Varies |
| Hardware security keys (YubiKey or Nitrokey) | Sign commits and protect maintainer accounts, 3–5 people | USD 50–80 each |
| Air-gapped machine | Generate and store the SLH-DSA release-signing keys | One dedicated computer |

### 2.3 People

| Role | Commitment for v0.1 **[A]** |
|---|---|
| Rust development (mailbox, client, cryptography) | 2 people |
| Go / Cosmos SDK development (chain) | 1 person |
| Flutter development (app) | 1 person |
| Security and applied cryptography | 1 person, part-time |
| Infrastructure operations (DevOps/SRE) | 1 person, part-time |
| User experience design | 1 person, part-time |
| Community management and support | 1 person, part-time |

### 2.4 v0.1 deployment steps

1. Freeze specification v0.1 and publish the test vectors.
2. Build binaries reproducibly (Nix) and verify the digest on two independent machines.
3. Sign the binaries with SLH-DSA (3 of 5 release managers) and publish the digests in `VERIFICATION.md`.
4. Generate the testnet genesis with `ml_dsa_65` as the only validator key type.
5. Bring up sentries, validators, RPC and explorer; then mailbox nodes and relays.
6. Enable monitoring and alerts before inviting users.
7. Publish the app in closed testing (Google Play), as an APK and on F-Droid. iOS (TestFlight) comes later (§2.0).
8. Invite the first group (50–200 people **[A]**) and measure delivery, latency and errors for 2 months.

---

## 3. What is missing for a complete, scalable and secure network

The state of each phase is in [milestones.md](milestones.md). The encryption, the packets, the mailbox node, the client core, the first two chain modules and the app for Android and Windows work as test versions, without an audit.

### 3.1 Functionality

| Missing | Why it matters | Priority |
|---|---|---|
| Nodes that are always on, in several homes | Today there is one node; while it is off nobody can send or receive | Critical |
| Recovery, linked devices and groups in the app | They exist only in the command line; whoever loses the phone loses the account | Critical |
| **Push notifications** | Android and iOS do not let an app listen to the network in the background. Without push, messages only arrive when the app is opened. iOS requires APNs (Apple's service); Android can use UnifiedPush (open) or FCM. The wake-up signal must reveal neither content nor sender | Critical |
| Own bridges for devices behind NAT | They connect through the public bridges of the iroh project, which have no guarantee (ADR 0014, open decision 17) | High |
| Rust light client for the chain with ML-DSA | The phone must verify the chain without trusting a server. The Rust CometBFT libraries may not support ML-DSA signatures yet: may require custom work | High |
| Signing Cosmos ML-DSA transactions from Rust | The client signs in Rust and the chain is in Go: formats must match exactly | High |
| Final post-quantum MLS suites | In use with a draft code point (ADR 0008); change it when IANA assigns the final one | High |
| Large files, photos and video | Fragmentation, resumable transfers and compression on the client | Medium |
| Backup and phone migration | Encrypted history backup with a recovery passphrase | Medium |
| Deposit-based anti-spam, Roots, credentials | Phase 3 | Medium (after v0.1) |
| Payments, node incentives and economics | Phase 4, requires simulations | Medium (after v0.1) |
| Liquidity, bridges and exchanges | Phase 5 and later; IBC does not yet support ML-DSA consensus keys | Low at first |
| Business and bot API, business accounts | A first API in phase 4; accounts for organizations in phase 6 | Low at first |

### 3.2 Scalability

| Missing | Detail |
|---|---|
| Chain throughput | With ~3.3 KB signatures, the starting ceiling is ~49 transactions per second with 1 MB blocks every 6 s. Batch attestations into Merkle trees, measure under real load and evaluate larger blocks |
| Chain storage growth | ML-DSA signatures multiply block size (~1.8 TB/year with 100 validators). Requires state pruning, state sync with snapshots and separate archive nodes |
| Mailbox notifications at scale | One broadcast topic per mailbox does not scale to millions of users. Batched notifications or direct node queries must be designed |
| Load testing | Shadow simulations with thousands of nodes and millions of messages before opening the network |
| Bandwidth on phones | PQ keys and signatures are large; measure data and battery usage |
| Large groups | MLS scales well, but groups of hundreds of people must be tested |
| RPC infrastructure | Load balancing, caching and rate limits for public nodes |

### 3.3 Security

| Missing | Detail |
|---|---|
| Complete threat model | A draft is in [threat-model.md](threat-model.md); it must be detailed per component |
| Formal models | Send and collect (Tamarin) and the mailbox (Quint) are done; conversations, entry to the network and payments are not modelled |
| External audits | Cryptography, mailbox node, chain modules and app, with public reports, before handling real funds. Typical industry budget: tens to hundreds of thousands of USD **[A]** |
| Constant-time review | Rust PQ libraries have no independent audit; review for timing leaks |
| Continuous fuzzing | `cargo-fuzz` in CI and an application to OSS-Fuzz |
| Bug bounty program | Before mainnet |
| Validator key management | Common remote-signing tools (tmkms, Horcrux) may not support ML-DSA yet: verify or build. Sentry architecture against denial-of-service attacks |
| Release-key ceremony | Offline SLH-DSA key generation, 3-of-5 split, rotation and revocation plan |
| Supply chain | Reproducible builds, SBOM, pinned dependencies, `cargo-deny`, `govulncheck`, OpenSSF Scorecard |
| Metadata privacy | The network sees who sends to whom; plan in [PRP-0003](proposals/PRP-0003-metadata-privacy.md), accepted; step 1 (bridge only) is built |
| Incident response | Published procedure, contacts, drills |

### 3.4 Organization

| Missing | Detail |
|---|---|
| Personal data protection | Local laws (for example, Argentina's Law 25.326) and GDPR if there are European users |
| Node-operator liability | Operators hold encrypted third-party fragments they cannot read |
| Legal entity | A foundation or association to steward the project, the development fund and the keys |
| App terms of service and privacy policy | Required by Google Play and the App Store |

### 3.5 Community (public project)

| Missing | Detail |
|---|---|
| Discussion channel | GitHub Discussions is on; optionally a chat room on the network itself |
| Contributor onboarding | `good first issue` labels, contributor guide per component |
| Public roadmap | GitHub Projects board built from [milestones.md](milestones.md) |

---

## 4. Summary

| Stage | Key resources | Reference cost **[A]** |
|---|---|---|
| v0.1, without rented servers (chat without a token, Android and Windows) | Volunteers' nodes, public bridges, Google Play account | No monthly cost |
| v0.1, full layout (after measured growth) | ~15 servers, both app stores, 5–7 people | Infrastructure ~USD 400–900/month + team |
| Mainnet with payments | All of the above + audits, bug bounty, economic advice, legal entity | Audits: the largest one-time cost |
