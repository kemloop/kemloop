# spec/ — public protocol specification

The specification is published before the code so that independent implementations are possible. Anyone should be able to write a compatible client or node from these documents and the test vectors alone.

| Chapter | Status | Implemented in |
|---|---|---|
| [00 Conventions and registries](00-conventions.md) | v0.1 | — |
| [01 Identities and addresses](01-identities-and-addresses.md) | v0.1 | Keys, signatures, addresses: `crates/pq-crypto`; registration: `chain/x/identity`; signed batches: phase 3 |
| [02 Envelope (file encryption)](02-envelope.md) | **Stable v1** | `crates/pq-crypto` |
| [03 Packets, fragments and receipts](03-packets-and-receipts.md) | v0.1 | `crates/packet` |
| [04 Attestations](04-attestations.md) | v0.1 | Encoding: `crates/packet`; chain: `chain/x/attestations` |
| [05 Mailbox protocol](05-mailbox-protocol.md) | v0.1 | Retention proofs: `crates/packet`; node and client: `crates/mailbox-node` |
| [06 Conversations](06-conversations.md) | v0.4 | `crates/conversations` |
| 07 Chain transactions | Not started | Phase 1–4 |
| 08 Anti-spam and Roots (only what is published: signed levels) | Not started | Phase 3 |
| [09 Recovery](09-recovery.md) | v0.2 (layers 1–2) | `crates/recovery` |

## Versions and status

- *Draft*: open for discussion, may change without notice.
- *v0.1* (and later *v0.x*): complete enough to build a compatible implementation of what the reference code does today. Every binary format in the chapter has test vectors that are checked in CI by the reference code and by at least one independent checker (another library or a script written from the spec alone). It may still change before mainnet; a change must update the vectors and be listed in the [changelog](../CHANGELOG.md) and the [decision log](../docs/decision-log.md).
- *Stable*: changes need a PRP in [docs/proposals/](../docs/proposals/) and a new format version or suite; existing data must stay readable.

Open points (**[O]**) and assumptions (**[A]**) inside a v0.x chapter are listed in that chapter; they are decided in later phases and do not change the formats already specified unless a new version says so.

## Test vectors

[`test-vectors/`](test-vectors/) holds machine-readable vectors for every format and algorithm:

| File | What it checks | Checked by |
|---|---|---|
| `nist-acvp/ml-kem-768.json` | ML-KEM-768 key generation, encapsulation, decapsulation (with implicit rejection) and key checks, from NIST's ACVP server | `crates/pq-crypto/tests/vectors.rs` |
| `nist-acvp/ml-dsa-65.json` | ML-DSA-65 key generation, signing (deterministic and hedged, pure mode, with context) and verification, from NIST's ACVP server | `crates/pq-crypto/tests/ml_dsa_vectors.rs`; signatures also cross-checked against liboqs in `crates/pq-crypto-interop` |
| `kemloop/packet-v1.json` | Fragments (`KLFR`), fragment digests and `fragment_root`, receipt (`KLRC`), attestation (`KLAT`) | `crates/packet/tests/packet_vectors.rs`, `tools/check_packet.py` (from the spec alone, with BLAKE3 and SHA-3); the attestation also by the chain (`chain/x/attestations/types/klat_test.go`, Cloudflare CIRCL) |
| `kemloop/envelope-v1.json` | Envelope format v1, suite `0x0001`, with every intermediate value | `crates/pq-crypto/tests/vectors.rs`, `crates/pq-crypto-interop` (RustCrypto `ml-kem`), `tools/check_envelope.py` (OpenSSL) |
| `kemloop/identity-v1.json` | Identity keys from seeds (`KLIK`, `KLVK`), fingerprints, addresses (`kem1…`), deterministic ML-DSA-65 signatures under each protocol context, with a context that must fail | `crates/pq-crypto/tests/identity_vectors.rs`; `chain/x/identity/types/identity_vectors_test.go` (Cloudflare CIRCL and the Cosmos SDK, byte for byte); `tools/check_identity.py` (encodings, digests, Bech32) |
| `kemloop/mailbox-v1.json` | Code parameters for 1 to 20 mailbox nodes, placement keys, retention challenges and proofs (original and recovery fragments), one frame of each of the 17 messages of `/kemloop/mailbox/1` | `crates/mailbox-node/tests/mailbox_vectors.rs`, `tools/check_mailbox.py` (from the spec alone, with BLAKE3 and SHA-3) |
| `kemloop/directory-v1.json` | Published one-time keys (`KLPR`: a receive key, a linked device's key package) and inbox queries (`KLIQ`) from fixed seeds with deterministic signatures, which devices speak for their account, and encodings that must be refused | `crates/packet/tests/directory_vectors.rs`; `chain/x/identity/types/directory_vectors_test.go` (Cloudflare CIRCL, byte for byte); `tools/check_directory.py` (layout, ids, addresses, authorization) |
| `kemloop/sealed-v1.json` | Sealed delivery: what the secret of a conversation derives, padding, envelopes of suites `0x0003` and `0x0001`, receipts, notices, queries and claims (`KLSR`, `KLSN`, `KLSQ`, `KLSC`), hellos (`KLHI`), and encodings that must be refused | `crates/packet/tests/sealed_vectors.rs`; `chain/x/identity/types/sealed_vectors_test.go` (signatures of the hellos, Cloudflare CIRCL); `tools/check_sealed.py` (everything else, with OpenSSL) |
| `kemloop/device-v1.json` | Device certificates (`KLDC`) from fixed seeds with deterministic signatures, and encodings that must be refused | `crates/pq-crypto/tests/device_vectors.rs`; `chain/x/identity/types/device_vectors_test.go` (Cloudflare CIRCL, byte for byte); `tools/check_device.py` (layout, addresses, fingerprints) |
| `kemloop/conversations-v1.json` | `KLCM` frames (valid and invalid), MLS key packages under suite `0x0401` with their identity binding (address or device certificate), forged key packages that must be refused, a two-person transcript (commit, welcome, messages). MLS output is randomised: checked for acceptance and structure, not reproduced | `crates/conversations/tests/conversation_vectors.rs` (OpenMLS); `chain/x/identity/types/keypackage_vectors_test.go` (key package signatures with Cloudflare CIRCL); `tools/check_conversations.py` (structure and binding, from the spec and RFC 9420 alone) |
| `kemloop/recovery-v1.json` | Passphrase backups (`KLBK`), an account backup (`KLBA`), 3-of-5 shares (`KLSH`), an identity transfer envelope, all deterministic | `crates/recovery/tests/recovery_vectors.rs`; `tools/check_recovery.py` (Argon2id and AES-256-GCM from `cryptography`, GF(2^8) interpolation from the spec) |
| `kemloop/attestation-batch-v1.json` | Batch trees of attestation digests: leaves, roots and every path, for 1, 2, 3, 5 and 8 leaves | `chain/x/attestations/types/batch_vectors_test.go`, `tools/check_batch.py` |

Every Kemloop vector file names its generator. The generators are tests that compare the file with what the code produces (for `conversations-v1.json`, which is randomised, they check that the code accepts it); they rewrite it only when run with `KEMLOOP_REGEN_VECTORS=1` (for example `KEMLOOP_REGEN_VECTORS=1 cargo test -p mailbox-node --test mailbox_vectors`, or `go test ./x/attestations/types -run TestBatchVectors` in `chain/`). Regenerate only when a format changes on purpose, and record why in the changelog. All vectors use fixed seeds and public byte patterns; none of them is a real key.

`tools/extract_acvp.py` regenerates the NIST files (subcommands `ml-kem` and `ml-dsa`) from the upstream ACVP JSON; the upstream file digests are recorded inside the output.
