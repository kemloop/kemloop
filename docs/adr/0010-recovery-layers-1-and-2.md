# ADR 0010: Account recovery, layers 1 and 2

Status: **accepted** (2026-12-17, project lead; proposed the same day by the maintainers)

## Context

PLAN.md promises recovery for ordinary people in layers: (1) other devices, (2) a passphrase backup with an optional split among trusted people, (3) guardians with a cancellable delay on chain (phase 3). Since ADR 0009, linked devices sign with their own keys and only one device holds the identity key. Losing that device must not lose the account. Issue #40 asks for layers 1 and 2 with tests, wrong-passphrase and missing-share cases, and test vectors.

## Decision

1. **Layer 1, another device: identity transfer.** The device holding the identity key can hand it to another of the account's devices: the receiving device makes a one-time receive key (spec/02) and shows its fingerprint as a QR code, and the identity key is sealed to it in an ordinary envelope with associated data `kemloop/identity-transfer/v1` (spec/09 §2). This moves the identity to a new phone, or keeps a second holder of it (for example a laptop at home). It is opt-in: each holder is one more place the key can be stolen from.
2. **Layer 2, passphrase backup (`KLBK`, suite `0x0501`).** The 32-byte identity seed is encrypted with AES-256-GCM under a key derived from the passphrase with **Argon2id** (RFC 9106, `argon2` crate from RustCrypto). Default cost 64 MiB, 3 passes, 4 lanes; a new backup never uses less than 19 MiB and 2 passes; a stored backup is opened only with bounded costs (at most 1 GiB, 16 passes, 16 lanes). The account address is stored in clear and authenticated, and the recovered key must match it. The file is 123 bytes.
3. **Layer 2, threshold shares (`KLSH`, suite `0x0502`).** The identity seed is split with **Shamir's secret sharing over GF(2^8)** (the AES field), any `k` of `n` shares (2 ≤ k ≤ n ≤ 255) rebuilding it, with a **small implementation of our own** in the crate (`gf256.rs`, about 40 lines: carry-less multiplication and inversion by `a^254`, without branches or table lookups on secret bytes, tested against FIPS 197 values and every inverse; the split and interpolation are another 40 lines). Each share carries the address and `k`, so recovery refuses shares of different accounts or repeated shares, and the rebuilt key must match the address. A share is 61 bytes. Shares split the seed itself, so they work without the passphrase backup; combining both (shares of a backup's key) is possible later without changing either format.
4. **Independent check.** The GF(2^8) code is small enough to review in one sitting, and its output is checked by a Python implementation written from the spec alone (below), so a bug in either shows up as a vector mismatch.
5. **Formats and vectors.** spec/09 v0.1 defines the three objects; `recovery-v1.json` (deterministic) is checked by the crate and by a Python checker written from the spec (Argon2id and AES-GCM from `cryptography`, GF(2^8) interpolation written from scratch).

## Alternatives considered

- **`sharks` for Shamir.** Smaller, but unmaintained since 2021, uses lookup tables (timing depends on the secret) and never uses 0 as a coefficient. Rejected.
- **`vsss-rs`.** Maintained and constant time, and the first choice. But it always depends on `elliptic-curve` 0.13, which pins `crypto-bigint` 0.5, affected by RUSTSEC-2026-0387 (timing leaks in operations meant to be constant time) with no fixed 0.5 release; it also brings about 30 crates for fields we do not use. Rejected for now: the project prefers existing components, but here the existing one costs more than the ~80 lines it would replace. Can be revisited when `vsss-rs` moves to a fixed `elliptic-curve`.
- **SLIP-0039 (mnemonic shares).** Words are friendlier for paper, but the standard is tied to BIP-32 seeds and its own checksum scheme; a word encoding of `KLSH` can be added later.
- **scrypt or PBKDF2 for the passphrase.** Argon2id is the current recommendation (RFC 9106, OWASP) and resists GPU attacks better.

## Consequences

- An account can be recovered from a second holder of the identity key, from a backup file and its passphrase, or from `k` shares, even if every device is lost.
- A backup and a set of shares are as sensitive as the identity key: anyone with the passphrase and the file, or with `k` shares, controls the account. The app must say so plainly.
- After recovery, the linked devices' certificates are still valid; revoking certificates of lost devices on chain comes with phase 3.
- `kemloop recovery` (`receive`/`send`/`accept`, `backup`/`restore-backup`, `split`/`combine`) restores into a new, empty account directory; backups and shares can only be made on the device that holds the identity key. Passphrases come from the terminal without echo (`rpassword`) or from a file for scripts.
