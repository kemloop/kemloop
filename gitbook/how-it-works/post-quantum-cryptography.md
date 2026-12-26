---
description: "Which post-quantum algorithms Kemloop uses (ML-KEM-768, ML-DSA-65, AES-256-GCM), why it uses them, and where classical cryptography remains."
---

# Post-quantum cryptography in Kemloop

Post-quantum cryptography is encryption that runs on ordinary computers and is designed to resist attacks by quantum ones. Kemloop uses the algorithms standardized by NIST, the United States standards institute.

## Why it matters now

Much of today's public-key encryption could be broken by a large enough quantum computer. None is known to exist yet, but an attacker can **record encrypted traffic now and decrypt it later**. Private messages may need to stay private for decades, so the protection has to come first.

## Algorithms

| Job | Algorithm | Standard |
|---|---|---|
| Agree on a key with the recipient | ML-KEM-768 | FIPS 203 |
| Sign and verify | ML-DSA-65 | FIPS 204 |
| Encrypt the content | AES-256-GCM | NIST SP 800-38D |
| Derive keys in the envelope | HKDF-SHA256 | RFC 5869 |
| Digests in the protocol | SHA3-256 | FIPS 202 |
| Digests of fragments | BLAKE3 | — |
| Protect passphrase backups | Argon2id | RFC 9106 |
| Sign releases (planned) | SLH-DSA | FIPS 205 |

Chats use MLS with a suite built on ML-KEM-768, AES-256-GCM, SHA-384 and ML-DSA-65. See [Encrypted conversations](encrypted-conversations.md).

## Where classical cryptography remains

* **Connections to nodes** combine a classical and a post-quantum key exchange (X25519MLKEM768), so breaking only one is not enough.
* **Node identities** use Ed25519, a classical algorithm. An attacker who forged one could disrupt service, but could not read messages, because the content carries its own protection.

## Ready to change algorithms

Every encrypted object states its format version and algorithm suite. If a weakness appears, a new suite can be added while old data stays readable.

## How it is tested

The implementations are checked against official NIST vectors and other independent libraries on every change. This finds many errors but does not replace an audit, and **none has been done yet**.
