# 00 — Conventions and registries

Status: **v0.1** (2026-12-14). See [README](README.md#versions-and-status) for what the status means.

## Notation

- `||` is byte concatenation. `0x..` is hexadecimal. Lengths are in bytes.
- Integers are unsigned and **big-endian** unless stated otherwise.
- `SHA3-256(x)` is FIPS 202. `HKDF-SHA256` is RFC 5869 with SHA-256 (FIPS 180-4).
- The key words MUST, MUST NOT, SHOULD and MAY are used as in RFC 2119.

## Common prefix

Every self-describing binary object starts with a 7-byte prefix:

| Offset | Length | Field |
|---|---|---|
| 0 | 4 | Magic: identifies the object type (registry below) |
| 4 | 1 | Format version of that object type |
| 5 | 2 | Algorithm suite (registry below) |

A reader MUST reject an object whose magic it does not expect, and MUST report (not guess) an unknown version or suite. This is what lets algorithms be replaced later without a flag day ("crypto agility", ADR 0003).

## Magic registry

| Magic (ASCII) | Object | Chapter |
|---|---|---|
| `KLPE` | Envelope (content encrypted to one recipient) | [02](02-envelope.md) |
| `KLPK` | Encryption public key | [02](02-envelope.md) |
| `KLSK` | Encryption secret key (local storage only, never sent) | [02](02-envelope.md) |
| `KLVK` | Identity (signature) public key | [01](01-identities-and-addresses.md) |
| `KLIK` | Identity (signature) secret key (local storage only, never sent) | [01](01-identities-and-addresses.md) |
| `KLFR` | Packet fragment | [03](03-packets-and-receipts.md) |
| `KLRC` | Delivery receipt | [03](03-packets-and-receipts.md) |
| `KLAT` | Attestation | [04](04-attestations.md) |
| `KLDC` | Device certificate (a device key signed by the account's identity key) | [01](01-identities-and-addresses.md) §6 |
| `KLBK` | Passphrase backup of an identity key | [09](09-recovery.md) |
| `KLSH` | Threshold share of an identity key | [09](09-recovery.md) |
| `KLPR` | One-time key published by a device (a receive key or an MLS key package) | [05](05-mailbox-protocol.md) §7.2 |
| `KLIQ` | Signed inbox query of a device | [05](05-mailbox-protocol.md) §7.3 |
| `KLCM` | Conversation frame (an MLS message: key package, welcome, group message or acknowledgements) | [06](06-conversations.md) |
| `KLSR` | Sealed receipt | [05](05-mailbox-protocol.md) §12.2 |
| `KLSN` | Sealed notice | [05](05-mailbox-protocol.md) §12.2 |
| `KLSQ` | Query of sealed inboxes | [05](05-mailbox-protocol.md) §12.4 |
| `KLSC` | Claim: deletes a sealed packet | [05](05-mailbox-protocol.md) §12.4 |
| `KLHI` | Hello: a device says that it reads its sealed inbox | [05](05-mailbox-protocol.md) §12.5 |
| `KLAK` | Acknowledgements of messages, the content of a `KLCM` frame of kind 4 | [06](06-conversations.md) §3.1 |

## Algorithm suite registry

| Id | Algorithms | Status |
|---|---|---|
| `0x0000` | Reserved, never valid | — |
| `0x0001` | ML-KEM-768 + HKDF-SHA256 + AES-256-GCM, single-shot | Stable, implemented |
| `0x0002` | ML-KEM-768 + HKDF-SHA256 + AES-256-GCM, chunked streaming (large files) | Reserved, not specified |
| `0x0003` | HKDF-SHA256 + AES-256-GCM under a shared secret | v0.1, implemented ([02](02-envelope.md) §8) |
| `0x0101` | ML-DSA-65 signatures (FIPS 204), pure mode | Stable, implemented |
| `0x0201` | SLH-DSA-SHA2-128s signatures (FIPS 205), long-lived (releases, genesis) | Reserved, phase 1 [O] parameter set |
| `0x0301` | Reed-Solomon over GF(2^16) (Leopard, systematic) + BLAKE3 Merkle tree over 1 KiB blocks | v0.1, implemented |
| `0x0401` | MLS cipher suite `MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65` (draft-ietf-mls-pq-ciphersuites, OpenMLS code point `0x0021`) | Draft suite, specified in [06](06-conversations.md) v0.1 |
| `0x0501` | Argon2id (RFC 9106) + AES-256-GCM, passphrase backups | v0.1, specified in [09](09-recovery.md) |
| `0x0502` | Shamir's secret sharing over GF(2^8) | v0.1, specified in [09](09-recovery.md) |
| `0x0601` | Sealed delivery: HKDF-SHA256 + SHA3-256 commitments | v0.1, specified in [05](05-mailbox-protocol.md) §12 |

Identifiers are never reused for different algorithms. New entries are added through a PRP.

## Digests

Per ADR 0005: SHA3-256 for every digest that appears in the protocol or on the chain (addresses, receipts, attestations, fingerprints). BLAKE3 only inside fragment Merkle trees and proofs of retention. Exception: account addresses use SHA-256 because the chain defines them (ADR 0007).
