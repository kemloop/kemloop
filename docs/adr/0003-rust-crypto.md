# ADR 0003: Cryptographic implementations in Rust

Status: **accepted** (2026-12-13, project lead)

## Decision
- ML-KEM-768 and ML-DSA-65: libcrux (formally verified) or RustCrypto, behind the `pq-crypto` wrapper.
- SLH-DSA: RustCrypto `slh-dsa` (the others do not implement it).
- Node-to-node channel: rustls with the aws-lc-rs provider and the X25519MLKEM768 group required.
- liboqs for cross-testing only, never in production.
- Every message carries an algorithm-version identifier (crypto agility).

## Consequences
None of these libraries has an independent audit: this is offset with NIST vectors, cross-testing, fuzzing and an external audit before mainnet.

## Implementation note (2026-12-13, phase 0)
- ML-KEM-768 uses **`libcrux-ml-kem` 0.0.13** (Cryspen; formally verified with hax/F*). RustCrypto `ml-kem` and liboqs are used only as independent cross-checks in `crates/pq-crypto-interop`.
- AES-256-GCM, HKDF-SHA256 and SHA3-256 use RustCrypto (`aes-gcm`, `hkdf`, `sha2`, `sha3`).
- The envelope format and its version header are fixed in [ADR 0006](0006-envelope-format.md).
