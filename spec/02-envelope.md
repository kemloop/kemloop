# 02 — Envelope: content encrypted to one recipient

Status: **stable v1** (2026-12-13). Implemented by [`crates/pq-crypto`](../crates/pq-crypto/). Test vectors: [`test-vectors/kemloop/envelope-v1.json`](test-vectors/kemloop/envelope-v1.json).

An envelope carries content (a file, a message, a fragment payload) that only the holder of one ML-KEM-768 secret key can read. It is the format of the original encryption tool, made versioned and fully specified.

## 1. Algorithms (suite `0x0001`)

| Step | Algorithm | Standard |
|---|---|---|
| Key agreement | ML-KEM-768 | FIPS 203 |
| Key derivation | HKDF-SHA256 | RFC 5869 |
| Content encryption | AES-256-GCM, 96-bit nonce, 128-bit tag | NIST SP 800-38D |
| Key fingerprint | SHA3-256 | FIPS 202 |

## 2. Keys

**Public key** (`KLPK`, version 1, 1191 bytes): `"KLPK" || 0x01 || 0x0001 || ek`, where `ek` is the 1184-byte ML-KEM-768 encapsulation key. A reader MUST run the FIPS 203 §7.2 encapsulation key check and reject keys that fail it.

**Secret key** (`KLSK`, version 1, 71 bytes): `"KLSK" || 0x01 || 0x0001 || d || z`, where `d || z` is the 64-byte seed of FIPS 203 `ML-KEM.KeyGen_internal(d, z)`. Storing the seed instead of the 2400-byte expanded key is the form FIPS 203 recommends; it is smaller and cannot be malformed. This object is for local storage only and is **not encrypted** in version 1: protecting it at rest is the job of the device keystore or the `recovery` layer.

**Fingerprint**: `SHA3-256(ek)`, 32 bytes. Shown to users as hex (or a QR code) to compare keys out of band.

## 3. Envelope layout (`KLPE`, version 1)

| Offset | Length | Field |
|---|---|---|
| 0 | 4 | Magic `"KLPE"` |
| 4 | 1 | Version `0x01` |
| 5 | 2 | Suite `0x0001` |
| 7 | 1088 | ML-KEM-768 ciphertext `c` |
| 1095 | n + 16 | AES-256-GCM ciphertext of the n-byte plaintext, followed by the 16-byte tag |

`header` is bytes 0–1094. Total size is `n + 1111`.

## 4. Sealing (encryption)

Input: recipient public key `ek`, plaintext `P`, optional associated data `AD` (default empty).

1. Reject if `len(P) > 2^36 − 32` (the AES-GCM limit for one message).
2. `(ss, c) = ML-KEM.Encaps(ek)` using 32 fresh bytes from a cryptographically secure random number generator.
3. `info = "kemloop/pq-crypto/envelope/v1" || 0x00 || SHA3-256(ek)` (29 ASCII bytes, a zero byte, 32 bytes).
4. `okm = HKDF-SHA256(salt = empty, IKM = ss, info, L = 44)`; `key = okm[0..32]`, `nonce = okm[32..44]`.
5. `header = "KLPE" || 0x01 || 0x0001 || c`.
6. `body = AES-256-GCM-Encrypt(key, nonce, plaintext = P, aad = header || AD)`.
7. Output `header || body`.

## 5. Opening (decryption)

Input: secret key (seed), envelope `E`, the same `AD`.

1. Check magic, version and suite (see [00](00-conventions.md)); check `len(E) ≥ 1111`.
2. Derive `(ek, dk)` from the seed; `ss = ML-KEM.Decaps(dk, c)`.
3. Recompute `key` and `nonce` as in §4 steps 3–4.
4. `P = AES-256-GCM-Decrypt(key, nonce, body, aad = header || AD)`.
5. If the tag check fails, return a single generic "decryption failed" error.

ML-KEM decapsulation does not fail on a bad ciphertext: it returns a pseudorandom secret (implicit rejection), and step 4 then fails. Implementations MUST NOT reveal which step failed.

## 6. Security notes

- **Why the nonce is derived, not sent.** Each envelope uses a fresh ML-KEM shared secret, so each `(key, nonce)` pair is used exactly once. Deriving the nonce saves 12 bytes and removes a way to misuse the format.
- **Binding to the recipient.** `SHA3-256(ek)` in `info` binds the derived key to the intended recipient's public key; the whole header is authenticated as AES-GCM associated data, so the version, suite and KEM ciphertext cannot be swapped.
- **Not key-committing.** AES-GCM does not commit to its key. That is acceptable here because only one recipient key can produce the shared secret; protocols that need commitment (for example, envelopes meant for several recipients) MUST use a new suite.
- **No sender authentication.** An envelope proves nothing about who made it. Sender identity comes from the ML-DSA signature on the receipt ([03](03-packets-and-receipts.md)) or from the MLS session.
- **Forward secrecy** comes from the recipient's one-time receive keys (chapter 01): a key is deleted after one envelope is opened with it. A long-term key gives no forward secrecy.
- **Size limit.** Suite `0x0001` encrypts in one pass and keeps the plaintext in memory. Large files will use the chunked suite `0x0002` (reserved).
- **Assurance.** The ML-KEM implementation (libcrux) is formally verified but, like every Rust PQ library today, has no independent audit [V 2026-12-13]. Results are cross-checked against NIST ACVP vectors, liboqs and RustCrypto `ml-kem` in CI.

## 7. Compatibility with the original encryption tool

The original tool used the same algorithms (ML-KEM-768 + AES-256-GCM, key derived with HKDF-SHA256). Its byte format was not compared with this one, and its files are **not supported**: there are none that have to be opened (decision log, 2026-12-26). An implementation MUST NOT guess: input without the `KLPE` header is rejected (§5).

## 8. Envelopes under a shared secret (suite `0x0003`)

Status: **v0.1** (2027-01-01). Test vectors: [`test-vectors/kemloop/sealed-v1.json`](test-vectors/kemloop/sealed-v1.json).

For two sides that already share a 32-byte secret `S`, such as the members of a conversation ([05](05-mailbox-protocol.md) §12):

| Offset | Length | Field |
|---|---|---|
| 0 | 7 | `"KLPE" || 0x01 || 0x0003` |
| 7 | 32 | `salt`, random and new for each envelope |
| 39 | n + 16 | AES-256-GCM ciphertext and tag |

```text
okm  = HKDF-SHA256(salt, IKM = S, info = "kemloop/pq-crypto/shared-envelope/v1", L = 44)
key  = okm[0..32], nonce = okm[32..44]
body = AES-256-GCM-Encrypt(key, nonce, P, aad = header || AD)        header = bytes 0–38
```

The limits and the single error of §4 and §5 apply. A reader that expects one suite MUST refuse the other. The envelope shows that someone with `S` made it, not who. It gives no forward secrecy by itself: whoever gets `S` opens every envelope made with it.

**Deriving secrets.** Where a chapter says `derive(secret, label, context)`, it is `HKDF-SHA256(salt = empty, IKM = secret, info = label || 0x00 || context, L = 32)`.
