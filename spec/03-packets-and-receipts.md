# 03 — Packets, fragments and receipts

Status: **draft v0.1** (2026-12-13). Open for discussion; implemented in phase 1 by `crates/packet`.

## 1. Packet

A **packet** is one envelope ([02](02-envelope.md)) addressed to one recipient, plus routing metadata that nodes need. Nodes only ever see the encrypted envelope.

```text
packet_id = SHA3-256(envelope)
```

## 2. Fragments

The envelope is split with a systematic Reed-Solomon erasure code into `n` fragments, any `k` of which rebuild it. Proposed default: `k = 10, n = 16` **[A]**, so up to 6 nodes may fail.

| Field | Size | Meaning |
|---|---|---|
| `packet_id` | 32 | Digest of the whole envelope |
| `index` | 2 | 0 … n−1 |
| `k`, `n` | 1 + 1 | Code parameters |
| `data` | variable | Fragment bytes, all fragments padded to the same length |

Fragment leaves are hashed with BLAKE3 into a Merkle tree (ADR 0005). Its root, `fragment_root`, lets a node prove it holds fragment `i` without sending the whole packet. Proof-of-retention challenges are specified in chapter 05.

## 3. Receipt (`KLRC`, reserved)

The **receipt** is the sender's signed statement of what was sent, to whom, and what it costs. It is what the chain sees; it contains no content.

```text
receipt = {
  prefix           "KLRC" || version 0x01 || suite 0x0101 (ML-DSA-65)
  sender           address
  recipient        address
  receive_key      SHA3-256 fingerprint of the receive key used
  packet_id        32 bytes
  fragment_root    32 bytes
  size             u64, envelope length
  k, n             u8, u8
  created_at       u64, Unix seconds
  expires_at       u64, created_at + 72 h by default
  payment          amount locked for the nodes (format in chapter 07)
  signature        ML-DSA-65 by the sender over everything above
}
```

The recipient checks, after rebuilding the envelope, that `SHA3-256(envelope) = packet_id` before opening it.

## Open points

- **[O]** Exact binary encoding (fixed layout as in chapter 02, or a canonical serialization shared with the chain).
- **[O]** Whether `recipient` appears in clear on the chain, or only a commitment to it (metadata privacy, see threat model).
- **[A]** k/n and fragment size limits, to be set with the phase 1 simulation.
