# Kemloop architecture: auditable and transparent by design

This document describes every component of Kemloop, how they connect, and, above all, **how anyone can check that each part does what it claims**. The rule behind it: nobody should have to trust an operator, including the Kemloop maintainers. Everything that matters is public, signed and reproducible.

Related documents: [PLAN.md](../PLAN.md) (phases), [infrastructure.md](infrastructure.md) (nodes and services), [chain-deployment.md](chain-deployment.md) (chain runbook), [android-release-plan.md](android-release-plan.md) (app distribution), [website-plan.md](website-plan.md) (kemloop.com), [threat-model.md](threat-model.md).

---

## 1. System overview

```
                            ┌──────────────────────────────────────────────┐
                            │                 PUBLIC LAYER                 │
                            │ kemloop.com (static site, built from source) │
                            │ GitHub: code, releases, audits, decisions    │
                            │ Explorer · Status page · Metrics dashboards  │
                            └──────────────────────┬───────────────────────┘
                                                   │ reads only public data
 ┌──────────────────────┐   hybrid PQ QUIC   ┌─────┴──────────────────┐   ML-DSA-65 txs   ┌──────────────────────────┐
 │ CLIENT (phone, PC)   │ ─────────────────▶ │ MAILBOX NODES          │ ────────────────▶ │ CHAIN (Cosmos SDK app)   │
 │ Flutter UI           │  encrypted         │ hold fragments ≤ 72 h  │  retention proofs │ validators + sentries    │
 │ client-core (Rust)   │  fragments         │ prove retention        │                   │ full / archive / RPC     │
 │ keys never leave     │ ◀───────────────── │ libp2p relays (NAT)    │ ◀──────────────── │ x/identity x/attestations│
 │ the device           │                    └────────────────────────┘   payouts         │ x/mailbox x/antispam ... │
 └──────────┬───────────┘                                                                 └────────────┬─────────────┘
            │ light-client verification of headers and proofs (no trusted server)                      │
            └──────────────────────────────────────────────────────────────────────────────────────────┘
```

| Layer | Components | Who runs it | Holds user content? |
|---|---|---|---|
| Client | Android app, iOS app, desktop app, CLI | Each user | Yes, encrypted at rest on the user's own device |
| Transport | Mailbox nodes, libp2p relays, bootstrap (seed) peers | Anyone (permissionless) | Only opaque encrypted fragments, deleted after collection or 72 h |
| Ledger | Validators, sentries, full nodes, archive nodes, public RPC | Validators (staked), anyone for full nodes | Never: identities, digests, payments only |
| Public layer | Website, GitHub, explorer, status page, dashboards | Project maintainers, mirrored by the community | Never |

---

## 2. Trust boundaries

| Boundary | What crosses it | Protection |
|---|---|---|
| Device ↔ network | Encrypted packets, signed transactions | End-to-end ML-KEM-768 + AES-256-GCM; ML-DSA-65 signatures; hybrid X25519MLKEM768 channel |
| Mailbox node ↔ chain | Retention proofs, payout claims | Proofs are verified on-chain; failure costs the node's bond |
| Validator ↔ validator | Blocks and votes | CometBFT BFT consensus with ML-DSA-65 keys; sentries hide validator IPs |
| Maintainers ↔ users | Software releases | Reproducible builds, 3-of-5 SLH-DSA release signatures, on-chain release attestations |
| Website ↔ users | Download links, digests, documentation | Static site built in public CI from source; digests cross-checked against GitHub Releases and the chain |

---

## 3. Transparency mechanisms: what anyone can verify, and how

| Claim | How to verify it | Where |
|---|---|---|
| The source code is the code that runs | Rebuild from a tagged commit with Nix and compare the SHA-256 digest with the published one | `VERIFICATION.md`, GitHub Releases |
| A release was approved by several maintainers | Check 3 of 5 SLH-DSA signatures against the public release keys | `release-keys/`, GitHub Releases |
| Nobody swapped a release after publishing | The release digest is also written on-chain as an attestation and anchored to Bitcoin with OpenTimestamps | Explorer, `x/attestations` |
| The Android app in Google Play matches the source | Compare the APK built reproducibly from source with the one from Play (signature scheme v3 block excluded) or with the F-Droid build | [android-release-plan.md](android-release-plan.md) §6 |
| The chain state is correct | Run a full node from genesis; it re-executes every block | [chain-deployment.md](chain-deployment.md) |
| The genesis and token distribution are fair | The genesis file and its SHA-256 are published before launch; allocations are listed in a public table | `networks/<chain-id>/genesis.json` |
| The infrastructure is configured as described | All infrastructure is code (OpenTofu + Ansible) in this repository, without secrets | `infra/` |
| The network is healthy | Public status page and read-only metrics dashboards | status.kemloop.com, metrics.kemloop.com |
| Decisions were made openly | Decision log, ADRs, PRPs, changelog, all versioned in Git | `docs/` |
| Security reviews happened | Full audit reports, unedited, with the commit audited | `audits/` |
| Funds of the development fund are used as announced | Fund address is public; periodic spending reports | `docs/treasury/` (phase 5) |
| Content is never stored on-chain | Chain modules only accept digests and fixed-size records; enforced in code and in the spec | `chain/x/*`, `spec/` |

---

## 4. Repository layout for auditability

```
kemloop/                      (this repository)
├── PLAN.md, GUIDELINES.md, CHANGELOG.md, VERIFICATION.md
├── spec/                     protocol specification + test vectors (published before code)
├── crates/                   Rust: pq-crypto, packet, mailbox-node, client-core, roots, recovery, cli
├── chain/                    Go: Cosmos SDK app (kemloopd) and x/ modules
├── app/                      Flutter app (Android, iOS, desktop)
├── infra/                    OpenTofu + Ansible for every public service (no secrets)
├── networks/                 genesis files, seed lists, chain parameters per network
├── release-keys/             public SLH-DSA keys of the release managers
├── audits/                   external audit reports
├── sim/, formal/, testnet/   simulations, formal models, local networks
└── docs/                     architecture, runbooks, ADRs, PRPs, decision log

kemloop/website               (separate repository, synced with Google AI Studio)
```

The website lives in its own repository because Google AI Studio's GitHub sync works on a whole repository; keeping it separate prevents site edits from touching protocol code.

---

## 5. Build and release pipeline

```
tagged commit ──▶ GitHub Actions (public logs) ──▶ reproducible build (Nix) ──▶ artifacts + SHA-256
                                                                                     │
           independent rebuild by 2 maintainers ◀────────────────────────────────────┤
                         │ digests match                                             │
                         ▼                                                           │
          3 of 5 SLH-DSA signatures (offline keys) ──▶ GitHub Release + VERIFICATION.md
                         │
                         ├──▶ on-chain release attestation (x/attestations) ──▶ OpenTimestamps anchor
                         ├──▶ Google Play (AAB) · F-Droid · direct APK on kemloop.com
                         └──▶ website download page reads digests from the GitHub Release
```

Rules:
- CI never holds release-signing keys. Signing happens offline.
- The Android upload key for Google Play is separate from the release-signing keys and is stored in a hardware token.
- Every artifact has an SBOM (CycloneDX) attached to the release.

---

## 6. Data inventory

| Data | Where it lives | Visibility | Retention |
|---|---|---|---|
| Message and file content | Sender and recipient devices; encrypted fragments on mailbox nodes | Only the participants | Devices: until the user deletes; nodes: until collection or 72 h |
| Private keys | User device (wrapped by the hardware keystore) | Only the user | Until the user deletes them |
| Public keys, key batches | Chain (`x/identity`) | Public | Permanent |
| Delivery attestations | Chain (Merkle roots in `x/attestations`) | Public digests only | Permanent |
| Payments | Chain (`bank`, `x/mailbox`) | Public | Permanent |
| Roots evidence (who talks to whom, blocks) | User device only | Only the user | Computed and discarded |
| Roots level | Chain (`x/roots`), signed | Public | Permanent, updated over time |
| Biometrics | Never leave the device's OS | Nobody | Not stored by Kemloop |
| Website analytics | None by default | — | — |

---

## 7. Operational transparency

- **Status page** (status.kemloop.com): uptime of seed nodes, RPC, relays and the website, with incident history.
- **Public dashboards** (metrics.kemloop.com): block height, block time, validator count, mailbox capacity, delivery success rate. Read-only, no personal data.
- **Incident reports**: every incident gets a public post-mortem in `docs/incidents/`.
- **Seed node operators** are listed with their contact in `networks/<chain-id>/seeds.md`, so the community can see who runs what and replace any of them.
- **Mirrors**: releases and the website are mirrored; mirrors are verified against the signed digests.
