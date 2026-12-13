# x/identity

Binds each account address to the ML-DSA-65 key that controls it, and publishes the ML-KEM-768 **receive keys** that others encrypt to. Specification: [spec/01](../../../spec/01-identities-and-addresses.md).

## State

| Key | Value |
|---|---|
| `0x00` | `Params` |
| `0x01 ‖ address(20)` | `Identity` |

`Identity` (see `proto/kemloop/identity/v1/identity.proto`):

| Field | Meaning |
|---|---|
| `address` | `kem1…`; always `SHA-256(verifying_key)[0..20]` ([ADR 0007](../../../docs/adr/0007-addresses.md)) |
| `verifying_key` | Raw ML-DSA-65 public key, 1952 bytes |
| `receive_keys` | KLPK-encoded ML-KEM-768 keys (`"KLPK" ‖ 0x01 ‖ 0x0001 ‖ ek`, 1191 bytes each) |
| `registered_height` | Block of registration |
| `revoked` | Set by `MsgRevoke`; permanent |

## Messages

| Message | Signer | Rules |
|---|---|---|
| `MsgRegister{owner, verifying_key, receive_keys}` | `owner` | Key is 1952 bytes and hashes to `owner`; not registered before; receive keys valid (below) |
| `MsgSetReceiveKeys{owner, receive_keys}` | `owner` | Identity exists and is not revoked; replaces the whole list |
| `MsgRevoke{owner}` | `owner` | Identity exists and is not revoked; drops the receive keys |
| `MsgUpdateParams{authority, params}` | governance module account | `1 ≤ max_receive_keys ≤ 512` |

A receive key is valid when it has the KLPK prefix, the right length, and passes the FIPS 203 encapsulation-key check (Go `crypto/mlkem`). Duplicates in one list are refused. The list holds at most `max_receive_keys` keys (default 16).

The transaction is signed by the owner, so the chain already knows the owner holds the private key; the full verifying key is stored so that anyone can check the owner's receipts and attestations offline.

Events: `kemloop.identity.registered`, `kemloop.identity.receive_keys_set`, `kemloop.identity.revoked`, with the `address` and the number of keys.

## Queries

`Identity(address)`, `Params()`. CLI: `kemloopd q identity identity <kem1…>`, `kemloopd q identity params`.

## Limits of phase 1

- No key rotation: an address stays bound to its first key. Rotation, devices and one-time key batches with consumption tracking come in phase 3, with the recovery layers.
- Revocation cannot be undone; a compromised identity starts over with a new address.
- No fee or deposit beyond gas; the anti-spam deposit is phase 3.
