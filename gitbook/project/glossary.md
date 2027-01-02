---
description: "Short definitions of the terms used in Kemloop: address, mailbox node, receipt, ML-KEM, ML-DSA, MLS, post-quantum, fingerprint and more."
---

# Kemloop glossary

| Term | Meaning |
|---|---|
| **Address** | The name of an account in the network. It starts with `kem1` and is derived from the account's public key |
| **Attestation** | A signed record that something happened, such as the collection of a packet. It has no content |
| **Chain** | A public register kept by many computers |
| **End-to-end encryption** | Only the sender and the recipient can read the content |
| **Envelope** | Content encrypted for one recipient |
| **Fingerprint** | A short digest of a public key, used to compare it. The app calls it the security code |
| **Fragment** | One piece of an encrypted packet, stored on a node |
| **Harvest now, decrypt later** | Recording encrypted traffic today to decrypt it with a future quantum computer |
| **Identity key** | The secret key that is your account |
| **Inbox** | The list of notices that tells your devices what is waiting. From version 0.10.0, each chat has its own, and it changes every day |
| **Key package** | A one-time file that lets others add a device to a conversation |
| **Mailbox node** | A computer that holds encrypted fragments until they are collected or expire |
| **Metadata** | Data about a message that is not its content: who, when and how much |
| **ML-DSA-65** | Post-quantum signature algorithm, NIST FIPS 204 |
| **ML-KEM-768** | Post-quantum algorithm to agree on a key, NIST FIPS 203 |
| **MLS** | Messaging Layer Security, the standard for encrypted chats, RFC 9420 |
| **Packet** | An encrypted envelope sent to one device |
| **Post-quantum** | Designed to resist attacks by quantum computers |
| **Receipt** | The sender's statement of what was sent, without content. In app chats, from version 0.10.0, it names nobody |
| **Receive key** | A public key used once to encrypt something for you |
| **Reed-Solomon** | A code that adds spare pieces, so that data can be rebuilt if some are lost |
| **Roots** | The planned reputation system, computed on each person's device |
| **SLH-DSA** | Post-quantum signature based on hashes, NIST FIPS 205, planned for signing releases |
| **Validator** | A computer that proposes and confirms blocks on the chain |
| **Vouch** | A planned signature by one person confirming, face to face, another's identity |
