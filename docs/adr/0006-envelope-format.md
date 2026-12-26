# ADR 0006: Envelope format v1 for encrypted content

Status: **accepted** (2026-12-13, maintainers; implements the encryption scheme of the original design)

## Context
The original encryption tool encrypts files with ML-KEM-768 + AES-256-GCM, with the key derived by HKDF-SHA256. The network needs that scheme as a stable, versioned, fully specified wire format so that independent implementations interoperate and algorithms can be replaced later (crypto agility, ADR 0003).

## Decision
- Every object starts with `magic (4) || version (1) || suite (2)`; registries in [spec/00-conventions.md](../../spec/00-conventions.md).
- Envelope v1, suite `0x0001`: `"KLPE" || 0x01 || 0x0001 || ML-KEM ciphertext || AES-256-GCM(body || tag)`.
- `key || nonce = HKDF-SHA256(ss, info = label || 0x00 || SHA3-256(ek))`; the nonce is derived, not transmitted.
- The whole header is authenticated as AES-GCM associated data; callers may add external associated data.
- Secret keys are stored as the 64-byte FIPS 203 seed.
- Full specification: [spec/02-envelope.md](../../spec/02-envelope.md). Test vectors: `spec/test-vectors/kemloop/envelope-v1.json`.

## Alternatives considered
- **HPKE (RFC 9180) with an ML-KEM KEM.** Attractive standard framing, but the ML-KEM HPKE code points were still an IETF draft and the Rust HPKE crates had no stable ML-KEM support **[A, re-check]**. A future suite can adopt HPKE without breaking v1.
- **Random nonce in the envelope.** Unnecessary with a fresh KEM secret per envelope; deriving it removes one way to misuse the format.
- **Expanded 2400-byte secret key.** Larger and can be malformed; FIPS 203 recommends storing the seed.

## Consequences
- 1111 bytes of overhead per envelope (1088 KEM ciphertext + 7 prefix + 16 tag).
- Single-shot: the whole plaintext is in memory, max 2^36 − 32 bytes. Large files need the reserved chunked suite `0x0002`.
- Files produced by the original tool are not supported: there are none that have to be opened (decision log, 2026-12-26).
