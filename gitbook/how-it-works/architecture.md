---
description: "Kemloop architecture: the client that encrypts, the mailbox nodes that hold encrypted pieces for 72 hours, and the chain that stores no content."
---

# Kemloop architecture

Kemloop has three parts with separate jobs. No part has to be trusted with your content except your own device.

```mermaid
flowchart TB
    C["Client<br/>app or command line<br/>keys, encryption, chats"]
    M["Mailbox nodes<br/>encrypted pieces, up to 72 h"]
    H["Chain<br/>identities, delivery records,<br/>later payments"]
    C <-->|encrypted pieces| M
    C -.->|planned| H
    M -.->|planned: storage proofs| H
```

| Part | What it does | Who runs it | Sees your content? | Status |
|---|---|---|---|---|
| **Client** | Creates keys, encrypts, sends, collects | You | Yes, it is yours | Test version |
| **Mailbox nodes** | Hold encrypted pieces until collected | Anyone | No | Prototype |
| **Chain** | Registers identities and delivery records | Validators | No, never receives it | Local prototype |

## Why messages are not on the chain

A chain keeps everything forever and copies it to every participant. Messages need the opposite: to be delivered and forgotten. So content travels through mailboxes that delete it, and the chain is reserved for small facts that must be public, such as which key belongs to an address.

## The life of a message

1. The client encrypts the message for each of the recipient's devices.
2. It splits the encrypted packet into pieces, adding spare ones, and stores them on different nodes.
3. It leaves a notice, without names, in an inbox that only the people in the chat can recognise.
4. The recipient's client reads that inbox, collects enough pieces and rebuilds the packet.
5. It decrypts the message and confirms the collection, and the nodes delete the pieces.

Details in [Message delivery](message-delivery.md).

## Built from existing components

| Need | Component |
|---|---|
| Interface | Flutter, with a shared Rust core |
| Conversations | OpenMLS |
| Networking | libp2p over QUIC |
| Node storage | redb |
| Chain | Cosmos SDK and CometBFT |

The project prefers existing open-source components over writing its own. The reasons for each choice are in the [architecture decision records](https://github.com/kemloop/kemloop/blob/main/docs/adr/README.md).

## Checking instead of trusting

The goal is that nobody has to take the maintainers' word. The code, specification and decisions are public, and command-line and chain builds can be [reproduced byte by byte](../security/verify-downloads.md). The [architecture document](https://github.com/kemloop/kemloop/blob/main/docs/architecture.md) covers the full plan, including signed releases and public audits.
