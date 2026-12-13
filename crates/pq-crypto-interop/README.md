# pq-crypto-interop

Test-only crate. It checks [`pq-crypto`](../pq-crypto/) against two independent implementations:

- **liboqs** (Open Quantum Safe, built from source by the `oqs` crate): ML-KEM-768 keys and ciphertexts in both directions.
- **RustCrypto `ml-kem`**: rebuilds every published envelope vector byte for byte.

It is excluded from the default `cargo build` / `cargo test` because building liboqs needs `cmake` and a C compiler (both are in `nix develop`). Run it with:

```sh
cargo test -p pq-crypto-interop
```

liboqs is never used in production (ADR 0003).
