# PRP-0004: Rewards that rise when the network needs capacity

- Author: project lead (idea), maintainers (write-up and simulation)
- Status: accepted into the plan (2026-12-26); the open questions are settled before the phase 4 prototype
- Type: protocol, parameters
- Target: test tokens first; real rewards with mainnet in phase 5 (see [PLAN.md](../../PLAN.md) §4)

## Summary

When the network runs short of capacity, the reward for running a node goes up by itself, so that it becomes worth leaving a computer on. When there is too much capacity, it goes down. Nobody sets the price by hand.

**The rule can move the reward. It cannot create the money.** What nodes receive in a day never exceeds what customers paid plus a small release from a reserve. Without customers and without a reserve, the reward is zero, however much capacity is missing.

## Motivation

A fixed reward is either too high when computers are plenty or too low when they are missing. In the simulation, with few computers available and demand tripling, a fixed reward turned away customers' data every day for three years. The adaptive one ended the shortage after 67 days, and a computer went from earning $68 to about $269 a year at the peak (§6).

## Specification (draft)

### 1. Services

Each service has its own price, because a shortage of one is not a shortage of the others.

| Service | Who can offer it | Paid for | Paid by |
|---|---|---|---|
| Vault storage (PRP-0001) | Home computers, servers; phones as mini nodes (PRP-0002) | Each GB proven per period | Customers; reserve when there is a shortage |
| Message delivery (mailbox) | Home computers, servers | Fragments the network assigned to the node and it proved it held | A share of customers' payments; reserve |
| Bridges between homes | Computers and servers that can be reached | Being available, measured by random tests, up to a limit per node | The same as delivery |

Chatting stays free for people. Phones never act as bridges (PRP-0002).

### 2. The rule

Once per period (one day), for each service:

```text
use      = average over the last 7 days of min(1, capacity wanted / capacity proven)
           (wanted includes the orders that are waiting)
change   = 0.10 × (use / 0.60 − 1), kept between −1 % and +3 %
price    = min(price, 1.5 × what the customer pays per GB) × (1 + change)
price    = kept between 0.25 and 4 times the starting price
```

- **The target is 60% in use.** The free 40% covers sudden growth while more computers join.
- **It rises faster than it falls.** A shortage hurts people; paying a little too much for some weeks does not.
- **The change per day is limited**, so that nobody can move it with one day of false traffic, and node owners can plan.
- **The limit of 1.5 times** applies to services with customers. It is the main defense against fake demand (§4).

### 3. The money

```text
available = share of today's customer payments for this service + release from the reserve
release   ≤ 0.1 % of what is left in the reserve, per day, for all services together
paid      = min(price × work proven, available), shared in proportion to the work proven
```

- The simulation gives nodes 70% of what customers pay for the vault, and 10% more to message delivery **[A]**.
- **What customers pay follows the price of the nodes**, by at most 5% a month, so that a lasting shortage is paid by those who use the space and not by the reserve for ever.
- What is not needed goes to the reserve.
- The reserve can never be spent to the last coin: it pays less and less. It is not refilled with new tokens.

### 4. Cheating

| Attempt | Defense |
|---|---|
| **Fake demand:** paying oneself to store junk, so that the price rises | The network picks at random who stores each fragment, so an operator gets back only its share of the reward, and the reward is at most 1.5 times the payment. It loses money unless it holds about three quarters of all the capacity |
| **Fake messages** (free, so they cost nothing) | They cannot increase the money: free services share a limited daily amount. The need for capacity is measured with random tests between nodes and with traffic limited per account, not with the traffic a node says it carried |
| **A bridge that carries its own traffic** | Bridges are paid for being available, not per GB, since users choose their bridge |
| **Many fake nodes** | Work is paid by what is proven, so splitting it earns nothing extra. Full nodes post a deposit; new ones start with little work |
| **Switching off computers** to create a shortage | The operator loses what it switches off, and others join. It lost money in every simulated case |
| **Declaring capacity one does not have** | Only capacity proven by tests counts |

What stays open: with very few nodes, one operator can hold most of the capacity. **Until there are enough independent operators, the reserve must not add to the vault's reward** (the limit is 1 instead of 1.5). Who counts as independent cannot be proven, only made expensive.

### 5. Before there are customers

**Decided by the project lead on 2026-12-26: a fixed reserve (B) of 15% of all tokens** (open decision 20). The three options were:

| Source | For | Against |
|---|---|---|
| **A. Only customers** | Nobody's tokens lose value | No reward at all until people pay for the vault or the business services |
| **B. A fixed reserve set aside at the start** (chosen, 15% of all tokens) | Rewards from day one; the amount is known, public and never grows | It is part of the distribution: those tokens go to nodes and to nobody else. They are worth only what someone pays for them |
| **C. New tokens every year**, for example 5% | Rewards for ever, whatever customers pay | Everyone else's share shrinks: after five years at 5%, 100 tokens weigh what 78 did. The cost never ends, and it invites fake work |

**The reserve starts the network; it does not pay for it for ever.** Even if it always released the maximum, about 69% would be left after one year, 16% after five and 3% after ten. By then customers have to pay the nodes. If they do not, rewards fall to almost nothing and many computers leave. As in Bitcoin, the total is known and what is released shrinks over time, while the income from users has to take its place. Unlike Bitcoin, no tokens are created for it, and the reserve releases only what the rule needs.

**What 15% changes.** A reserve three times as large as the 5% first simulated does not raise the normal reward, because the rule releases only what is needed: the results are almost the same, and in every case at least 98% of it is left after five years. It makes the network able to stand a longer or larger shortage. The other 85% has to cover everything else at the start (development fund, testers, validators, seed nodes), whose shares are not decided (open decision 7).

In B and C the reward is paid in tokens. **They turn into money only if somebody wants to buy them**, and that depends on real use, not on the rule.

### 6. What the simulation shows

Full tables: [`adaptive-rewards.md`](../../sim/economics/results/adaptive-rewards.md). All inputs are assumptions **[A]**: how many people own a computer they could leave on, what they want to earn, a constant token price of $0.01.

- **Shortage with few computers available:** 67 days with data turned away, against all 1,095 with a fixed reward. On the worst day 44% of the space customers want is missing. The rule shortens a shortage; it does not prevent it.
- **Shortage with many computers available:** the fixed reward did slightly better (15 days against 21), because it had been paying for computers that were not needed.
- **Demand falls to a third:** the reward goes down to $7 per TB and month, and computers leave without interrupting the service.
- **Steady growth:** a computer that lends 500 GB earns about $35 a year for storage and $4 for delivery, before electricity.
- **No customers:** about $4 a year per computer, all from the reserve. Without a reserve, nothing.
- **Customers pay more in a shortage:** from $30 to $55 per TB and month in the hardest case, a year later.

### 7. Privacy

- Rewards are paid to a wallet, and payments on the chain are public. A node's network key can be tied to its IP address, so **the chain must never show which node earned a payment**. How to prove work without publishing the node is open, and has to be solved together with the privacy plan ([PRP-0003](PRP-0003-metadata-privacy.md)).
- The reward goes to a wallet of its own, not to the chat account.

### 8. Changing the rule

Every number above is a chain parameter with public limits. Changes go through governance with a delay, and no single person can raise the release from the reserve.

## Compatibility and migration

Nothing exists yet that has to migrate. It needs `x/mailbox` and `x/storage`. The mini nodes of PRP-0002 use the vault's price from this rule; the reserve can add to customers' payments within the limits above.

## Alternatives considered

- **Fixed reward.** Simple; fails when computers are scarce.
- **An auction** in which each node asks its price. Finds the price faster, but it is hard to understand for someone who only wants to leave a computer on, and large operators can coordinate.
- **Raising the reward without limits until the shortage ends.** What the idea suggests at first. It pays whoever creates the shortage, and empties the reserve.
- **Ethereum's rule for fees** (EIP-1559) also moves a price towards a target of use, by up to 12.5% per block. Studies show that it can be manipulated when the change is fast and one party can influence the measurement ([Azouvi and others](https://arxiv.org/abs/2304.11478)). Hence the slow steps and the seven-day average.

## Open questions

- Source and size of the first rewards: **decided**, a fixed reserve of 15% of all tokens (§5).
- **[O]** How validators are paid. The reserve is for nodes; the first simulation paid validators with new tokens (open decision 7).
- **[O]** Proving a node's work without revealing which node it was (§7).
- **[O]** How to measure the need for bridges and free messages, so that nobody can fake it cheaply.
- **[O]** When there are "enough independent operators" for the reserve to add to the vault's reward.
- **[A]** All numbers of §2 and §3, to be set again with testnet data (simulation v2, phase 4).
