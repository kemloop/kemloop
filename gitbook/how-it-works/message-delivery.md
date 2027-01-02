---
description: "How Kemloop delivers messages to people who are offline: encrypted pieces on several nodes, inboxes that change every day and deletion after 72 hours."
---

# How Kemloop delivers messages

Phones are often offline, so a message needs somewhere to wait. Kemloop uses many independent nodes instead of one company's server.

## Step by step

```mermaid
sequenceDiagram
    participant A as Alice's device
    participant N as Mailbox nodes
    participant B as Bob's device
    B->>N: Leaves keys in advance
    A->>N: Takes one, only to start the chat
    A->>A: Encrypts and splits the message
    A->>N: Stores the pieces
    A->>N: Leaves a notice in the chat's inbox of the day
    B->>N: Reads that inbox
    B->>N: Collects the pieces
    B->>N: Confirms the collection
    N->>N: Deletes the pieces
```

1. **Keys in advance.** When Bob's app connects, it leaves one-time public keys on three nodes chosen from his address. Alice can find them knowing only that address, and she needs one only to start the chat. Two more keys, which are used more than once, stand in when those run out.
2. **Encryption.** Alice's app encrypts a separate packet for each of Bob's devices.
3. **Fragments.** Each packet is split with a Reed-Solomon code, which adds spare pieces. Only some of them are needed to rebuild the packet.
4. **Storage.** The pieces are spread over different nodes, so the packet survives if some fail.
5. **Inbox.** A notice says that something is waiting. It goes to an inbox that only the people in the chat can recognise and that changes every day. It names nobody.
6. **Collection.** Bob's app verifies every piece, rebuilds the packet, decrypts it and confirms the collection with a secret that only the people in the chat can compute.

## What the nodes learn

The first message to someone goes to an inbox of their account, because there is no shared secret yet. Nodes learn that the account got something, not from whom. From then on, they only see pieces and inboxes without names.

This needs version 0.10.0 on both sides and on a node. With an earlier one, the app leaves a receipt signed by the sender in the recipient's inbox, and the nodes that hold it learn who wrote to whom. What remains visible is in [Privacy](../security/privacy.md#on-the-mailbox-nodes).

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
