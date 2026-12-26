---
description: "Contribute to Kemloop, an open-source post-quantum messenger: test the app, report bugs, improve docs, review the design or write code."
---

# Contribute to Kemloop

Kemloop is developed in public, and you do not need to be a programmer to help.

## Ways to help

| If you… | You can |
|---|---|
| Use Android or Windows | Try the app and [report what fails](https://github.com/kemloop/kemloop/issues/new/choose) |
| Write well | Improve this documentation |
| Know cryptography or security | Review the [specification](../how-it-works/protocol-specification.md) and the [threat model](https://github.com/kemloop/kemloop/blob/main/docs/threat-model.md) |
| Program in Rust, Go or Flutter | Take an [open issue](https://github.com/kemloop/kemloop/issues) |
| Have an idea | Start a [discussion](https://github.com/kemloop/kemloop/discussions) |

## Send a change

1. For anything large, open an issue first to agree on the approach.
2. Fork the repository and make one logical change. See [Development setup](development-setup.md).
3. Update the documentation, `CHANGELOG.md` and, if you made a decision, `docs/decision-log.md`.
4. Open a pull request and fill in its template. The automatic checks must pass.

The rules are in [CONTRIBUTING.md](https://github.com/kemloop/kemloop/blob/main/CONTRIBUTING.md) and [GUIDELINES.md](https://github.com/kemloop/kemloop/blob/main/GUIDELINES.md). In short: everything is in English, commits are signed, and no secrets or personal data go in the repository.

## Improve this documentation

These pages are Markdown files in the [`gitbook`](https://github.com/kemloop/kemloop/tree/main/gitbook) folder. Edit them there and open a pull request; a maintainer updates the site after it is merged.

When you write:

* say what works today and mark clearly what is planned;
* give each page one topic, a clear title and a `description`;
* add new pages to `gitbook/SUMMARY.md`;
* link to other pages with relative links, and to the rest of the repository with full GitHub links.

## Conduct and license

Everyone follows the [Code of Conduct](https://github.com/kemloop/kemloop/blob/main/CODE_OF_CONDUCT.md). Contributions are licensed under [Apache-2.0](https://github.com/kemloop/kemloop/blob/main/LICENSE).
