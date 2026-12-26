# Open decisions

| # | Decision | Needed by phase | Current recommendation |
|---|---|---|---|
| 1 | ~~License~~ | 0 | **Decided 2026-12-13: Apache-2.0** (ADR 0004) |
| 2 | ~~Chain~~ | 0 | **Decided 2026-12-13: Cosmos SDK v0.55 + CometBFT v0.40** (ADR 0001) |
| 3 | ~~Hash~~ | 0 | **Decided 2026-12-13: SHA3-256 in the protocol, BLAKE3 for fragments** (ADR 0005) |
| 4 | Anti-spam deposit amounts and the stable reference unit | 3 | Set through simulation |
| 5 | Counting blocks without revealing who blocked whom | 3 | Research on-device counting or commitments |
| 6 | Payment privacy vs traceability | 4 | **Decided 2026-12-26: public payments** (wallets, amount and time), never the IP address or place of who pays or is paid. Rules in [PRP-0003](proposals/PRP-0003-metadata-privacy.md) §5 |
| 7 | Issuance schedule (validators), development fund, seed nodes: how the 85% of the tokens outside the reserve for nodes is shared (decision 20) | 4 | Simulation + economic advice |
| 8 | Initial number of validators | 4 | 21–50, because of ML-DSA signature size |
| 9 | Legal entity | 5 | Non-profit foundation or association |
| 10 | Pricing of the business and bot API | 4–5 | Set through simulation |
| 11 | Should bots pay more than people? | 3 | Decide with testnet data |
| 12 | Address length (20 or 32 bytes) and derivation shared with Cosmos SDK | 1 | **Derivation decided** (ADR 0007: Cosmos SDK, 20 bytes); longer addresses revisited if the SDK allows |
| 13 | Binary encoding of receipts and attestations | 1 | **Decided**: fixed big-endian layouts ([spec/03](../spec/03-packets-and-receipts.md)) |
| 14 | Encrypted vault: what is free and what is paid | 4 | **Decided**: mixed model (free automatic download of small files; paid large files, backup, retention beyond 72 h); threshold to set; [PRP-0001 §8](proposals/PRP-0001-encrypted-vault.md) |
| 15 | Token name, denomination and chain IDs | 2 | Placeholders in code: `utkem` (display `tkem`), `kem` prefix, `kemloop-local-1`; decide before the public testnet |
| 16 | Who may submit attestation batches, and what a batch unlocks | 4 | Any account in phase 1; decide with `x/mailbox` |
| 17 | How devices in different homes reach each other, and who runs the bridges | 2 | How: accepted in [ADR 0014](adr/0014-chat-between-homes.md), through the public bridges of the iroh project, only for test versions. **Still open:** who runs the bridges for a public launch (the project, volunteers or both), since the public ones have no guarantee and are for development and hobby use. More pressing with [ADR 0016](adr/0016-open-network.md): all traffic outside the own Wi-Fi passes through them |
| 18 | Mini nodes on phones: rewards as vault space first, or as money from the start | 4 | **Decided 2026-12-26: money from the start**, once real payments exist ([PRP-0002](proposals/PRP-0002-mini-node.md) §5) |
| 19 | Where the first public test chain runs without paying for servers | 2 | One validator on a computer of the project, with its summary published in a branch of the repository ([ADR 0015](adr/0015-network-explorer.md)) |
| 20 | Where node rewards come from before there are paying customers | 4 | **Decided 2026-12-26: a fixed reserve of 15% of all tokens**, set aside at the start, released little by little and never refilled with new tokens ([PRP-0004](proposals/PRP-0004-adaptive-rewards.md) §5) |
| 21 | How to mark an assistant that acts in the name of a person | 3 | Mark it as a bot |
| 22 | How the network decides changes: votes by tokens (what the chain has today), by nodes, or both; majority and delay | 5 | Decide before genesis. With votes by tokens alone, those who hold more decide more |
| 23 | Business zones: own node from the start, or hosted by default with the option to move | 6 | Hosted by default: simpler for organizations without technical staff |
