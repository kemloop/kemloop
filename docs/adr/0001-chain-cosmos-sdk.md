# ADR 0001: Chain built on Cosmos SDK v0.55 and CometBFT v0.40

Status: **accepted** (2026-12-13, project lead)

## Context
The network needs a lightweight chain for identities, attestations, payments and deposits, with finality in seconds and post-quantum signatures. Since v0.55, Cosmos SDK with CometBFT v0.40 supports ML-DSA-65 for accounts and for validator consensus keys.

## Decision
Build the chain as a Cosmos SDK application with custom modules in `chain/x/`: identity, attestations, mailbox, antispam, credentials, roots. Enable `ml_dsa_65` in `consensus_params.validator.pub_key_types` from genesis and use ML-DSA accounts only.

## Alternatives
- Malachite (Rust, Apache-2.0): alpha and not audited; staking, payments and governance would have to be written.
- Custom chain: rejected because of cost and risk.

## Consequences
- Two languages: Go for the chain, Rust for the client and mailbox node.
- IBC does not work with ML-DSA consensus keys yet: bridges are postponed.
- ~3.3 KB signatures: a small validator set at first and attestations batched in Merkle trees.
