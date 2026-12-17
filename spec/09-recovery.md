# 09 — Recovery

Status: **v0.1** (2026-12-17). Implemented by `crates/recovery` and `kemloop recovery` ([ADR 0010](../docs/adr/0010-recovery-layers-1-and-2.md), accepted). Test vectors: [`test-vectors/kemloop/recovery-v1.json`](test-vectors/kemloop/recovery-v1.json), checked by `crates/recovery/tests/recovery_vectors.rs` and by `tools/check_recovery.py` (from this chapter alone: Argon2id and AES-256-GCM from the `cryptography` package, GF(2^8) interpolation written from scratch).

Recovery rebuilds an account's **identity key** ([01](01-identities-and-addresses.md)) after a device is lost. Everything here protects the 32-byte identity seed ξ; whoever holds it controls the account. Every recovered seed MUST be checked against the account address stored with it (`SHA-256(public key of ξ)[0..20]`, 01 §2), so a wrong passphrase, a corrupted file or mixed shares are reported instead of producing another identity.

| Layer | How | Object | Phase |
|---|---|---|---|
| 1 | Linked devices keep working (ADR 0009); the identity key can be handed to another own device | Envelope (§2) | 2 |
| 2 | Passphrase backup | `KLBK` (§3) | 2 |
| 2 | Threshold shares for trusted people or places | `KLSH` (§4) | 2 |
| 3 | Guardians with a cancellable delay, on chain | — | 3 |

## 1. Registry

| Magic | Suite | Object |
|---|---|---|
| `KLBK` | `0x0501` Argon2id (RFC 9106, version `0x13`) + AES-256-GCM | Passphrase backup |
| `KLSH` | `0x0502` Shamir's secret sharing over GF(2^8), polynomial `x^8 + x^4 + x^3 + x + 1` | Share |

## 2. Identity transfer (layer 1)

The receiving device creates a one-time receive key (an ML-KEM-768 key pair, [02](02-envelope.md)) and shows `SHA3-256` of its public key as a QR code. The device holding the identity key checks the carried public key against the scanned fingerprint, then sends

```text
envelope(receive key, plaintext = KLIK encoding of the identity key (01 §4), associated data = "kemloop/identity-transfer/v1")
```

The receiving device opens it, checks that the decoded key's address is the account it expects, stores it, and deletes the one-time key. The associated data keeps a transfer from being opened as an ordinary file, and an ordinary file from being taken as a transfer.

## 3. Passphrase backup (`KLBK`)

| Field | Size | Meaning |
|---|---|---|
| prefix | 7 | `"KLBK" ‖ 0x01 ‖ 0x0501` |
| `address` | 20 | Account address, in clear |
| `m_kib`, `t`, `p` | 4 + 4 + 4 | Argon2id memory (KiB), passes, lanes; big endian |
| `salt` | 16 | Random |
| `nonce` | 12 | Random |
| `ciphertext` | 32 + 16 | AES-256-GCM of ξ with tag |

```text
key        = Argon2id(password = passphrase (UTF-8 bytes), salt, m = m_kib, t, p, tag length 32)
ciphertext = AES-256-GCM(key, nonce, plaintext = ξ, associated data = the 67 bytes before it)
```

Total 123 bytes. A new backup uses fresh salt and nonce and at least `m_kib = 19456`, `t = 2` (OWASP); the default is `m_kib = 65536`, `t = 3`, `p = 4` (RFC 9106 §4). An implementation MUST refuse to open a backup whose cost is outside `8·p ≤ m_kib ≤ 1048576`, `1 ≤ t ≤ 16`, `1 ≤ p ≤ 16`, so that a crafted file cannot exhaust the device. A wrong passphrase and a changed file fail the same way (the tag does not verify).

## 4. Threshold shares (`KLSH`)

| Field | Size | Meaning |
|---|---|---|
| prefix | 7 | `"KLSH" ‖ 0x01 ‖ 0x0502` |
| `address` | 20 | Account address |
| `k` | 1 | Shares needed, 2 to 255 |
| `x` | 1 | Evaluation point, 1 to 255 |
| `y` | 32 | `f_i(x)` for each byte `i` of ξ |

Total 61 bytes. To split ξ into `n` shares (`k ≤ n ≤ 255`), for each byte `ξ_i` choose a polynomial `f_i` of degree `k − 1` over GF(2^8) with `f_i(0) = ξ_i` and the other coefficients uniformly random, and give share `x` the bytes `f_i(x)` for `x = 1..n`. To rebuild, take `k` shares with the same `address` and `k` and distinct `x`, and compute `ξ_i = Σ_j y_{j,i} · Π_{m≠j} x_m / (x_m − x_j)` (Lagrange at 0; subtraction is XOR). Fewer than `k` shares give no information about ξ. Implementations SHOULD use constant-time field arithmetic.

## Open points

- **[O]** Guardians (layer 3): shares or approvals held by other accounts, with a delay the owner can cancel from any device, in a chain module (phase 3).
- **[O]** A word (mnemonic) encoding of shares and backups for paper.
- **[O]** Revoking the certificates of lost devices on chain after a recovery (phase 3, with `x/identity` devices).
- **[A]** The account's identity key is not rotated by recovery; rotation is a phase 3 transaction.
