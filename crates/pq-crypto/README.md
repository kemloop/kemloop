# pq-crypto

Post-quantum cryptography for Kemloop, behind a crypto-agile interface (ADR 0003).

> **Not independently audited.** Do not protect real data with it yet.

## What it does today

| Feature | Algorithms | Spec |
|---|---|---|
| Encrypt content to a recipient (envelope v1, suite `0x0001`) | ML-KEM-768 + HKDF-SHA256 + AES-256-GCM | [spec/02-envelope.md](../../spec/02-envelope.md) |
| Encrypt content under a shared secret (suite `0x0003`), and derive secrets from it | HKDF-SHA256 + AES-256-GCM | [spec/02 §8](../../spec/02-envelope.md) |
| Key pairs and their encodings (`KLPK`, `KLSK`) | ML-KEM-768, seed-based secret keys | same |
| Key fingerprints | SHA3-256 | same |
| Identity keys and signatures (`KLVK`, `KLIK`, suite `0x0101`) | ML-DSA-65 (FIPS 204, pure mode, per-object context strings) via `libcrux-ml-dsa` | [spec/01](../../spec/01-identities-and-addresses.md) |
| Account addresses (`kem1…`) | SHA-256(public key)[0..20], Bech32, same as the chain | [spec/01](../../spec/01-identities-and-addresses.md), [ADR 0007](../../docs/adr/0007-addresses.md) |

Planned: SLH-DSA release signatures, chunked suite for large files.

```rust
use pq_crypto::{envelope, SecretKey};

let alice = SecretKey::generate()?;
let sealed = envelope::seal(&alice.public_key(), b"hello", b"")?;
assert_eq!(envelope::open(&alice, &sealed, b"")?, b"hello");
# Ok::<(), pq_crypto::Error>(())
```

## Dependencies

| Crate | Role |
|---|---|
| `libcrux-ml-kem` | ML-KEM-768 (formally verified, Cryspen) |
| `aes-gcm`, `hkdf`, `sha2`, `sha3` | RustCrypto symmetric primitives |
| `getrandom` | Operating-system randomness |
| `zeroize` | Wipes secrets from memory |

`unsafe` code is forbidden in this crate.

## How it is tested

| Test | What it proves | Command |
|---|---|---|
| Unit tests | Round trips, wrong key, wrong associated data, bit flips, truncation, unknown versions | `cargo test -p pq-crypto` |
| NIST ACVP vectors | ML-KEM-768 matches FIPS 203 (key generation, encapsulation, decapsulation with implicit rejection, key checks) | same |
| Kemloop envelope vectors | The envelope byte format is stable | same |
| liboqs cross-check | Keys and ciphertexts interoperate with Open Quantum Safe in both directions | `cargo test -p pq-crypto-interop` (needs cmake and clang) |
| RustCrypto `ml-kem` cross-check | An independent implementation rebuilds every published envelope byte for byte | same |
| OpenSSL cross-check | HKDF and AES-GCM steps recomputed with OpenSSL | `python3 spec/test-vectors/tools/check_envelope.py spec/test-vectors/kemloop/envelope-v1.json` |

To regenerate the envelope vectors after an intentional format change (which needs a new version or suite and a PRP):

```sh
cargo run -p pq-crypto --example generate_vectors > spec/test-vectors/kemloop/envelope-v1.json
```

## Origin

This crate is the port of the original encryption tool described in the design document (ML-KEM-768 + AES-256-GCM with HKDF-SHA256). Files that tool produced are not supported ([spec/02 §7](../../spec/02-envelope.md)).
