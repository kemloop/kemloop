# Business model

Status: **draft** (2026-12-13). Summarises the original design document and later proposals. Economic parameters are open until the phase 4 simulation (see [open-decisions.md](open-decisions.md)).

## Principles

- Chatting with family and friends is **free**.
- The network has no owner; node operators earn for work they prove (storage, retention).
- The token has real use from launch; there is no public token sale.

## Sources of income

| Source | Who pays | Who earns | Phase | Status |
|---|---|---|---|---|
| Mailbox delivery fees (small payment locked on send, released against retention proofs) | Senders | Mailbox node operators | 4 | Planned |
| First-contact anti-spam deposits (forfeited only by spammers) | Unknown senders | Nobody (burned) or the fund for nodes, never the person who blocks | 3–4 | Planned |
| Business and bot API (scoped keys, signed webhooks) | Companies | Project / operators | 4–5 | Planned |
| Business accounts, secure zones and business nodes (own or hosted), with support and integrations | Companies | Project / operators | 6 | Planned |
| **Encrypted vault**: long-term, end-to-end encrypted storage of a user's files on network nodes; mixed model decided: small files download automatically for free; large-file automatic download, vault backup and retention beyond 72 h are paid (PRP-0001 §8) | Users who want backup or space off the phone | Vault node operators (and plan operators) | 4 (prototype), 5 (paid launch) | **Proposed**, [PRP-0001](proposals/PRP-0001-encrypted-vault.md) |
| **Mini node**: extra encrypted copies of vault files kept on users' phones while charging on Wi-Fi. A share of what vault customers pay, in the token; cents to a few dollars per phone and year with today's assumptions | Vault customers | Users who lend space | 4 (prototype), 5 | **Proposed**, [PRP-0002](proposals/PRP-0002-mini-node.md) |

## Open points

- Prices, fees and issuance: set by the economic simulation (phase 1 v0, phase 4 v2).
- Node rewards that rise when capacity is missing, and where the money comes from before there are customers: [PRP-0004](proposals/PRP-0004-adaptive-rewards.md).
- Paying in ordinary money (plans in the app) as well as in the token, for the vault and the business API.
