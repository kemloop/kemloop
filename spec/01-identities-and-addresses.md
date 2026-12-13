# 01 — Identities and addresses

Status: **draft v0.1** (2026-12-13). Open for discussion; nothing here is implemented yet.

## 1. What an identity is

An identity is a long-term **ML-DSA-65 signing key pair** (FIPS 204). It signs everything the account does: chain transactions, receipts, receive-key batches, vouches. It never encrypts.

Encryption uses separate **receive keys**: ML-KEM-768 key pairs ([02](02-envelope.md)) that the account publishes in signed batches and uses once each.

| Key | Algorithm | Lifetime | Where the public part lives |
|---|---|---|---|
| Identity key | ML-DSA-65 | Long-term; rotated through `x/identity` | Chain (`x/identity`) |
| Receive key | ML-KEM-768 | One envelope, then deleted | Chain, in a signed batch |
| Device key | ML-DSA-65 | One per device, linked by QR | Chain, signed by the identity key |

## 2. Address

The address is the stable name of an identity, derived from its first identity public key:

```text
address = SHA3-256("kemloop/address/v1" || 0x00 || suite_id(2) || ml_dsa_public_key)[0..20]
```

Displayed in Bech32m (BIP 350) with the human-readable part `kem`, e.g. `kem1…`.

Open points:
- **[O]** The chain account address must be the same value. Cosmos SDK v0.55 defines its own derivation for ML-DSA keys **[A, verify in phase 1]**; if it differs, this chapter adopts the SDK's derivation rather than maintaining two.
- **[O]** 20 bytes (160 bits) gives 80-bit collision resistance against Grover-accelerated search; a 32-byte address may be preferable for a post-quantum network. To be settled with ADR 0001 work.
- The address does not change when keys rotate: `x/identity` maps it to the current identity key.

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

A sender picks an unused key, encrypts with it, and names it in the receipt by its fingerprint. The recipient deletes the secret part after opening, which gives forward secrecy. The canonical encoding is defined with chapter 07 (chain transactions).

## 4. Fingerprints shown to people

Users compare `SHA3-256(identity public key)` as a short code or QR when they meet. Key changes trigger a visible warning in the app.
