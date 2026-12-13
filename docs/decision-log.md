# Decision log

Chronological record of project-level decisions. Newest first. Each entry states the decision, who made it, why, and where the details live. Entries are never deleted; a reversed decision gets a new entry that supersedes it.

| Date | Decision | Decided by | Rationale | Details |
|---|---|---|---|---|
| 2026-12-13 | Done: GitHub organization `kemloop` created; repository renamed and transferred to `kemloop/kemloop`; made **public**; description and topics set in English | Project lead | Executes the earlier decisions on brand, organization and visibility | https://github.com/kemloop/kemloop |
| 2026-12-13 | Android app distributed through three channels: direct APK (kemloop.com and GitHub Releases), Google Play and F-Droid; reproducible builds; proposed package name `com.kemloop.app` | Maintainers (package name pending project-lead confirmation) | Reach plus independent verification | [android-release-plan.md](android-release-plan.md) |
| 2026-12-13 | Website built by the project lead with Google AI Studio, in a separate repository `kemloop/website`, deployed as a static site on GitHub Pages; no analytics, no AI calls at runtime | Project lead (tool); maintainers (hosting) | Auditable static build from public source, no cost, no tracking | [website-plan.md](website-plan.md) |
| 2026-12-13 | Architecture must be auditable and transparent: reproducible builds, multi-signed releases, infrastructure as code, public genesis, public audits, public status and metrics | Project lead | Nobody should have to trust an operator | [architecture.md](architecture.md) |
| 2026-12-13 | Domains kemloop.com (primary) and kemloo.com (permanent redirect to kemloop.com) purchased | Project lead | Brand and typo protection | [infrastructure.md](infrastructure.md) §3 |
| 2026-12-13 | GitHub organization `kemloop`; the repository moves to `kemloop/kemloop` | Project lead | Community-owned home for the code, independent of a personal account | — |
| 2026-12-13 | Project brand is **Kemloop**. Supersedes the `mlkem-network` name decided earlier the same day | Project lead | Final brand with its own domains | [CHANGELOG.md](../CHANGELOG.md) |
| 2026-12-13 | All decisions and changes are recorded in Markdown inside the repository (this log, ADRs, PRPs, changelog) | Project lead | Full traceability for a public, community-run project | [GUIDELINES.md](../GUIDELINES.md) §2 |
| 2026-12-13 | The repository is **public** | Project lead | Needed to build and manage a community | [GUIDELINES.md](../GUIDELINES.md) §6 |
| 2026-12-13 | Repository renamed from `red-postcuantica` to **`mlkem-network`** (**superseded** by the Kemloop brand, above) | Project lead | English name that combines "network" with the implemented algorithm (ML-KEM) | — |
| 2026-12-13 | **Everything in the repository is written in English** (code, docs, file names, issues, commits) | Project lead | International community and contributors | [GUIDELINES.md](../GUIDELINES.md) §1 |
| 2026-12-13 | Directory, crate and module names translated to English (`pq-crypto`, `packet`, `mailbox-node`, `client-core`, `roots`, `recovery`; `x/identity`, `x/attestations`, `x/mailbox`, `x/credentials`, `x/roots`) | Project lead | Follows the English-only rule | [CHANGELOG.md](../CHANGELOG.md) |
| 2026-12-13 | The "Raíces" reputation system is called **Roots** in English | Maintainers | Follows the English-only rule | [glossary.md](glossary.md) |
| 2026-12-13 | No tool-attribution trailers in commits; commits are authored by the responsible human | Project lead | Clear authorship | [GUIDELINES.md](../GUIDELINES.md) §3 |
| 2026-12-13 | Phase 0 (Foundations) added before the five phases of the original design | Maintainers | ADRs, CI, reproducible environment and legal review must exist before the prototype | [PLAN.md](../PLAN.md) §4 |
| 2026-12-13 | **Proposed:** chain on Cosmos SDK v0.55 + CometBFT v0.40 (Go) instead of an all-Rust chain | Maintainers, pending project-lead approval | Native ML-DSA-65 support since Oct 2026 saves years of work | [ADR 0001](adr/0001-chain-cosmos-sdk.md) |
| 2026-12-13 | **Proposed:** chat on OpenMLS with PQ cipher suites instead of Signal's SPQR | Maintainers, pending project-lead approval | Permissive license; MLS handles groups and member removal | [ADR 0002](adr/0002-chat-openmls.md) |
| 2026-12-13 | **Proposed:** Apache-2.0 license | Maintainers, pending project-lead decision | Patent grant; same license as Cosmos SDK and CometBFT | [ADR 0004](adr/0004-license.md) |
| 2026-12-12 | Original design document written: open post-quantum network for chat and payments, off-chain 72-hour mailboxes, lightweight PoS chain, deposit-based anti-spam, Roots reputation, five-phase roadmap | Project lead | Starting point of the project | [PLAN.md](../PLAN.md) |
