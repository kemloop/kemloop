---
description: "How Kemloop delivers messages to people who are offline: one-time keys, encrypted fragments, mailbox nodes, inboxes and deletion after 72 hours."
---

# How Kemloop delivers messages

Phones are often offline, so a message needs somewhere to wait. Kemloop uses many independent nodes instead of one company's server.

## Step by step

```mermaid
sequenceDiagram
    participant A as Alice's device
    participant N as Mailbox nodes
    participant B as Bob's device
    B->>N: Leaves one-time keys
    A->>N: Takes one of Bob's keys
    A->>A: Encrypts and splits the message
    A->>N: Stores the pieces
    A->>N: Leaves a receipt in Bob's inbox
    B->>N: Reads the inbox
    B->>N: Collects the pieces
    B->>N: Confirms the collection
    N->>N: Deletes the pieces
```

1. **Keys in advance.** When Bob's app connects, it leaves one-time public keys on three nodes chosen from his address. Alice can find them knowing only that address.
2. **Encryption.** Alice's app encrypts a separate packet for each of Bob's devices.
3. **Fragments.** Each packet is split with a Reed-Solomon code, which adds spare pieces. Only some of them are needed to rebuild the packet.
4. **Storage.** The pieces are spread over different nodes, so the packet survives if some fail.
5. **Inbox.** A signed receipt tells Bob's devices that something is waiting. Only his devices can list his inbox.
6. **Collection.** Bob's app verifies every piece, rebuilds the packet, decrypts it and signs a confirmation.

## How many nodes can fail

| Nodes in the network | Pieces needed / total | Nodes that can fail |
|---|---|---|
| 1 | 10 / 16 | 0 |
| 5 | 12 / 20 | 2 |
| 16 or more | 10 / 16 | 6 |

## When data is deleted

Nodes delete the pieces when the recipient confirms collection, or at 72 hours at most. A node that was offline during the collection deletes them at expiry. A dishonest node could keep a copy, which is why protection comes from **encryption**, not from deletion.

## Proof of storage

Anyone with the receipt can ask a node for a random block of a piece, with a mathematical proof that it belongs to the packet. A node that discarded the data cannot answer. This will be the basis for [paying nodes](../project/payments.md).

## Specification

[Chapter 03: Packets and receipts](https://github.com/kemloop/kemloop/blob/main/spec/03-packets-and-receipts.md) and [chapter 05: Mailbox protocol](https://github.com/kemloop/kemloop/blob/main/spec/05-mailbox-protocol.md).
