---
description: "What Kemloop protects, from whom, and its known limits: metadata, unencrypted local storage, no external audit and other risks."
---

# Kemloop security model

This page says what Kemloop aims to protect, how, and where it falls short today.

{% hint style="warning" %}
**No independent audit has been done.** Everything below describes the design and the project's own tests.
{% endhint %}

## What it protects

| Against | Protection |
|---|---|
| Someone recording your traffic, now or with a future quantum computer | Post-quantum end-to-end encryption |
| A curious or dishonest node | Nodes hold only encrypted pieces. Changed pieces are detected and discarded |
| Someone pretending to be a contact | Every message is tied to an address, and you can [check that address in person](../using-the-app/verify-a-contact.md) |
| Someone who steals the device and has old recorded traffic | Receive keys are deleted after one use |
| Nodes that fail | Spare pieces on other nodes, [with three or more nodes](../how-it-works/message-delivery.md) |

## What it does not protect

* **Metadata.** Nodes can see when something is sent and roughly how much. Before version 0.10.0, they can also see which address sends to which. There is a [plan](https://github.com/kemloop/kemloop/blob/main/docs/proposals/PRP-0003-metadata-privacy.md) to hide more of this step by step. The first step is in version 0.7.0: nodes and contacts outside your own network do not see your IP address. The second is in version 0.10.0: nodes do not store who writes to whom, if both people and a node have that version.
* **A device with malware.** Whoever controls your device sees what you see.
* **An unlocked or lost device.** The app does not yet encrypt keys and history with the system's key store.
* **A false address.** If you add the wrong person, encryption works, but with the wrong person.
* **A lost account without a backup.** From version 0.9.0 the app can [make one](../using-the-app/protect-your-account.md). Without it, nobody can recover your account.
* **Large-scale abuse.** Limits against spam and against someone using up an account's one-time keys are still to come. From version 0.9.0, people can still write to an account that has none left, with a key that is used more than once: the content stays encrypted, with a little less protection if the device is stolen later.

## How the project checks its work

* Official NIST test vectors and comparisons with independent libraries.
* Test vectors for the protocol, verified by separate programs written from the specification.
* Formal models of sending, collecting and expiry, with [stated assumptions](https://github.com/kemloop/kemloop/blob/main/formal/README.md).
* End-to-end tests with several nodes, some of them stopped on purpose.
* Automatic checks of dependencies for known vulnerabilities.

External audits are planned before any network with real money. Reports will be published in the [`audits`](https://github.com/kemloop/kemloop/tree/main/audits) folder.

## More detail

The [threat model](https://github.com/kemloop/kemloop/blob/main/docs/threat-model.md) lists each adversary and defense. Found a problem? [Report it privately](report-a-vulnerability.md).
