# spec/ — public protocol specification

The specification is published before the code so that independent implementations are possible. Anyone should be able to write a compatible client or node from these documents and the test vectors alone.

| Chapter | Status | Implemented in |
|---|---|---|
| [00 Conventions and registries](00-conventions.md) | Draft v0.1 | — |
| [01 Identities and addresses](01-identities-and-addresses.md) | Draft v0.1 | Keys, signatures, addresses: `crates/pq-crypto`; batches: phase 1 (`client-core`, `x/identity`) |
| [02 Envelope (file encryption)](02-envelope.md) | **Stable v1** | `crates/pq-crypto` |
| [03 Packets, fragments and receipts](03-packets-and-receipts.md) | Draft v0.1 | `crates/packet` |
| [04 Attestations](04-attestations.md) | Draft v0.1 | Encoding: `crates/packet`; chain: phase 1 (`x/attestations`) |
| [05 Mailbox protocol](05-mailbox-protocol.md) | Draft v0.1 | Retention proofs: `crates/packet`; network: phase 1 (`crates/mailbox-node`) |
| 06 Conversations (MLS with PQ suites) | Not started | Phase 2 |
| 07 Chain transactions | Not started | Phase 1–4 |
| 08 Anti-spam and Roots (only what is published: signed levels) | Not started | Phase 3 |
| 09 Recovery | Not started | Phase 2–3 |

**Status meanings.** *Draft*: open for discussion, may change without notice. *Stable*: changes need a PRP in [docs/proposals/](../docs/proposals/) and a new format version or suite; existing data must stay readable.

## Test vectors

[`test-vectors/`](test-vectors/) holds machine-readable vectors for every format and algorithm:

| File | What it checks | Checked by |
|---|---|---|
| `nist-acvp/ml-kem-768.json` | ML-KEM-768 key generation, encapsulation, decapsulation (with implicit rejection) and key checks, from NIST's ACVP server | `crates/pq-crypto/tests/vectors.rs` |
| `nist-acvp/ml-dsa-65.json` | ML-DSA-65 key generation, signing (deterministic and hedged, pure mode, with context) and verification, from NIST's ACVP server | `crates/pq-crypto/tests/ml_dsa_vectors.rs`; signatures also cross-checked against liboqs in `crates/pq-crypto-interop` |
| `kemloop/packet-v1.json` | Fragments (`KLFR`), fragment digests and `fragment_root`, receipt (`KLRC`), attestation (`KLAT`) | `crates/packet/tests/packet_vectors.rs`, `tools/check_packet.py` (from the spec alone, with BLAKE3 and SHA-3) |
| `kemloop/envelope-v1.json` | Envelope format v1, suite `0x0001`, with every intermediate value | `crates/pq-crypto/tests/vectors.rs`, `crates/pq-crypto-interop` (RustCrypto `ml-kem`), `tools/check_envelope.py` (OpenSSL) |

`tools/extract_acvp.py` regenerates the NIST files (subcommands `ml-kem` and `ml-dsa`) from the upstream ACVP JSON; the upstream file digests are recorded inside the output.
