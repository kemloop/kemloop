# 01 — Identities and addresses

Status: **v0.1** (2026-12-14). Identity keys, signatures and addresses are implemented in `crates/pq-crypto`, and registration on chain in `chain/x/identity`; signed receive-key batches (§3), rotation and device registration on chain come in phase 3. Device certificates (§6) are implemented in `crates/pq-crypto` ([ADR 0009](../docs/adr/0009-device-keys.md), proposed). Test vectors: [`test-vectors/kemloop/identity-v1.json`](test-vectors/kemloop/identity-v1.json) (keys from seeds, `KLIK`, `KLVK`, fingerprints, addresses, deterministic signatures under each context), checked by `crates/pq-crypto`, by the chain with Cloudflare CIRCL and the Cosmos SDK, and by `tools/check_identity.py`; device certificates in [`test-vectors/kemloop/device-v1.json`](test-vectors/kemloop/device-v1.json), checked by `crates/pq-crypto`, by the chain with Cloudflare CIRCL (byte for byte) and by `tools/check_device.py`.

## 1. What an identity is

An identity is a long-term **ML-DSA-65 signing key pair** (FIPS 204). It signs everything the account does: chain transactions, receipts, receive-key batches, vouches. It never encrypts.

Encryption uses separate **receive keys**: ML-KEM-768 key pairs ([02](02-envelope.md)) that the account publishes in signed batches and uses once each.

| Key | Algorithm | Lifetime | Where the public part lives |
|---|---|---|---|
| Identity key | ML-DSA-65 | Long-term; rotated through `x/identity` | Chain (`x/identity`) |
| Receive key | ML-KEM-768 | One envelope, then deleted | Chain, in a signed batch |
| Device key | ML-DSA-65 | One per device, linked by QR | In a device certificate signed by the identity key (§6); on chain from phase 3 |

## 2. Address

The address is the stable name of an identity, derived from its first identity public key exactly as the chain derives account addresses for ML-DSA-65 keys (Cosmos SDK v0.55, `crypto/keys/mldsa65`), see [ADR 0007](../docs/adr/0007-addresses.md):

```text
address = SHA-256(ml_dsa_65_public_key)[0..20]      (raw 1952-byte FIPS 204 key)
```

Displayed in Bech32 (BIP 173) with the human-readable part `kem`, e.g. `kem1…`. Implemented by `pq_crypto::Address`.

Open points:
- **[O]** 20 bytes (160 bits) gives about 80-bit collision resistance against quantum search. A collision only lets an attacker create two keys with one address; it does not take over an existing account. Revisit if the SDK offers longer addresses.
- The address does not change when keys rotate: `x/identity` maps it to the current identity key. Phase 1 has no rotation yet: an address stays bound to the key it was derived from.
- The same identity is the chain account: `kemloopd keys import-hex <name> <seed-hex> --key-type ml_dsa_65` builds the same ML-DSA-65 key from the 32-byte seed of `KLIK`, so it has the same address (checked by the Go tests and by `chain/scripts/localnet.sh`).

### On chain (`x/identity`, phase 1)

`MsgRegister{owner, verifying_key, receive_keys}` records an identity. The chain checks that `owner` = `SHA-256(verifying_key)[0..20]`, that the transaction is signed by `owner`, and that every receive key is a valid `KLPK` ML-KEM-768 key (FIPS 203 check). `MsgSetReceiveKeys` replaces the published keys; `MsgRevoke` revokes the identity for good. Details: [chain/x/identity](../chain/x/identity/README.md).

## 3. Receive-key batch

```text
batch = {
  address,
  sequence      u64     (strictly increasing per address)
  not_after     u64     (Unix seconds; keys expire)
  keys          list of KLPK public keys (chapter 02), up to N [A: N = 100]
  signature     ML-DSA-65 over the canonical encoding of the fields above
}
```

Phase 1 publishes a plain list of keys with `MsgSetReceiveKeys` instead (the transaction signature covers it); the batch above, with sequence, expiry and tracking of used keys, comes in phase 3.

A sender picks an unused key, encrypts with it, and names it in the receipt by its fingerprint. The recipient deletes the secret part after opening, which gives forward secrecy. The canonical encoding is defined with chapter 07 (chain transactions).

## 4. Key encodings and signatures

| Object | Encoding |
|---|---|
| Identity public key | `"KLVK" ‖ 0x01 ‖ 0x0101 ‖ vk(1952)` |
| Identity secret key | `"KLIK" ‖ 0x01 ‖ 0x0101 ‖ seed ξ(32)` (FIPS 204 key generation seed; local storage only) |
| Signature | raw 3309-byte ML-DSA-65 signature, pure mode (no pre-hash) |

Every signed object uses its own FIPS 204 context string (`ctx`), so a signature made for one object type can never be replayed as another: `kemloop/receipt/v1`, `kemloop/attestation/v1`, `kemloop/device/v1`, and so on. Chain transactions use the empty context, as CometBFT v0.40 and the Cosmos SDK do. Signing is hedged (fresh randomness) by default; the deterministic variant is used only to check NIST vectors.

## 5. Fingerprints shown to people

Users compare `SHA3-256(identity public key)` as a short code or QR when they meet. Key changes trigger a visible warning in the app.

## 6. Device certificates (`KLDC`)

An account can use several devices. Each linked device has its own ML-DSA-65 key; the account's identity key signs a certificate for it, so the identity key does not need to be copied to the device.

| Field | Size | Meaning |
|---|---|---|
| prefix | 7 | `"KLDC" ‖ 0x01 ‖ 0x0101` |
| `account_key` | 1952 | The account's identity public key; the account is its address (§2) |
| `device_key` | 1952 | The device's ML-DSA-65 public key |
| `issued_at` | 8 | Unix seconds, big endian |
| `signature` | 3309 | ML-DSA-65 by `account_key` over all fields above, context `kemloop/device/v1` |

Total 7228 bytes. A certificate is valid if its length and prefix are exact and the signature verifies under `account_key`. It is used as the MLS credential of the device ([06](06-conversations.md) §2). A device shows its key's fingerprint (`SHA3-256(device_key)`) as a QR code when it is linked, and the device holding the identity key checks the full key against it before signing.

- **[O]** Revocation outside conversations (a signed revocation or an `x/identity` record, phase 3), and whether certificates expire.
- **[O]** Receipts and attestations signed by a device key instead of the identity key (phase 3).

