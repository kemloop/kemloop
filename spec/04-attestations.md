# 04 — Attestations

Status: **draft v0.1** (2026-12-13). Open for discussion; implemented in phase 1 by `x/attestations`.

An **attestation** is a signed record that an event happened: a packet was collected, a packet expired, a release was published. It never contains content, only digests.

## 1. Collection attestation

Signed by the recipient after it rebuilt, checked and opened a packet.

```text
attestation = {
  prefix      "KLAT" || version 0x01 || suite 0x0101 (ML-DSA-65)
  kind        u8: 0x01 collected, 0x02 expired, 0x10 release published
  subject     32 bytes: packet_id (or release digest)
  receipt     SHA3-256 of the sender's receipt (chapter 03)
  signer      address
  time        u64, Unix seconds
  signature   ML-DSA-65 by the signer over everything above
}
```

On a `collected` attestation, mailbox nodes delete the fragments and `x/mailbox` releases their payment (phase 4).

## 2. Batching on chain

To keep the chain small (ML-DSA signatures are 3309 bytes), nodes or the recipient's client batch many attestations into a SHA3-256 Merkle tree and submit only the root plus the batch signature. Anyone holding an attestation can prove its inclusion with a Merkle path.

## Open points

- **[O]** Who may submit a batch (any node, only the signer, an aggregator) and how fees are paid.
- **[O]** Expiry attestations: signed by whom, since the recipient never saw the packet (likely the nodes, with retention proofs).
- **[O]** Encoding shared with chapter 03.
