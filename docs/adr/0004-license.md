# ADR 0004: License

Status: **accepted** (2026-12-13, project lead)

## Context
The project is public and community-driven, handles cryptography, and builds on Cosmos SDK and CometBFT (Apache-2.0).

## Options
MIT, Apache-2.0, or dual MIT/Apache-2.0.

## Decision
**Apache-2.0** for the whole repository. The full text is in [LICENSE](../../LICENSE) and every crate declares `license = "Apache-2.0"`.

## Rationale
Apache-2.0 includes an explicit patent grant, useful for cryptography, and is the license of Cosmos SDK and CometBFT.

## Consequences
- No AGPL/GPL dependencies in the core, so they do not constrain the license. `deny.toml` enforces the allowed list in CI.
- Signal's SPQR (AGPL) is used only as a design reference (ADR 0002).
- Contributions are accepted under Apache-2.0 (section 5 of the license); no separate CLA.
