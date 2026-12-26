# Repository settings

Some project rules are enforced by GitHub settings rather than by files. They are listed here so that anyone can check them and so that changes leave a trace (record every change in [decision-log.md](decision-log.md)).

| Setting | Where (GitHub → Settings) | Value | Status |
|---|---|---|---|
| Visibility | General | Public | Done 2026-12-13 |
| Social preview | General → Social preview | [`github-social.png`](../brand/images/github-social.png) | Done 2026-12-25 |
| Profile of the `kemloop` organization | Organization → Settings → General | Name "Kemloop", description, URL https://kemloop.com, no public email | Done 2026-12-25 |
| Avatar of the `kemloop` organization | Organization → Settings → Profile | [`app-icon-512.png`](../brand/images/app-icon-512.png) | Done 2026-12-25 |
| Discussions | General → Features | Enabled | Done 2026-12-13 |
| Private vulnerability reporting | Advanced Security | Enabled | Done 2026-12-13 |
| Dependency graph, Dependabot alerts and security updates | Advanced Security | Enabled | Done 2026-12-13 |
| Secret scanning and push protection | Advanced Security | Enabled | Done 2026-12-13 |
| Ruleset for `main` | Rules → Rulesets | See below | Done 2026-12-13 (ruleset `main`, active) |

## Ruleset for `main`

Applies to the default branch. No bypass actors.

- Require a pull request before merging, with all review conversations resolved.
  - Approvals required: **0 for now**. GitHub does not let authors approve their own pull requests, and the project has a single maintainer, so any higher number would block every change. Raise it to 2 (GUIDELINES.md §3) and turn on "Require review from Code Owners" as soon as there is a second maintainer.
- Require status checks to pass: `Rust (fmt, clippy, test, docs)`, `Crypto cross-checks (liboqs, RustCrypto)`, `Envelope vectors checked with OpenSSL`, `Dependencies (licenses, advisories, sources)`, `Nix build and reproducibility check`.
- **Require signed commits.**
- Block force pushes and deletion.
- Require linear history.

Because commits must be signed, merge pull requests with **Squash and merge** (GitHub signs the squashed commit). Rebase merges of unsigned commits are rejected.

## Signing your commits

GitHub accepts SSH or GPG signatures. With SSH (simplest):

```sh
git config --global gpg.format ssh
git config --global user.signingkey ~/.ssh/id_ed25519.pub
git config --global commit.gpgsign true
```

Then add the same public key in GitHub → Settings → SSH and GPG keys, as a **Signing key**. Commits made through GitHub's web interface are signed by GitHub automatically.
