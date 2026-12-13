# client-core

What a Kemloop client does, shared by the command-line tool and, later, the app (through flutter_rust_bridge).

Today (phase 1):

| Item | Where |
|---|---|
| Account in a directory: ML-DSA-65 identity, one-time ML-KEM-768 receive keys, kept attestations | `Account` |
| Send: encrypt to the recipient's receive key, fragment for the current network, sign the receipt, place fragments on mailbox nodes | `Account::send` |
| Collect: check the receipt is for this account, fetch any k fragments, open, **delete the receive key** (forward secrecy), sign and confirm a `collected` attestation | `Account::collect` |

Account directory:

```text
identity.klik            identity secret key (KLIK), mode 0600
receive/<fp>.klsk        receive secret keys, named by fingerprint, mode 0600; deleted after use
attestations/<id>.klat   collected attestations, kept for submission to the chain
```

Planned: signed receive-key batches on the chain (spec/01 §3), OpenMLS conversations (phase 2), light verification of the chain, wallet (phase 4), encrypted key storage (recovery).

Test: `tests/send_collect.rs` (two accounts, three local nodes).
