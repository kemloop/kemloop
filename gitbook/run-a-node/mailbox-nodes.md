---
description: "What a Kemloop mailbox node is, what the operator can and cannot see, how it handles encrypted data, and what running one requires today."
---

# What a Kemloop mailbox node does

A mailbox node is a computer that holds encrypted pieces of messages and files until the recipient collects them. Together, the nodes replace the central server of other messengers. Anyone can run one.

## What a node does

* **Stores** encrypted pieces for up to 72 hours.
* **Serves** them to the recipient.
* **Proves**, when asked, that it still holds a piece.
* **Deletes** the pieces when the recipient confirms collection, or when they expire.
* **Keeps the one-time keys** that let people write to someone who is offline, and an inbox of receipts for each account.

## What the operator can see

| Can see | Cannot see |
|---|---|
| Encrypted pieces and their size | The content of messages and files |
| Which address a packet is for, and when | Names, phone numbers or emails |
| The address that signed the packet's receipt as sender | Whether the packet is a message, a file or a group update |
| The IP addresses of the devices on the same local network | The secret keys of any account |

More in [Privacy: what is stored where](../security/privacy.md).

## How many nodes are needed

One node is enough to chat. With more nodes, the network can lose some without losing messages:

| Nodes in the network | Nodes that can fail |
|---|---|
| 1 | 0 |
| 3 | 1 |
| 5 | 2 |
| 16 or more | 6 |

## Is there a reward?

Not today. The plan is that nodes earn for storage they can prove, once [payments](../project/payments.md) exist. Until then, running a node is voluntary.

## Next step

* On Windows: [turn on the node in the app](turn-on-my-node.md), with one button.
* On Linux or macOS, or for several nodes: [run a mailbox node from source](run-a-mailbox-node.md).
