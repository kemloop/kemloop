---
description: "How Kemloop identities work: ML-DSA-65 keys, kem1 addresses, one-time receive keys, device certificates and security codes."
---

# Kemloop identities and addresses

An identity is a pair of ML-DSA-65 keys created on your device. The secret one signs what you do. The public one lets others check it.

## The address

An address is a short name for the public key:

```text
address = first 20 bytes of SHA-256(public key), written as kem1…
```

Because it is derived from the key, nobody can assign you a different one or take yours. The `kem1…` text includes a checksum that catches typing mistakes. The same address is valid on the [chain](chain.md).

## The keys of an account

| Key | Algorithm | Used for | Lifetime |
|---|---|---|---|
| Identity key | ML-DSA-65 | Signing, and approving devices | Long |
| Device key | ML-DSA-65 | Signing on a linked device | While the device is linked |
| Receive key | ML-KEM-768 | Receiving **one** packet | Deleted after use |

Receive keys are used once. If someone steals your device tomorrow, they cannot open packets recorded yesterday, because those keys no longer exist. Messages saved on the device are a separate matter: they can be read from it.

## Linked devices

A linked device has its own key and a certificate signed by the identity key. Others see one account, and a lost device can be removed alone. The feature works in the [command-line tool](../command-line/link-devices.md).

## The security code

The security code, or fingerprint, is the SHA3-256 digest of the public key. Two people can compare it to be sure they have the right keys. In the app, [compare addresses in person](../using-the-app/verify-a-contact.md).

## Specification

[Chapter 01: Identities and addresses](https://github.com/kemloop/kemloop/blob/main/spec/01-identities-and-addresses.md).
