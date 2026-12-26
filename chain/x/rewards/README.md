# x/rewards — what nodes earn

Pays nodes from a fixed fund, with a price that rises when the network needs more nodes and falls when it has plenty ([PRP-0004](../../../docs/proposals/PRP-0004-adaptive-rewards.md)). **It runs only on the test chain** of the app ([ADR 0017](../../../docs/adr/0017-test-chain-in-the-app.md)).

## How it works

Time is cut in periods. During one, each node sends `MsgReport` once. When the period ends (`EndBlock`), the module:

1. compares the nodes wanted with the nodes that reported, and moves the price by the average of the last 7 periods;
2. pays the new price to every wallet that reported, or less if the period's budget does not reach.

A chain that was off does not pay for the periods it missed.

| Parameter | Test chain | Meaning |
|---|---|---|
| Period | 5 minutes | PRP-0004 has one day |
| Starting price | 10 TKEM | Per node and period |
| Target use | 60 % | Nodes wanted over nodes that reported |
| Change | up to +3 %, down to −1 % | Per period |
| Range | 0.25 to 4 times the starting price | |
| Budget | 0.1 % of what is left in the fund | Per period |

The rule is in [`types/rule.go`](types/rule.go), without state, so that it can be compared with the simulation. The fund is the module's own account: genesis gives it 15 % of all coins, and nothing refills it.

## Messages

| Message | Who | What |
|---|---|---|
| `MsgReport` | Any wallet, once per period | "My node was on." **It is not proven**: `x/mailbox` will bring proofs of retention |
| `MsgSetWanted` | The operator named in genesis | How many nodes the network needs, to try the rule out |

`kemloopd q rewards --help` lists the queries. The end-to-end checks are in [`app/rewards_test.go`](../../app/rewards_test.go) and [`crates/payments/tests/chain.rs`](../../../crates/payments/tests/chain.rs).
