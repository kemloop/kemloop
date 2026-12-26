---
description: "Index of the public Kemloop protocol specification: chapters, their status, and test vectors for building a compatible client or node."
---

# Kemloop protocol specification

The protocol is documented so that anyone can write a compatible client or node. The specification lives in the repository, next to the code that follows it.

## Chapters

| Chapter | Contents | Status |
|---|---|---|
| [00](https://github.com/kemloop/kemloop/blob/main/spec/00-conventions.md) | Conventions and registries | v0.1 |
| [01](https://github.com/kemloop/kemloop/blob/main/spec/01-identities-and-addresses.md) | Identities and addresses | v0.1 |
| [02](https://github.com/kemloop/kemloop/blob/main/spec/02-envelope.md) | Envelope: file encryption | Stable v1 |
| [03](https://github.com/kemloop/kemloop/blob/main/spec/03-packets-and-receipts.md) | Packets, fragments and receipts | v0.1 |
| [04](https://github.com/kemloop/kemloop/blob/main/spec/04-attestations.md) | Attestations: delivery records | v0.1 |
| [05](https://github.com/kemloop/kemloop/blob/main/spec/05-mailbox-protocol.md) | Mailbox protocol | v0.1 |
| [06](https://github.com/kemloop/kemloop/blob/main/spec/06-conversations.md) | Conversations | v0.2 |
| 07 | Chain transactions | Not started |
| 08 | Anti-spam and Roots | Not started |
| [09](https://github.com/kemloop/kemloop/blob/main/spec/09-recovery.md) | Recovery | v0.1 |

A **v0.x** chapter is complete enough to build a compatible implementation, but may still change. A **stable** chapter changes only through a proposal and a new version, and existing data stays readable.

## Test vectors

The [`spec/test-vectors`](https://github.com/kemloop/kemloop/tree/main/spec/test-vectors) folder has example data for every format. Use it to check your implementation. The [specification README](https://github.com/kemloop/kemloop/blob/main/spec/README.md) explains each file.

## Propose a change

Open an [issue](https://github.com/kemloop/kemloop/issues/new/choose) first. Changes to the protocol are written as proposals in [`docs/proposals`](https://github.com/kemloop/kemloop/tree/main/docs/proposals).
