---
description: "Kemloop is an open-source, decentralized messenger with post-quantum end-to-end encryption. Learn what it does, how to use it and how it works."
---

# Kemloop: open-source post-quantum messaging

Kemloop is an open network for private messages, files and, later, payments between people. Everything is encrypted on your device with [post-quantum cryptography](how-it-works/post-quantum-cryptography.md), designed to resist both today's computers and future quantum ones. No company owns the network, and you need no phone number or email to join.

{% hint style="warning" %}
**Kemloop is a test version.** It has not been independently audited, its network runs on volunteers' computers without any guarantee, and its [payments](using-the-app/test-payments.md) are a trial with coins that have no value. Do not use it for anything important. See [what works today](get-started/project-status.md).
{% endhint %}

## Start here

| I want to… | Go to |
|---|---|
| Install the app on Android or Windows | [Download and install](get-started/install-kemloop.md) |
| Send a first message | [Quickstart](get-started/quickstart.md) |
| Know what works and what does not | [Project status](get-started/project-status.md) |
| Turn my computer into a node | [Turn on your node](run-a-node/turn-on-my-node.md) |
| Understand the design | [Architecture](how-it-works/architecture.md) |
| Know what is protected, and what is not | [Security model](security/security-model.md) |
| Help build it | [Contribute](project/contribute.md) |

## What makes it different

* **Post-quantum encryption.** Messages and files use ML-KEM-768 and signatures use ML-DSA-65, both NIST standards. Someone who records your traffic today should not be able to read it later with a quantum computer.
* **No account server.** Your account is a key created on your device. Nobody can hand it over, because nobody else has it.
* **Mailboxes that forget.** When the other person is offline, encrypted pieces of the message wait on several nodes. They are deleted when the message is collected, or after 72 hours.
* **Open to inspection.** The code is under the Apache-2.0 license, and the protocol is a public specification with test vectors.

## How it works in one minute

```mermaid
flowchart LR
    A["Your device<br/>encrypts"] -->|encrypted pieces| N["Mailbox nodes<br/>hold them up to 72 h"]
    N -->|encrypted pieces| B["Their device<br/>decrypts"]
```

1. Your app encrypts the message for the other person's devices.
2. It cuts the result into pieces and spreads them over the available mailbox nodes.
3. The other person's app collects enough pieces, rebuilds the message and decrypts it.
4. The nodes delete their pieces.

Nodes never have the keys to read what they hold. Read more in [Message delivery](how-it-works/message-delivery.md).

## Source code

Kemloop is developed in the open at [github.com/kemloop/kemloop](https://github.com/kemloop/kemloop). Questions and ideas are welcome in [GitHub Discussions](https://github.com/kemloop/kemloop/discussions).
