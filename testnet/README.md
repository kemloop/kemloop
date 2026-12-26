# testnet/ — local networks and testnets

- Local network (phase 1): 4 ML-DSA validators and 5 mailbox nodes on one machine, started by scripts: `chain/scripts/localnet.sh` and `scripts/local-demo.sh` (`NODES`, `DOWN`), together in `scripts/phase1-gate.sh`. See [docs/phase1-gate.md](../docs/phase1-gate.md).
- Docker Compose for the same network, and container images: with the public testnet (phase 2).
- Load scenarios with the Shadow simulator (phase 2).
- Seed-node configuration for the public testnet (phase 2).
- Mailbox nodes on a Windows computer for phones on the same Wi-Fi: `scripts/local-nodes/`. See [docs/local-test.md](../docs/local-test.md).
