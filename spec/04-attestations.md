# 04 — Attestations

Status: **draft v0.1** (2026-12-13). Encoding implemented by `crates/packet`; on-chain handling by `x/attestations` (phase 1).

An **attestation** is a signed record that an event happened: a packet was collected, a packet expired, a release was published. It never contains content, only digests.

## 1. Encoding (`KLAT`, suite `0x0101`)

| Field | Size | Meaning |
|---|---|---|
| prefix | 7 | `"KLAT" ‖ 0x01 ‖ 0x0101` |
| `kind` | 1 | `0x01` collected, `0x02` expired, `0x10` release published |
| `subject` | 32 | `packet_id`, or the release digest |
| `receipt` | 32 | `receipt_digest` of the sender's receipt ([03](03-packets-and-receipts.md)); zeros for releases |
| `signer` | 20 | Signer address; MUST match `signer_key` |
| `signer_key` | 1952 | Signer's ML-DSA-65 public key |
| `time` | 8 | Unix seconds |
| `signature` | 3309 | ML-DSA-65 over all fields above, context `kemloop/attestation/v1` |

A **collected** attestation is signed by the recipient after it rebuilt, checked and opened the packet. On it, mailbox nodes delete the fragments and, from phase 4, `x/mailbox` releases their payment.

## 2. Batching on chain

To keep the chain small (ML-DSA signatures are 3309 bytes), nodes or the recipient's client batch many attestations into a SHA3-256 Merkle tree (leaf = `SHA3-256(attestation)`) and submit only the root plus the batch signature. Anyone holding an attestation can prove its inclusion with a Merkle path.

## Open points

- **[O]** Who may submit a batch (any node, only the signer, an aggregator) and how fees are paid.
- **[O]** Expiry attestations: signed by whom, since the recipient never saw the packet (likely the nodes, with retention proofs).

Resolved in phase 1: the encoding is a fixed layout shared with chapter 03.
