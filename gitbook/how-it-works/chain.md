---
description: "What the Kemloop chain stores (identities, delivery records and, later, payments), what it never stores, and its current status as a prototype."
---

# The Kemloop chain

The chain is a public register shared by many computers, called validators. It is meant for the few facts that everyone must be able to check.

{% hint style="info" %}
**Status: prototype.** It runs only as a [local network](../run-a-node/local-test-chain.md). From version 0.8.0 the app has a [test chain](../using-the-app/test-payments.md) of its own, kept by one computer, with coins that have no value.
{% endhint %}

## What it stores

| Data | Status |
|---|---|
| Identities: address, public key and receive keys | Prototype |
| Delivery records: signed proof that a packet was collected | Prototype |
| Account level and vouches between people | Planned |
| Payments | On the test chain, with coins without value |
| Deposits | Planned |

It **never** stores messages, files, names or phone numbers.

## Public means public

Everything on the chain is visible to anyone and permanent. That is why it only accepts digests and small fixed records. Whether payments should have extra privacy is an [open decision](https://github.com/kemloop/kemloop/blob/main/docs/open-decisions.md).

## Technology

* **Cosmos SDK and CometBFT**, used by many existing chains.
* **Proof of stake**: validators lock tokens and can lose them if they cheat. It needs no mining.
* **ML-DSA-65 signatures** for validators and accounts, so the chain is post-quantum from its first block.

Post-quantum signatures are large, which limits how many transactions fit in a block. Delivery records can be grouped so that one transaction covers many.

## Learn more

The [chain README](https://github.com/kemloop/kemloop/blob/main/chain/README.md) and the [decision to use Cosmos SDK](https://github.com/kemloop/kemloop/blob/main/docs/adr/0001-chain-cosmos-sdk.md).
