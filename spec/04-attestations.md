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

To keep the chain small (ML-DSA signatures are 3309 bytes), nodes or the recipient's client batch many attestations into a SHA3-256 Merkle tree and submit only the root and the number of leaves; the transaction signature is the batch signature. Anyone holding an attestation can prove its inclusion with a Merkle path.

```text
leaf = SHA3-256(attestation)            (the attestation digest)
node = SHA3-256(0x01 ‖ left ‖ right)
```

Leaves are in submission order. A node with no sibling at the end of a level moves up unchanged (as in the BLAKE3 trees of chapter 03). A path lists the siblings from the leaf up; with the leaf index and the number of leaves it is enough to rebuild the root. Leaves need no prefix of their own: a leaf is the digest of a `KLAT` encoding, which starts with `"K"`, never with `0x01`.

## 3. On chain (`x/attestations`, phase 1)

- **Single attestations** (`MsgSubmit`): the chain parses the encoding of §1, checks that `signer` matches `signer_key`, verifies the signature with the context above, and refuses a `time` more than 300 s (parameter) after the block time. If the signer has an identity in `x/identity`, it must not be revoked and must use the registered key. It stores a record under `SHA3-256(attestation)`, indexed by `receipt` (except releases). Any account may submit, so that someone else can pay the gas. The same digest, or a second attestation with the same (receipt, kind, signer), is refused, because ML-DSA signatures are randomised and one statement can have many encodings.
- **Batches** (`MsgSubmitBatch`): the chain stores the root, the count, the submitter and the height under an increasing id, and answers inclusion queries.

Details and limits: [chain/x/attestations](../chain/x/attestations/README.md).

## Open points

- **[O]** Who may submit a batch, and what a batch unlocks, is decided with `x/mailbox` (phase 4). In phase 1 any account may submit one and pays the gas.
- **[O]** Expiry attestations: signed by whom, since the recipient never saw the packet (likely the nodes, with retention proofs).

Resolved in phase 1: the encoding is a fixed layout shared with chapter 03; the batch tree (§2); the on-chain checks (§3).
