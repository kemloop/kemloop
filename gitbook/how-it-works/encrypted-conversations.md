---
description: "Kemloop chats use MLS (RFC 9420) with a post-quantum cipher suite. Learn how members, devices, groups and changes of keys work."
---

# Encrypted conversations with MLS

Kemloop does not invent its own chat encryption. It uses **Messaging Layer Security (MLS)**, an open standard published as [RFC 9420](https://www.rfc-editor.org/rfc/rfc9420), through the OpenMLS library and with post-quantum algorithms.

## What MLS provides

* **End-to-end encryption** for two people or a group.
* **Signed messages**, so each one is tied to its author.
* **New keys when members change.** Someone who is removed cannot read later messages, and someone who joins cannot read earlier ones.

A chat between two people is a group of two.

## Each device is a member

A person with two devices appears as two members of the group, shown as one account. This allows removing a lost phone without removing its owner. When a contact's devices change, the app shows a notice, because a new device can also be a sign of an intruder.

## Who is behind a member

Kemloop accepts a member only if its key matches its `kem1…` address, or if it has a certificate signed by that account. This stops someone from joining under another person's address. Whether the address belongs to the person you have in mind is for you to [check in person](../using-the-app/verify-a-contact.md).

## Two layers of encryption

An MLS message travels inside a second encrypted envelope, the [mailbox packet](message-delivery.md). Nodes cannot see the conversation, the group size or whether a packet is a message or a membership change.

## Cipher suite

`MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65`, from an [IETF draft](https://datatracker.ietf.org/doc/draft-ietf-mls-pq-ciphersuites/). Its final identifier is not assigned yet, so the format may change before a stable release.

## Cost of post-quantum signatures

A short message takes about 3.4 KB, mostly because of its signature. In a group, one packet is sent for each device of each other member.

## Specification

[Chapter 06: Conversations](https://github.com/kemloop/kemloop/blob/main/spec/06-conversations.md).
