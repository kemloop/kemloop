# 05 — Mailbox protocol

Status: **v0.1** (2026-12-14). Implemented by `crates/mailbox-node` (node and client) and `crates/packet` (formats, retention proofs). Test vectors: [`test-vectors/kemloop/mailbox-v1.json`](test-vectors/kemloop/mailbox-v1.json) (code parameters for 1 to 20 nodes, placement keys, retention challenges and proofs, one frame of every message), checked by `crates/mailbox-node` and independently by `tools/check_mailbox.py`.

## 1. Roles

- **Sender** fragments the envelope ([03](03-packets-and-receipts.md)), signs a receipt and stores fragment `i` on the node responsible for it.
- **Mailbox node** stores fragments for at most `expires_at`, answers retention challenges, hands fragments to the recipient, and deletes them on a collected attestation or on expiry.
- **Recipient** fetches any `k` fragments, rebuilds and opens the envelope, and signs a collected attestation.

## 2. Placement

The **placement key** of fragment `i` is `SHA3-256(packet_id ‖ index u16)`. A different key per fragment spreads the fragments over different nodes.

1. The sender looks up the nodes closest to the placement key (Kademlia XOR distance; libp2p compares SHA-256 of the key with SHA-256 of each peer id).
2. It stores the fragment on the closest node that holds fewer than `ceil(n / N)` fragments of this packet so far (`N` = mailbox nodes known), trying the next one if a node refuses or does not answer.

Code parameters depend on the size of the network, so that losing nodes never loses the packet:

| Mailbox nodes `N` | Parameters | Nodes that may fail |
|---|---|---|
| 1 | `k = 10, n = 16` (no redundancy across nodes) | 0 |
| 2 … 15 | `m = ceil(16 / N)` fragments per node, `n = m·N`, `f = max(1, ⌊(N−1)/2⌋)`, `k = n − m·f` | `f` (e.g. N = 5: k = 12, n = 20, f = 2) |
| 16 or more | `k = 10, n = 16`, one fragment per node | 6 |

The recipient asks the nodes closest to each placement key which fragment indices they hold (`List`), fetches until it has `k` fragments that verify against `fragment_root`, rebuilds the envelope and checks `packet_id`.

## 3. Acceptance and lifetime

A node accepts `Store` only if: the receipt parses and its signature verifies; the fragment verifies against the receipt's `fragment_root` and matches its `packet_id`, `k`, `n` and `envelope_len`; `expires_at` is in the future; `expires_at − created_at` is at most 72 h; `created_at` is at most 5 minutes in the future; the fragment is at most 8 MiB; and the packet was not already collected.

Nodes MUST delete a fragment when either happens first:
1. they receive a valid `collected` attestation (spec/04) whose `subject` is the `packet_id`, whose `receipt` equals the stored receipt's digest, and whose signer is the receipt's `recipient`;
2. the receipt's `expires_at` has passed (default 72 h).

A node that is down when the recipient collects never receives the attestation from the recipient, and deletes at expiry. Its fragments are encrypted to a receive key the recipient has already deleted. Learning collections from the chain is an open point (below).

After a collection the node keeps a tombstone (the `packet_id`) until `expires_at`, so the same packet cannot be stored again. The reference node keeps fragments in redb, with an index ordered by `expires_at` that a sweeper walks every minute.

## 4. Proofs of retention

A challenger that knows only the receipt (`fragment_root`, `envelope_len`, `k`, `n`) checks that a node still holds fragment `i`:

```text
challenge = packet_id(32) ‖ fragment_index u16 ‖ nonce(32)          (fresh random nonce)
block     = BLAKE3("kemloop/retention/v1" ‖ nonce ‖ packet_id ‖ fragment_index)[0..8] as u64
            mod blocks_per_fragment
response  = block_len u32 ‖ block(1024) ‖
            m u8 ‖ path from leaf(block) to fragment_digest (m × 32) ‖
            p u8 ‖ path from fragment_digest to fragment_root (p × 32)
```

The challenger recomputes `fragment_digest` from the block and the first path, then `fragment_root` from the second. Because the block is chosen by a fresh nonce, a node cannot answer from a few saved blocks.

Limits (to be addressed with the phase 1 simulation and phase 4 incentives):
- A node could fetch the block from another node when challenged ("outsourcing"). Mitigations: short response deadlines, and fragments assigned to different operators.
- A single challenge checks one block; confidence grows with the number of challenges.

## 5. Messages (`/kemloop/mailbox/1`)

Request-response over libp2p streams. Each message is one frame `length u32 ‖ body` (big-endian, at most 9 MiB); `var` is `length u32 ‖ bytes`.

| Request | Tag | Body | Answer |
|---|---|---|---|
| Store | `0x01` | `var(receipt) ‖ var(fragment)` | Ok or Error |
| Fetch | `0x02` | `packet_id(32) ‖ index u16` | Fragment or Error |
| List | `0x03` | `packet_id(32)` | Indices |
| Challenge | `0x04` | `var(challenge)` | Proof or Error |
| Collected | `0x05` | `var(attestation)` | Ok or Error |

| Response | Tag | Body |
|---|---|---|
| Ok | `0x80` | — |
| Fragment | `0x81` | `var(KLFR fragment)` |
| Indices | `0x82` | `count u16 ‖ index u16 × count` |
| Proof | `0x83` | `var(retention proof)` |
| Error | `0xFF` | `code u8 ‖ var(UTF-8 message)`; codes: 1 malformed, 2 invalid, 3 not found, 4 gone, 5 limit, 6 internal |

In phase 1 anyone may `Fetch` and `List` (content is encrypted); rate limits and payment come in phase 4.

## 6. Transport

- QUIC v1 (`/udp/<port>/quic-v1`) with TLS 1.3 by rustls and the aws-lc-rs provider, which offers the hybrid post-quantum key exchange **X25519MLKEM768** first; two Kemloop peers always agree on it. The traffic between peers is therefore protected against "harvest now, decrypt later".
- Kademlia protocol `/kemloop/kad/1`; identify `/kemloop/id/1`; ping.
- Peer identities are libp2p **Ed25519** keys (classical). That is acceptable for now because nothing a node stores or serves depends on transport authentication: content is end-to-end encrypted, and receipts, fragments and attestations carry their own ML-DSA-65 signatures and digests. Binding node ids to ML-DSA keys is future work, together with node bonds (phase 4).

## Open points

- **[O]** Requiring X25519MLKEM768 (refusing classical-only peers) needs a hook in `libp2p-quic`; today it is preferred, not enforced.
- **[O]** Challenge frequency, deadlines, and what a failed challenge costs (phase 4, `x/mailbox`).
- **[O]** Who challenges: the sender's client, other nodes chosen at random, or both.
- **[O]** Nodes that missed a collection could delete earlier by reading collected attestations from the chain (`x/attestations`) when they come back (phase 4).
