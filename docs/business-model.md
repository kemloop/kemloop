# Business model

Status: **draft** (2026-12-13). Summarises the original design document and later proposals. Economic parameters are open until the phase 4 simulation (see [open-decisions.md](open-decisions.md)).

## Principles

- Chatting with family and friends is **free**.
- The network has no owner; node operators earn for work they prove (storage, retention, relaying).
- The token has real use from launch; there is no public token sale.

## Sources of income

| Source | Who pays | Who earns | Phase | Status |
|---|---|---|---|---|
| Mailbox delivery fees (small payment locked on send, released against retention proofs) | Senders | Mailbox node operators | 4 | Planned |
| First-contact anti-spam deposits (forfeited only by spammers) | Unknown senders | Recipients / network | 3–4 | Planned |
| Business and bot API (scoped keys, signed webhooks) | Companies | Project / operators | 4–5 | Planned |
| Business nodes (dedicated capacity, service levels) | Companies | Operators | After 5 | Planned |
| **Encrypted vault**: long-term, end-to-end encrypted storage of a user's files on network nodes; open choice between making automatic download a paid feature (option A) or keeping it free and charging for backup and longer retention (option B), see PRP-0001 §8 | Users who want backup or space off the phone | Vault node operators (and plan operators) | 4 (prototype), 5 (paid launch) | **Proposed**, [PRP-0001](proposals/PRP-0001-encrypted-vault.md) |

## Open points

- Prices, fees and issuance: set by the economic simulation (phase 1 v0, phase 4 v2).
- Paying in ordinary money (plans in the app) as well as in the token, for the vault and the business API.
