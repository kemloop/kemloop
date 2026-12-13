# Changelog

All notable changes to this repository are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions will follow [Semantic Versioning](https://semver.org/) once code is released.

## [Unreleased]

### Added
- `GUIDELINES.md` with the project rules: English only, traceability, commits, documentation, security, openness.
- `docs/decision-log.md`: chronological record of project-level decisions.
- `CHANGELOG.md` (this file).

### Changed
- Entire repository translated to English: documentation, file names, crate names, chain module names, issue templates.
- Crates renamed: `pq-cripto` → `pq-crypto`, `paquete` → `packet`, `nodo-buzon` → `mailbox-node`, `cliente-nucleo` → `client-core`, `raices` → `roots`, `recuperacion` → `recovery`. CLI package renamed to `mlkem-cli`, binary `mlkem`.
- Chain modules renamed: `x/identidad` → `x/identity`, `x/constancias` → `x/attestations`, `x/buzon` → `x/mailbox`, `x/credenciales` → `x/credentials`, `x/raices` → `x/roots`.
- Project name: **ML-KEM Network** (`mlkem-network`).

## 2026-12-13 — Initial structure

### Added
- End-to-end plan (`PLAN.md`): open-source technology per component, architecture, six phases with deliverables and gates, risks.
- Deployment resources and remaining work (`docs/deployment-and-gaps.md`).
- ADRs 0001–0005, open decisions, milestones, threat model draft, glossary, PRP template.
- Rust workspace skeleton (seven crates), `chain/`, `app/`, `sim/`, `formal/`, `testnet/`, `spec/` directories.
- CI workflow, `cargo-deny` configuration, Nix development shell, issue templates.
