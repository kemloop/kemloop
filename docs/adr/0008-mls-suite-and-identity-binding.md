# ADR 0008: MLS cipher suite and identity binding for conversations

Status: **accepted** (proposed 2026-12-14 by the maintainers; accepted 2026-12-14 by the project lead)

## Context

ADR 0002 chose OpenMLS with post-quantum cipher suites for chat, and left open which suite and how an MLS member is tied to a Kemloop account. In December 2026:

- The IETF draft `draft-ietf-mls-pq-ciphersuites` (version 06, July 2026) defines eleven suites, among them pure post-quantum ones with ML-DSA signatures. IANA code points are not assigned yet.
- OpenMLS 0.10.0-rc.2 implements the draft behind the feature `draft-ietf-mls-pq-ciphersuites`, with the libcrux crypto provider (the same formally verified ML-KEM and ML-DSA code we use, ADR 0003). It supports `MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65` with code point `0x0021`.
- Kemloop already uses ML-KEM-768, AES-256-GCM and ML-DSA-65 everywhere else (spec/01, spec/02).

## Decision

1. **Suite:** `MLS_192_MLKEM768_AES256GCM_SHA384_MLDSA65` (KEM ML-KEM-768, AEAD AES-256-GCM, hash SHA-384, signatures ML-DSA-65). Registered in spec/00 as Kemloop suite `0x0401`.
2. **Identity binding:** each member signs MLS messages with its **Kemloop identity key** (ML-DSA-65, the key behind its address). Its credential is an MLS basic credential whose identity is the 20-byte address. A key package, welcome or commit is accepted only if, for every member, `address = SHA-256(signature key)[0..20]` (spec/01). A member therefore cannot claim another person's address, and the MLS key is the key registered on chain in `x/identity`.
3. **Framing:** an MLS message travels inside a `KLCM` frame (`"KLCM" ‖ 0x01 ‖ 0x0401 ‖ kind ‖ MLSMessage`, kinds: key package, welcome, message), which is the content of an ordinary mailbox packet. Each recipient gets its own packet, encrypted to its one-time receive key.
4. **Versions:** OpenMLS `=0.10.0-rc.2`, `openmls_libcrux_crypto =0.5.0-rc.2` and `openmls_traits =0.7.0-rc.2`, pinned exactly. We move to the final 0.10 release when it is out, and to final code points when IANA assigns them (a new Kemloop suite id if the wire format changes).

## Alternatives considered

- **Hybrid suites (X-Wing: ML-KEM-768 + X25519, with Ed25519 signatures).** They keep classical security if ML-KEM were broken, but their signatures (Ed25519) are not post-quantum, so an attacker with a quantum computer could forge membership changes. The pure ML-DSA-65 suite matches the rest of the system. To be revisited if the IETF recommends hybrids for signatures.
- **A separate MLS signing key per device, certified by the identity key.** Needed for several devices per account (issue #39) and planned there; for one device per account it adds a certificate without changing what can be proven.
- **Waiting for OpenMLS 0.10 final.** The release candidate already has what we need, and conversations do not reach real users before the phase 2 testnet.

## Consequences

- Conversations are post-quantum for confidentiality and authenticity, with forward secrecy and post-compromise security from MLS.
- Key packages are large (more than 6 KB: an ML-DSA-65 key and signature and ML-KEM-768 keys); they travel as packets, not in QR codes.
- The draft suite may change before it is final; vectors in [spec/06](../../spec/06-conversations.md) (`conversations-v1.json`) pin the behaviour we depend on.
- A second copy of some libcrux crates (OpenMLS uses older versions) is in the build until OpenMLS updates; `cargo deny` warns about duplicates but does not fail.
