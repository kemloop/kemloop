# Project guidelines

These rules apply to everyone who works on this repository: maintainers, contributors and any tooling. When a rule changes, record the change in [docs/decision-log.md](docs/decision-log.md).

## 1. Language

- **Everything in this repository is written in English**: code, identifiers, comments, documentation, file and directory names, issues, pull requests, commit messages and release notes.
- Translations for end users (the app's interface) live in dedicated localization files, never in code or documentation.

## 2. Traceability

Every relevant change must leave a written trace inside the repository:

| What happened | Where it is recorded |
|---|---|
| A project-level decision (name, visibility, license, scope, governance, priorities) | [docs/decision-log.md](docs/decision-log.md), one dated entry per decision |
| A technical architecture decision | A new ADR in [docs/adr/](docs/adr/), and a one-line entry in the decision log |
| A change to the protocol, formats or network parameters | A proposal (PRP) in [docs/proposals/](docs/proposals/) |
| A user-visible or repository-visible change | [CHANGELOG.md](CHANGELOG.md), under "Unreleased" until a release is cut |
| A new open question | [docs/open-decisions.md](docs/open-decisions.md) |
| Progress on the plan | Checkboxes in [docs/milestones.md](docs/milestones.md) and the linked GitHub issues |
| A pause, a resumption, or the end of a block of work | A dated entry in [docs/status-report.md](docs/status-report.md): what is done, how it was checked, what is open and who it waits on |

Decisions are never deleted. When one is reversed, add a new entry that supersedes the earlier one and link both.

## 3. Commits and pull requests

- Commits are signed and authored by the human contributor responsible for them. No tool-attribution trailers.
- Commit messages are in English, in the imperative mood, with a short summary line (≤ 72 characters).
- One logical change per pull request. Every pull request needs two approving reviews and green CI.
- Pull requests that change behavior update the documentation and the changelog in the same pull request.

## 4. Documentation

- Documentation is Markdown, plain and direct, written for a reader who has not followed the discussion.
- Assumptions are marked **[A]**, facts verified against external projects are marked **[V]** with the verification date, and open decisions are marked **[O]**.
- External facts (library versions, standards status) carry a source link.

## 5. Security

- No secrets, private keys or personal data in the repository, ever.
- Cryptographic changes require test vectors and a review by someone with a cryptography background.
- Vulnerabilities are handled privately, as described in [SECURITY.md](SECURITY.md).

## 6. Openness

- The repository is public. Design discussions happen in issues, proposals and GitHub Discussions, not in private channels.
- The specification is published before the code it describes.
