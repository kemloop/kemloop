# ADR 0009: Device keys certified by the identity key

Status: **accepted** (proposed 2026-12-17 by the maintainers; accepted 2026-12-17 by the project lead)

## Context

Phase 2 needs several devices per account (issue #39): a phone and a laptop, or a new phone next to the old one. Until now every member of a conversation signed with the account's identity key (ADR 0008), so using a second device meant copying the identity key to it. A copied identity key cannot be withdrawn from one device without replacing the whole identity, and every copy is one more place it can be stolen from.

## Decision

1. **Device keys.** Each linked device has its own ML-DSA-65 key. The account's identity key signs a **device certificate** (`KLDC`, spec/01 §6): `"KLDC" ‖ 0x01 ‖ 0x0101 ‖ account key ‖ device key ‖ issued_at ‖ signature`, signature by the identity key under the context `kemloop/device/v1`. The identity key itself does not need to leave the device that created it.
2. **Conversations.** A device is its own MLS member (its own leaf). Its basic credential is either the 20-byte address (the identity key signs, as in ADR 0008) or its device certificate (the device key signs). The binding rule of spec/06 §2 accepts a certificate only if it verifies and certifies the leaf's signature key; the member's account is the certificate's account. Messages from any device of an account are shown as from that account. Members list accounts; `devices()` lists each device.
3. **Unlinking.** Any member device can remove one device (`unlink`) with an MLS commit: the other devices of the account stay, and the removed device cannot read anything sent afterwards. Removing an account removes all its devices.
4. **Linking flow (`kemloop device`; the app will do the same).** The new device creates its key and shows a QR code with the key's fingerprint; the device holding the identity key receives the full key (as a file or packet), checks it against the scanned fingerprint, issues the certificate and adds the new device to the account's conversations.

## Alternatives considered

- **Copying the identity key to every device.** Simple, but a lost device can only be cut off by replacing the identity, and the identity key is exposed on every device.
- **One MLS leaf per account, shared by all devices.** Devices would have to share MLS state and secrets, which MLS does not support safely; removing one device would not be possible.
- **A new MLS credential type (for example X.509).** Heavier to parse and specify; a basic credential carrying our own certificate keeps one format that the chain can also check.

## Consequences

- A device's key packages are about 7 KB larger (the certificate travels in the credential).
- Revocation of a certificate outside conversations (for example on chain, so that receipts and attestations signed by a lost device are refused) comes with `x/identity` devices in phase 3. Until then, unlinking works conversation by conversation.
- Receipts and attestations are still signed by the account's identity key; a device that signs them with its own key is a phase 3 item.
- spec/06 §2 and its vectors cover device credentials; `device-v1.json` pins the certificate format and is checked byte for byte by the chain's Go code.
