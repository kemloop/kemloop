# sim/economics — economic simulation v0

A first model of what running Kemloop costs and what pays for it. It answers rough questions only: which costs dominate, how many mailbox nodes and how much chain data a given number of users needs, and how much of the operators' income comes from fees rather than token issuance. **No parameter is decided from these numbers.** Version 2 (phase 4) adds payments, bonds, slashing and a market for node capacity.

```sh
python3 sim/economics/run.py                                        # writes results/
python3 -m unittest discover -s sim/economics -p 'test_*.py'        # checks of the model
```

Plain Python 3, no dependencies, deterministic: CI regenerates `results/` and fails if it differs from the committed files.

## Files

| File | What it is |
|---|---|
| `model.py` | The model: one step per day; policies (traffic, nodes, chain, revenue, issuance) read the state, then the state is updated once, as in cadCAD |
| `mini_node.py` | What a phone or a home computer could earn by lending space ([PRP-0002](../../docs/proposals/PRP-0002-mini-node.md)) |
| `adaptive_rewards.py` | Rewards that follow the need for capacity, shortages and cheating ([PRP-0004](../../docs/proposals/PRP-0004-adaptive-rewards.md)); checks in `test_adaptive_rewards.py` |
| `scenarios.py` | The five scenarios (inputs only) |
| `run.py` | Runs every scenario, writes `results/<scenario>.csv`, `results/summary.md`, `results/mini-nodes.md` and `results/adaptive-rewards.md` |
| `test_model.py` | Determinism, token conservation, growth, monotonic responses |
| `results/` | Committed output |

## Assumptions

Every input is an assumption **[A]**. Protocol constants come from the code: ML-DSA-65 signature 3309 bytes, receipt 5419 bytes, envelope overhead 1111 bytes, retention at most 72 h, Reed-Solomon 12 of 20 on five nodes.

| Input | Base value | Why |
|---|---|---|
| Users | 1 000 at launch, logistic to 1 000 000, rate 2 per year | Word-of-mouth growth of a family messenger |
| Files per user per day | 3, mean 1.5 MB | Photos and voice notes; text goes through MLS (phase 2) and is small |
| Chat messages per user per day | 40 × 2 KB | Counted in bandwidth only |
| Time to collect | 4 h on average; 3 % never collected (held 72 h) | Phones online most of the day |
| Mailbox node | 2 TB disk (half used), 20 TB/month egress, $40/month, $0.01/GB egress | Small VPS or home server |
| Validators | 21, $300/month each (validator, sentry, backups), 6 s blocks | Small set because of signature size (PLAN.md §2.1) |
| Chain transactions | 0.05 per user per day, about 8.8 KB each | Identity updates, attestation batches, payments |
| Delivery fee | $0.00002 per file | About one cent per 500 files |
| Transaction fee | $0.002 | |
| Vault plan (PRP-0001) | 3 % of users at $2/month; 70 % to node operators | Mixed model decided for PRP-0001 §8 |
| Token | 10^9 supply, 5 %/year issuance, $0.01 constant, half to nodes | Placeholder; the token price is not modelled |
| Lending space (`mini_node.py`) | 50 GB kept per vault plan, stored twice over; data proven 80 % of the time on phones, 90 % on home computers; 10 % of users lend 5 GB from a phone | Guesses, to be replaced by the measurements of PRP-0002. The market price is Storj's published rate |
| Computers at home (`adaptive_rewards.py`) | 5 % of users own one they could leave on (1.5 % in the cases with few); half of them want at least $60 a year to lend 500 GB, $15 to deliver messages; 3 % of those convinced join each day; demand falls 0.8 % when the price rises 1 % | Guesses, to be replaced by testnet data |
| Reserve | $1 500 000, 15 % of the tokens at $0.01 | Share decided by the project lead (PRP-0004 §5); the token price is a placeholder. Bridges are counted with message delivery, by traffic |

The scenarios change a few of these: `small` (50 000 users, 7 validators), `large` (10 million users, 50 validators), `issuance-only` (no fees, no vault), `slow-collection` (24 h to collect, 20 % never collected).

## What v0 shows

From `results/summary.md`:

1. **Chain data is the first scaling cost, and it does not depend on users.** ML-DSA-65 commit signatures add about 1 GB per day with 21 validators (about 375 GB per year) before any transaction. With 50 validators it is about 900 GB per year. Pruning, a small validator set and batched attestations (spec/04 §2) are needed, as PLAN.md expected.
2. **Mailbox storage is cheap; bandwidth sets the number of nodes.** Files are collected within hours, so a million users keep under 2 TB on the nodes; node count follows egress (22 nodes for a million users in the base case).
3. **Fees and vault plans alone cover the mailbox nodes' costs from roughly 15 000 users** (profit without issuance turns positive in year 2 of `small` and `base`), but issuance stays most of the operators' income until several hundred thousand users: under 5 % comes from fees in year 2 of the base case, 60 % with a million users, more than 90 % with ten million.
4. **Validators do not cover their costs with fees** at these prices in any scenario except `large` in year 5. Transaction fees, the validator count or the validators' share of fees must change; this is an input to phase 4.
5. **Without fees and vault plans nodes lose money without issuance** (`issuance-only`), which is what the phase 4 gate must rule out.

## Not modelled yet

The token price and its feedback on issuance; payment for bandwidth versus storage; competition between nodes; attacks (spam, Sybil nodes; see `sim/antispam` and `sim/roots`, phase 3); the encrypted vault's storage cost (only its revenue is counted); taxes and legal costs.
