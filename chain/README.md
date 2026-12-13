# chain/ — the chain

A **Cosmos SDK v0.55** application with **CometBFT v0.40** consensus and **ML-DSA-65** keys for accounts and validators (ADR 0001). It is generated in phase 1 with the official Cosmos SDK scaffolding, and these modules are added:

| Module | What it stores | Phase |
|---|---|---|
| `x/identity` | Address, ML-DSA signing key, batch of one-time ML-KEM keys, devices, revocation | 1 → 3 |
| `x/attestations` | Merkle roots of delivery and collection attestations | 1 |
| `x/mailbox` | Payment locked per delivery, node bonds, payouts against proofs of retention, slashing | 4 |
| `x/antispam` | First-contact deposit, green/yellow/red levels, burn or node fund | 3 |
| `x/credentials` | Digests and revocation of W3C VC 2.0 credentials | 3 |
| `x/roots` | Signed account level (never the evidence), vouches, recovery guardians | 3 |

Standard modules reused: auth, bank, staking, slashing, distribution, gov, consensus, feemarket.

Genesis: `consensus_params.validator.pub_key_types = ["ml_dsa_65"]`. No IBC at first (relayers cannot relay ML-DSA signatures yet).
