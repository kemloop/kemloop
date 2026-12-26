# ADR 0017: Wallets and rewards are tried out on a test chain kept by one computer

Status: **accepted** (2026-12-26). The project lead asked to try payments and rewards in the app, with a chain and a record of its errors, and set the wallets, the public payments and the 15 % fund; the maintainers chose how

## Context

Payments and rewards exist only on paper and in simulations ([PRP-0004](../proposals/PRP-0004-adaptive-rewards.md) has the rule for rewards). The project lead wants to use them now, on a computer and a phone, before anything has value. The limits are the usual ones: no paid servers, no addresses copied by hand, and nothing that says where people are. The chain (ADR 0001) runs only as a local network of four validators, started from a terminal.

## Decision

1. **Test coins only.** The coin is `TKEM`. It has no value, cannot be bought or sold, and every screen that shows it says so. Nothing of this chain carries over to a later one.
2. **One computer keeps the chain.** The Windows app carries `kemloopd` and runs it as a separate program with a single validator. One button in "My node" turns it on, and afterwards it starts with the app. It listens only on that computer (random ports on `127.0.0.1`), and it ends when the app ends.
3. **Other devices reach it through that computer's node**, with a new mailbox request, `Chain` (`0x0B`, [spec/05 §11](../../spec/05-mailbox-protocol.md)). The app finds the node by itself. The chain's own network and RPC ports are never opened, because they give away IP addresses.
4. **Wallets are not the chat account.** A wallet has its own ML-DSA-65 key, made on the device with one touch. A person can have several and change between them. Its link (`https://kemloop.com/pay#kem1…`) differs from a contact's, so that nobody pays a chat account by mistake.
5. **Payments are public**: which wallet paid which, when and how much. IP addresses and places are never part of a payment. The app does not react by itself to a payment, so sending coins to someone tells nothing about them.
6. **The reward fund is 15 % of all coins**, set aside when the chain starts. The supply is fixed at 1,000,000,000 TKEM and no coin is created later (inflation is 0). Coins for trying out payments come from the rest.
7. **The reward follows PRP-0004** (`x/rewards`): it goes up when more nodes are wanted than there are, at most 3 % per period, and down at most 1 %; it stays between a quarter and four times the starting price; the fund releases at most 0.1 % per period. **A period lasts five minutes instead of a day**, so that a change can be seen in an afternoon.
8. **Demand is set by hand.** Whoever keeps the chain says how many nodes the network needs. In a real network this has to be measured.
9. **Errors are kept in a list** on the computer that keeps the chain: transactions that were not accepted, test coins that could not be given, and failures of the program. The list has the chain's code and its reason, without wallets, amounts or places. The user can copy or delete it; the app never sends it.

## What the test does not prove

- **A node proves only that it is on.** Its wallet reports once per period, and one person with many wallets can report many nodes. Paying for storage needs the proofs of retention of `x/mailbox` (phase 4). With coins of no value this harms nobody; with real ones it would empty the fund.
- **One validator is not a decentralized chain.** The computer that keeps it can stop it, delete it, or start another. It cannot spend from the wallets of others, because it does not have their keys.
- The amounts (starting price, limits, 100 TKEM per gift) are for trying things out, not a proposal.

## Alternatives considered

- **A public test network with several validators.** Better proof, but it needs computers that are always on. The same module and wallets will run on it.
- **Simulating balances inside the app.** Less work, but it would test screens and not payments, and there would be no real errors to find.
- **Opening the chain's RPC to phones.** Its answers include the IP addresses of nodes, and the ports would have to be opened on the router.
- **CosmJS, or a wallet from another project.** None signs with ML-DSA-65 today **[A]**.
- **Using the chat account as wallet**, as `kemloopd` allows. Payments are public, so they would show who chats with whom.

## Consequences

- Payments work only while the computer that keeps the chain is on, with Kemloop open and its node on. Balances and keys stay when it is off.
- **Moving coins between one's own wallets is public and relates them.** The app says it where it offers it. The wallet that collects rewards is visibly the wallet of someone with a node.
- The node through which a payment goes sees which device sent it as a peer id, without its IP address when it comes from outside the own network (ADR 0016).
- The keys of the wallets are files in the app's private storage, without encryption by the system, as those of the account. Losing the device loses its wallets: they have no backup yet.
- Anyone in the open network can find the test chain and use it. Gifts are limited to 60 per hour, and only for wallets with less than 10 TKEM. The app stays on the first chain it finds and asks before using another.
- The Windows installer grows by about 25 MB. The Android app does not carry the chain.
- Old blocks are deleted after about a day; transactions stay in the index.
- Before coins have value: proofs of work done, several independent validators, wallet backup, and an external audit.
