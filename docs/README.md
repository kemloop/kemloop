# Project documents

What each document is for, and whether it describes today, a plan or the past. Guides for people who use the app or run a node are on the [documentation site](https://kemloop.gitbook.io/kemloop-docs/) (source: [`gitbook/`](../gitbook/README.md)).

## Where things stand

| Question | Document |
|---|---|
| What can people use today? | [Project status](../gitbook/get-started/project-status.md): works today, built but not released, planned |
| What still has to be tried on real devices? | [Help test Kemloop](../gitbook/project/help-test.md): each test with its steps and last result |
| What is done, and what comes next? | [milestones.md](milestones.md), by phase |
| What happened, and how was it checked? | [status-report.md](status-report.md), newest first |
| What changed in each version? | [CHANGELOG.md](../CHANGELOG.md) |

When two documents disagree about the present, the one in this table is right, and the other needs a correction.

## Current: how it works and which rules apply

| Document | Contents |
|---|---|
| [spec/](../spec/) | Protocol specification and test vectors |
| [architecture.md](architecture.md) | What anyone can verify, and how |
| [threat-model.md](threat-model.md) | What is protected, from whom and how |
| [glossary.md](glossary.md) | Terms |
| [reproducible-builds.md](reproducible-builds.md) | How to rebuild a binary and compare it |
| [repository-settings.md](repository-settings.md) | GitHub settings that enforce the rules |
| [brand.md](brand.md) | Logo, colors, typography, icons and voice |
| [website-plan.md](website-plan.md) | kemloop.com: how it is built and what it still lacks |
| [documentation-site.md](documentation-site.md) | How the documentation site is written and published |
| [local-test.md](local-test.md) | Several nodes on one computer, to watch what they do |
| [GUIDELINES.md](../GUIDELINES.md), [CONTRIBUTING.md](../CONTRIBUTING.md) | Rules of the project, and how to send a change |

## Plans: not built, or only in part

| Document | Contents |
|---|---|
| [PLAN.md](../PLAN.md) | The whole plan: technology, architecture, phases and risks |
| [open-decisions.md](open-decisions.md) | What still has to be decided, and in which phase |
| [proposals/](proposals/) | Proposals (PRP): [encrypted vault](proposals/PRP-0001-encrypted-vault.md), [mini node](proposals/PRP-0002-mini-node.md), [metadata privacy](proposals/PRP-0003-metadata-privacy.md) (its first two steps are built), [rewards that follow the need](proposals/PRP-0004-adaptive-rewards.md) |
| [deployment-and-gaps.md](deployment-and-gaps.md) | What is missing for a complete, scalable and secure network, and what it costs |
| [android-release-plan.md](android-release-plan.md) | Direct APK (in use, §7), Google Play and F-Droid (pending) |
| [chain-deployment.md](chain-deployment.md) | Runbook of the chain. Only the local network has been run |
| [infrastructure.md](infrastructure.md) | Every node and service of a full network. The project rents no servers today |
| [business-model.md](business-model.md) | What stays free and what could be paid |

## Records: why and when

| Document | Contents |
|---|---|
| [decision-log.md](decision-log.md) | Every project decision, with its date. A later entry replaces an earlier one |
| [adr/](adr/README.md) | Technical decisions with their alternatives |
| [phase1-gate.md](phase1-gate.md) | How the gate of phase 1 was passed; its script still runs in CI |

## Keep it in order

- Each fact has one home. Other documents link to it instead of repeating it.
- Say whether something works today, is built but not released, or is planned.
- When a version is released, move its features to "Works today" in the project status and add its tests to the test page.
- Add new documents to this page.
