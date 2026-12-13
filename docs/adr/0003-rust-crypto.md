# ADR 0003: Cryptographic implementations in Rust

Status: **proposed**

## Decision
- ML-KEM-768 and ML-DSA-65: libcrux (formally verified) or RustCrypto, behind the `pq-crypto` wrapper.
- SLH-DSA: RustCrypto `slh-dsa` (the others do not implement it).
- Node-to-node channel: rustls with the aws-lc-rs provider and the X25519MLKEM768 group required.
- liboqs for cross-testing only, never in production.
- Every message carries an algorithm-version identifier (crypto agility).

## Consequences
None of these libraries has an independent audit: this is offset with NIST vectors, cross-testing, fuzzing and an external audit before mainnet.
