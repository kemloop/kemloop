# Contributing

Thank you for your interest. The app is a test version and much of the network is still a design, so testing, discussion and review are as valuable as code.

Read [GUIDELINES.md](GUIDELINES.md) first: it holds the project rules (English only, traceability, commits). Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

1. Open an issue before any large change. Protocol changes are submitted as a proposal in `docs/proposals/` (PRP).
2. Every commit must be signed ([how](docs/repository-settings.md#signing-your-commits)). Every pull request needs two approving reviews once there is a second maintainer ([current rule](docs/repository-settings.md)).
3. CI must pass: formatting, clippy, tests, docs, crypto cross-checks, `cargo-deny`, the Nix reproducibility check and, for `chain/`, `govulncheck`. Run the same commands locally inside `nix develop` (see the README).
4. Changes to `crates/pq-crypto` need new or updated test vectors.
5. Never commit secrets, private keys or personal data.
6. Write everything in English: code, comments, documentation, issues and commit messages.
7. Record decisions in `docs/decision-log.md` and changes in `CHANGELOG.md` in the same pull request.

By contributing you agree that your contribution is licensed under [Apache-2.0](LICENSE).
