# ADR 0007: Account addresses follow the Cosmos SDK derivation

Status: **proposed** (2026-12-13, maintainers; awaiting the project lead)

## Context

`spec/01` (draft) defined the address as a domain-separated SHA3-256 of the ML-DSA-65 public key, displayed in Bech32m, and left open whether the chain's own address could be the same value. The chain is Cosmos SDK v0.55 (ADR 0001). Its `crypto/keys/mldsa65` key type (v0.55.2) derives the account address as `tmhash.SumTruncated(pubKey)`, that is **SHA-256(public key), first 20 bytes**, and Cosmos tooling displays addresses in **Bech32 (BIP 173)**, not Bech32m. This was checked in the module source during phase 1.

Two derivations would mean every account has two addresses, and every tool would have to translate between them.

## Decision

- `address = SHA-256(ML-DSA-65 public key)[0..20]`, displayed in Bech32 (BIP 173) with the human-readable part `kem` (for example `kem1…`). The public key is the raw 1952-byte FIPS 204 encoding.
- The same 20 bytes are the chain account address. `crates/pq-crypto` (`Address`) and `kemloopd` must produce identical strings; a shared test vector enforces it.
- This is a deliberate, documented exception to ADR 0005 (SHA3-256 for protocol digests): the chain dictates this one.
- The address stays fixed when keys rotate; `x/identity` maps it to the current key (`spec/01` §2).

## Alternatives considered

- **Keep the SHA3-256 derivation and patch the SDK.** Rejected: a fork of a core SDK type for little gain, and every wallet and explorer would disagree with us.
- **32-byte addresses** (for 128-bit collision resistance against quantum search). Rejected for now: the SDK fixes 20 bytes for this key type. The risk (a quantum collision search at about 2^80 work, which only lets someone create two keys with the same address, not steal an existing one) is recorded in the threat model and revisited when the SDK offers longer addresses.

## Consequences

- One address per account across the app, the chain, explorers and wallets.
- SHA-256 joins the list of hash functions in use (it is also used by HKDF-SHA256 in the envelope).
- `spec/01` §2 is updated; the open point on address length stays open for future SDK versions.
