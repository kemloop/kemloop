# Open decisions

| # | Decision | Needed by phase | Current recommendation |
|---|---|---|---|
| 1 | License (MIT, Apache-2.0 or both) | 0 | Apache-2.0 (ADR 0004) |
| 2 | Chain: Cosmos SDK/CometBFT vs Malachite | 0 | Cosmos SDK v0.55 + CometBFT v0.40 (ADR 0001) |
| 3 | Hash: SHA-256 or SHA3-256 (plus BLAKE3 internally) | 0 | SHA3-256 in the protocol, BLAKE3 for fragments (ADR 0005) |
| 4 | Anti-spam deposit amounts and the stable reference unit | 3 | Set through simulation |
| 5 | Counting blocks without revealing who blocked whom | 3 | Research on-device counting or commitments |
| 6 | Payment privacy vs traceability | 4 | Public payments at first |
| 7 | Issuance schedule, development fund, seed nodes | 4 | Simulation + economic advice |
| 8 | Initial number of validators | 4 | 21–50, because of ML-DSA signature size |
| 9 | Legal entity | 5 | Non-profit foundation or association |
| 10 | Legal review: token, payments, nodes | 0, 2 and 4 | Mandatory before distributing any token |
| 11 | Pricing of the business and bot API | 4–5 | Set through simulation |
| 12 | Should bots pay more than people? | 3 | Decide with testnet data |
