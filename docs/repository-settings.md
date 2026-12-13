# Repository settings

Some project rules are enforced by GitHub settings rather than by files. They are listed here so that anyone can check them and so that changes leave a trace (record every change in [decision-log.md](decision-log.md)).

| Setting | Where (GitHub → Settings) | Value | Status |
|---|---|---|---|
| Visibility | General | Public | Done 2026-12-13 |
| Discussions | General → Features | Enabled | Pending |
| Private vulnerability reporting | Advanced Security | Enabled | Pending |
| Dependabot alerts and security updates | Advanced Security | Enabled | Pending |
| Ruleset for `main` | Rules → Rulesets | See below | Pending |

## Ruleset for `main`

- Require a pull request before merging, with **2 approvals** (GUIDELINES.md §3). While the project has a single maintainer, 1 approval plus the project lead as bypass actor is the pragmatic minimum; raise it to 2 once there are more maintainers.
- Require review from Code Owners ([.github/CODEOWNERS](../.github/CODEOWNERS)).
- Require status checks to pass: `Rust (fmt, clippy, test, docs)`, `Crypto cross-checks (liboqs, RustCrypto)`, `Envelope vectors checked with OpenSSL`, `Dependencies (licenses, advisories, sources)`, `Nix build and reproducibility check`.
- **Require signed commits.**
- Block force pushes and deletion.
- Require linear history.

## Signing your commits

GitHub accepts SSH or GPG signatures. With SSH (simplest):

```sh
git config --global gpg.format ssh
git config --global user.signingkey ~/.ssh/id_ed25519.pub
git config --global commit.gpgsign true
```

Then add the same public key in GitHub → Settings → SSH and GPG keys, as a **Signing key**. Commits made through GitHub's web interface are signed by GitHub automatically.
