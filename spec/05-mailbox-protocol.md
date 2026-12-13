# 05 — Mailbox protocol

Status: **draft v0.1** (2026-12-13). Section 4 (proofs of retention) is implemented by `crates/packet::challenge`; the network protocol (sections 1–3) is implemented in phase 1 by `crates/mailbox-node`.

## 1. Roles

- **Sender** fragments the envelope ([03](03-packets-and-receipts.md)), signs a receipt and stores fragment `i` on the node responsible for it.
- **Mailbox node** stores fragments for at most `expires_at`, answers retention challenges, hands fragments to the recipient, and deletes them on a collected attestation or on expiry.
- **Recipient** fetches any `k` fragments, rebuilds and opens the envelope, and signs a collected attestation.

## 2. Placement

Fragment `i` of a packet is stored on the node whose Kademlia id is closest (XOR distance) to `SHA3-256(packet_id ‖ index u16)`. Using a different key per fragment spreads the `n` fragments over `n` different nodes.

## 3. Lifetime

Nodes MUST delete a fragment when either happens first:
1. they see a valid `collected` attestation for its `packet_id` whose `receipt` matches;
2. the receipt's `expires_at` has passed (default 72 h).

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

## Open points

- **[O]** Challenge frequency, deadlines, and what a failed challenge costs (phase 4, `x/mailbox`).
- **[O]** Who challenges: the sender's client, other nodes chosen at random, or both.
