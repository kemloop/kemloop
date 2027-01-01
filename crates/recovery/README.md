# recovery

Account recovery, layers 1 and 2 ([spec/09](../../spec/09-recovery.md), [ADR 0010](../../docs/adr/0010-recovery-layers-1-and-2.md), accepted; [ADR 0020](../../docs/adr/0020-account-backup-in-the-app.md), proposed). From the command line: `kemloop recovery` ([cli README](../cli/README.md#recovery-phase-2)). Layer 3 (guardians on chain) comes in phase 3.

```rust
// Layer 1: hand the identity key to another own device (its one-time receive key).
let sealed = recovery::transfer::seal(&identity, &device_receive_key)?;
let identity = recovery::transfer::open(&device_secret_key, &sealed)?;

// Layer 2: a passphrase backup (123 bytes), safe to store anywhere with a strong passphrase.
let file = recovery::backup::seal(&identity, passphrase, recovery::backup::Cost::DEFAULT)?;
let identity = recovery::backup::open(&file, passphrase)?;

// Layer 2: the whole account for the app: identity, contacts, chats and wallets.
let mut contents = recovery::account::Contents::new(&identity, now);
let file = recovery::account::seal(&contents, password)?;
let identity = recovery::account::open(&file, password)?.identity()?;

// Layer 2: 3-of-5 shares (61 bytes each) for trusted people or places.
let shares = recovery::shares::split(&identity, 3, 5)?;
let identity = recovery::shares::combine(&shares[..3])?;
```

- Every recovered key is checked against the address stored with it: a wrong passphrase, a corrupted file or shares of two accounts give an error, never another identity.
- Argon2id from RustCrypto's `argon2`; Shamir over GF(2^8) in `src/gf256.rs` and `src/shares.rs` (constant time, no lookup tables; `vsss-rs` was dropped, see ADR 0010). A wrong passphrase and a changed backup give the same error.
- A backup with its passphrase, or `k` shares, control the account: keep them as carefully as the device.

Tests: unit tests of the field (FIPS 197 values, every inverse), `tests/recovery.rs` (transfer, wrong passphrase, tampering, cost limits, every 3-of-5 subset, missing, repeated, mixed and corrupted shares) and `tests/recovery_vectors.rs` (generates and checks `spec/test-vectors/kemloop/recovery-v1.json`).

Not audited. Do not protect real data with it yet.
