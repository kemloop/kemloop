# x/attestations

Verifies **KLAT attestations** (signed statements that a packet was collected, that it expired, or that a release was published) and stores them; also stores **Merkle roots of attestation batches**. Specification: [spec/04](../../../spec/04-attestations.md).

## State

| Key | Value |
|---|---|
| `0x00` | `Params` |
| `0x01 ‖ digest(32)` | `Record`: a verified attestation |
| `0x02 ‖ receipt(32) ‖ digest(32)` | index of records by receipt digest (not for releases) |
| `0x03 ‖ id(u64)` | `Batch` |
| `0x04` | last batch id |

`Record` keeps the facts, not the 5 KB encoding: `digest` (SHA3-256 of the encoding), `kind`, `subject`, `receipt`, `signer` (`kem1…`), `time`, `height`, `submitter`.

## Messages

| Message | Signer | Rules |
|---|---|---|
| `MsgSubmit{submitter, attestation}` | any account | Parsed exactly as `packet::Attestation::from_bytes`; ML-DSA-65 signature verified with context `kemloop/attestation/v1`; `signer` = SHA-256(`signer_key`)[0..20]; `time ≤ block time + max_future_skew`; if the signer has an identity in `x/identity`, it must not be revoked and must use the registered key; the same digest, or the same (receipt, kind, signer), is refused |
| `MsgSubmitBatch{submitter, root, count}` | any account | `root` is 32 bytes; `1 ≤ count ≤ max_batch_count`; ids start at 1 |
| `MsgUpdateParams{authority, params}` | governance module account | `max_batch_count > 0`, `max_future_skew ≤ 86400` |

Any account may relay an attestation: the signature inside it, not the transaction, says who made the statement. This lets a mailbox node or a friend pay the gas for a recipient who has no tokens. ML-DSA signatures are randomised, so one statement can be encoded many ways; keeping one record per (receipt, kind, signer) stops a relayer from filling the state with copies.

Defaults: `max_future_skew = 300` s (as mailbox nodes), `max_batch_count = 2^20`.

Verification uses `github.com/cloudflare/circl` (the ML-DSA-65 code that CometBFT v0.40 uses). The Go tests verify the attestation signed by the Rust crates in `spec/test-vectors/kemloop/packet-v1.json`.

## Batch trees

A batch is a SHA3-256 Merkle tree whose leaves are attestation digests:

```
leaf = SHA3-256(attestation)
node = SHA3-256(0x01 ‖ left ‖ right)
```

A node with no sibling at the end of a level moves up unchanged. `VerifyInclusion(batch_id, leaf, index, path)` checks a path against a stored root; the path lists the siblings from the leaf up. In phase 1 the chain stores the root only; who may submit batches and what they unlock is decided with `x/mailbox` in phase 4.

Events: `kemloop.attestations.recorded` (digest, kind, subject, receipt, signer, submitter) and `kemloop.attestations.batch` (id, root, count, submitter).

## Queries

`Record(digest)`, `ByReceipt(receipt)`, `Batch(id)`, `VerifyInclusion(…)`, `Params()`. Digests are given as 64 hex characters. CLI: `kemloopd q attestations --help`.
