# 03 — Packets, fragments and receipts

Status: **v0.1** (2026-12-14). Implemented by `crates/packet`; test vectors in [`test-vectors/kemloop/packet-v1.json`](test-vectors/kemloop/packet-v1.json), checked by `crates/packet` and independently by `tools/check_packet.py`.

## 1. Packet

A **packet** is one envelope ([02](02-envelope.md)) addressed to one recipient. Mailbox nodes only ever see the encrypted envelope, cut into fragments.

```text
packet_id = SHA3-256(envelope)
```

Single-shot packets are limited to 64 MiB (`MAX_ENVELOPE_LEN`). Larger files will use the streaming envelope (suite `0x0002`, not yet specified).

## 2. Fragments (suite `0x0301`)

The envelope is split with a systematic Reed-Solomon erasure code over GF(2^16) (the Leopard algorithm, as implemented by `reed-solomon-simd`) into `n` fragments, any `k` of which rebuild it. Default `k = 10, n = 16` **[A]**, so up to 6 fragments may be lost.

1. `shard_len = roundup(max(ceil(envelope_len / k), 1), 1024)`: every fragment is a whole number of 1 KiB **blocks**.
2. The envelope is zero-padded to `k × shard_len` bytes and cut into `k` original shards (fragments `0 … k−1`).
3. `n − k` recovery shards are computed (fragments `k … n−1`).

Conditions: `1 ≤ k < n ≤ 255`, `1 ≤ envelope_len ≤ 64 MiB`.

### Merkle trees (BLAKE3, ADR 0005)

```text
leaf(block)  = BLAKE3(0x00 || block)
node(l, r)   = BLAKE3(0x01 || l || r)
```

A level with an odd number of nodes carries its last node up unchanged. The prefixes keep leaves and inner nodes apart (as in RFC 6962).

- `fragment_digest(i)` = Merkle root over the blocks of fragment `i`.
- `fragment_root` = Merkle root over `fragment_digest(0) … fragment_digest(n−1)`.

A node holding fragment `i` can show it belongs to the packet with one short path, and can answer retention challenges about any single block (chapter 05).

### Fragment encoding (`KLFR`)

| Field | Size | Meaning |
|---|---|---|
| prefix | 7 | `"KLFR" ‖ 0x01 ‖ 0x0301` |
| `packet_id` | 32 | Digest of the whole envelope |
| `index` | 2 | 0 … n−1 |
| `k`, `n` | 1 + 1 | Code parameters |
| `envelope_len` | 8 | Length before padding |
| `proof_len` | 1 | Number of hashes in the path |
| `proof` | 32 × proof_len | Merkle path from `fragment_digest(index)` to `fragment_root`, bottom-up; levels where the node has no sibling are skipped |
| `data_len` | 4 | Must equal `shard_len` |
| `data` | data_len | Shard bytes |

A node accepts a fragment only if it verifies against the `fragment_root` of a valid receipt. The recipient rebuilds the envelope from any `k` verified fragments and checks `SHA3-256(envelope) = packet_id` before opening it.

## 3. Receipt (`KLRC`, suite `0x0101`)

Devices that support sealed delivery use the receipt of [05 §12](05-mailbox-protocol.md#12-sealed-delivery) instead, which names nobody.

The **receipt** is the sender's signed statement of what was sent, to whom, and what it pays. It contains no content. It carries the sender's public key so anyone can verify it without the chain.

| Field | Size | Meaning |
|---|---|---|
| prefix | 7 | `"KLRC" ‖ 0x01 ‖ 0x0101` |
| `sender` | 20 | Sender address ([01](01-identities-and-addresses.md)); MUST match `sender_key` |
| `sender_key` | 1952 | Sender's ML-DSA-65 public key |
| `recipient` | 20 | Recipient address |
| `receive_key` | 32 | SHA3-256 fingerprint of the receive key used for the envelope |
| `packet_id` | 32 | `SHA3-256(envelope)` |
| `fragment_root` | 32 | §2 |
| `envelope_len` | 8 | Bytes |
| `k`, `n` | 1 + 1 | Code parameters |
| `created_at` | 8 | Unix seconds |
| `expires_at` | 8 | Unix seconds; default `created_at + 72 h`; MUST be later than `created_at` |
| `payment` | 8 | Amount locked for the nodes, smallest token unit (0 until phase 4) |
| `signature` | 3309 | ML-DSA-65 over all fields above, context `kemloop/receipt/v1` |

Total: 5419 bytes. `receipt_digest = SHA3-256(whole receipt including signature)` is how attestations refer to it.

## Open points

- **[O]** Whether `recipient` appears in clear on the chain, or only a commitment to it (metadata privacy, see threat model). In phase 1 it is in clear. Sealed receipts are never on the chain.
- **[O]** Whether the chain stores receipts in full or only `receipt_digest` with the sender's key looked up from `x/identity` (saves 1952 bytes per receipt).
- **[A]** k/n and fragment size limits, to be set with the phase 1 simulation.

Resolved in phase 1: the binary encoding is a fixed big-endian layout like chapter 02 (not a general serialization format), so it is simple to implement and audit in any language.
