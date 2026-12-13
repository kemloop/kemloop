# Contributing

Thank you for your interest. This project is at the design stage, so discussion and review are as valuable as code.

Read [GUIDELINES.md](GUIDELINES.md) first: it holds the project rules (English only, traceability, commits).

1. Open an issue before any large change. Protocol changes are submitted as a proposal in `docs/proposals/` (PRP).
2. Every commit must be signed. Every pull request needs two approving reviews.
3. CI must pass: formatting, lint, tests, `cargo-deny`, `govulncheck`.
4. Changes to `crates/pq-crypto` need new or updated test vectors.
5. Never commit secrets, private keys or personal data.
6. Write everything in English: code, comments, documentation, issues and commit messages.
7. Record decisions in `docs/decision-log.md` and changes in `CHANGELOG.md` in the same pull request.
