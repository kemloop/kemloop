# 09 — Recovery

Status: **v0.2** (2027-01-01: account backup, §5, and what follows a recovery, §6; v0.1 on 2026-12-17). Implemented by `crates/recovery`, `kemloop recovery` and the app ([ADR 0010](../docs/adr/0010-recovery-layers-1-and-2.md), accepted; [ADR 0020](../docs/adr/0020-account-backup-in-the-app.md), proposed). Test vectors: [`test-vectors/kemloop/recovery-v1.json`](test-vectors/kemloop/recovery-v1.json), checked by `crates/recovery/tests/recovery_vectors.rs` and by `tools/check_recovery.py` (from this chapter alone: Argon2id and AES-256-GCM from the `cryptography` package, GF(2^8) interpolation written from scratch).

Recovery rebuilds an account's **identity key** ([01](01-identities-and-addresses.md)) after a device is lost. Everything here protects the 32-byte identity seed ξ; whoever holds it controls the account. Every recovered seed MUST be checked against the account address stored with it (`SHA-256(public key of ξ)[0..20]`, 01 §2), so a wrong passphrase, a corrupted file or mixed shares are reported instead of producing another identity.

| Layer | How | Object | Phase |
|---|---|---|---|
| 1 | Linked devices keep working (ADR 0009); the identity key can be handed to another own device | Envelope (§2) | 2 |
| 2 | Passphrase backup | `KLBK` (§3) | 2 |
| 2 | Backup of the whole account, for the app | `KLBA` (§5) | 2 |
| 2 | Threshold shares for trusted people or places | `KLSH` (§4) | 2 |
| 3 | Guardians with a cancellable delay, on chain | — | 3 |

## 1. Registry

| Magic | Suite | Object |
|---|---|---|
| `KLBK` | `0x0501` Argon2id (RFC 9106, version `0x13`) + AES-256-GCM | Passphrase backup |
| `KLBA` | `0x0503` Argon2id + AES-256-GCM, as in `0x0501` | Account backup |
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

## 5. Account backup (`KLBA`)

What the app saves and opens ([ADR 0020](../docs/adr/0020-account-backup-in-the-app.md)): the identity seed with what else a person needs to go on.

| Field | Size | Meaning |
|---|---|---|
| prefix | 7 | `"KLBA" ‖ 0x01 ‖ 0x0503` |
| `m_kib`, `t`, `p` | 4 + 4 + 4 | Argon2id cost, big endian |
| `salt` | 16 | Random |
| `nonce` | 12 | Random |
| `ciphertext` | 4096·k + 16 | AES-256-GCM of the plaintext with tag |

```text
password   = the user's text without white space at either end, in Unicode NFC, as UTF-8
key        = Argon2id(password, salt, m = m_kib, t, p, tag length 32)
plaintext  = length u32 ‖ contents (length bytes) ‖ zeros up to a multiple of 4096
ciphertext = AES-256-GCM(key, nonce, plaintext, associated data = the 47 bytes before it)
```

The costs and their limits are those of §3. A new backup needs a password of at least 12 characters. A reader MUST refuse a file longer than 16 MiB. Nothing in clear names the account.

`contents` is a JSON object in UTF-8. A reader ignores fields that it does not know, and refuses a `version` other than 1.

| Field | Type | Meaning |
|---|---|---|
| `version` | number | 1 |
| `created_at` | number | Unix seconds |
| `address` | string | Account address (`kem1…`); MUST be that of `identity` |
| `identity` | string | The identity seed ξ, 64 hex digits |
| `contacts` | list | `name`, `address`, `added_at`, and `nodes`: peer ids where the contact reads messages |
| `chats` | list of strings | Addresses of the people with an open two-person chat, to start it again (§6) |
| `blocked` | list of strings, optional | Addresses of the accounts that the user blocked ([ADR 0021](../docs/adr/0021-blocking-people.md)). None of them is in `chats` |
| `wallets` | object, optional | `current` (number of the wallet in use), `chain` (chain id or null), and `keys`: for each wallet, its `number` and `seed` (64 hex digits). Optional: `names`, an object with the names the user gave to other people's wallets, by address |

## 6. After recovering an identity key

The conversation state ([06](06-conversations.md)) is not recovered, and the nodes may still hold one-time keys ([05 §7.2](05-mailbox-protocol.md)) of the lost device, signed with the same identity key. So a recovered device:

1. On each directory node, before publishing its own keys there, SHOULD take the published keys of both kinds (`TakePrekeys`) until none signed with the identity key is left, and discard them. It does so once per node, during the 30 days that keys last.
2. SHOULD start a new conversation with each account in `chats`.

A device that gets a welcome to a two-person conversation with an account it already had one with SHOULD treat it as the continuation of that chat, and use the new conversation to send. If it had received anything from the other side before, it SHOULD tell the user that the contact uses a new device, and send again the messages that were never acknowledged since.

## Open points

- **[O]** Guardians (layer 3): shares or approvals held by other accounts, with a delay the owner can cancel from any device, in a chain module (phase 3).
- **[O]** A word (mnemonic) encoding of shares and backups for paper.
- **[O]** Revoking the certificates of lost devices on chain after a recovery (phase 3, with `x/identity` devices).
- **[A]** The account's identity key is not rotated by recovery; rotation is a phase 3 transaction.
