# Changelog

All notable changes to this repository are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions will follow [Semantic Versioning](https://semver.org/) once code is released.

## [Unreleased]

### Added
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
