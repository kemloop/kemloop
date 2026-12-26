# ADR 0015: The network explorer is a page of the website that reads a summary file

Status: **accepted** (2026-12-26, project lead, who approved publishing the page)

## Context

The project lead asked for a page like the explorers of other networks (Etherscan), to see the chain, count transactions, failures and reports, and improve the app with them. Payments are public: which wallet paid which, when and how much ([PRP-0003](../proposals/PRP-0003-metadata-privacy.md)). What must never appear is the IP address or the location of a person.

Three facts limit it today:

- The chain runs only in local tests. There is no public network and no real transaction. The app does not use the chain: chats go through the mailbox nodes, and payments are not built yet.
- There is no budget for servers.
- The chain signs with ML-DSA-65, which existing explorers do not know.

## Decision

1. **`kemloop.com/scan`** is one more static page of [`site/`](../../site/), without dependencies.
2. **The page reads one file, `scan-data.json`, and never talks to a node.** [`chain/scripts/scan.py`](../../chain/scripts/scan.py) writes that file next to a node, from its RPC. The RPC stays closed, because its `net_info` method gives the IP address of every connected node.
3. **What the file has:** height, validators, latest blocks, number of transactions and failures, and the latest 200 transactions with type, time, hash and result. Payments also have both wallets and the amount. Other transactions carry no account. It has no IP address, node name, region or full error text.
4. **Without the file, the page says that the chain is not public yet.** It never shows sample data.
5. **A search happens in the browser**, over the file, and travels after the `#` of the address, so no server learns which wallet a visitor looks at.
6. **The app part uses only what is already public:** downloads of the releases and bug reports, both on GitHub. The app sends nothing by itself. A user who wants to help copies the recent activity and reports it.

## Alternatives considered

Checked on 2026-12-26 in each repository **[V]**:

| Explorer | License | State | Why not now |
|---|---|---|---|
| [Ping.pub](https://github.com/ping-pub/explorer) | GPL-2.0 text in `LICENSE` | Active (last change 2026-12-14) | Reads a public RPC and REST API from the browser, which we do not have and do not want to open. Builds validator addresses only for Ed25519 keys. Loads Google Fonts and asks CoinGecko and ping.pub, which the website promises not to do, and lists an advertising package among its dependencies |
| [Big Dipper 2.0](https://github.com/forbole/big-dipper-2.0-cosmos) with [Callisto](https://github.com/forbole/callisto) | Apache-2.0 and MIT | No changes since April and June 2024 | Needs a server with an indexer and a database |
| [Big Dipper 1](https://github.com/forbole/big-dipper) | Apache-2.0 | No changes since 2021 | Abandoned, and needs a server |

- **Opening the RPC of a node to the page.** Fully live and searchable, but it exposes the addresses of the nodes unless a proxy filters it, and it lets anyone load a home computer.

This replaces, for now, the plan of adapting Ping.pub (PLAN.md). To be looked at again when a public network has its own RPC nodes.

## Consequences

- The explorer costs nothing and works from a computer behind a home router.
- It shows the latest 200 transactions, not the whole history, and is as recent as the last file. The page shows the time of the latest block and warns when there are no new ones.
- Whoever publishes the file could change it. It is a window, not a proof: to verify the chain, run a node.
- Failures are counted over the latest 5,000 transactions. Beyond that, the script needs a small index of its own.
- Transactions refused before entering a block leave no trace in the chain, so they are not counted.
- Public payments show each wallet's history to everyone. The page makes that easy to see, and says so.

## What is missing for live data

1. **A chain that stays on.** At no cost: one validator on a computer of the project. It stops when that computer is off. `kemloopd` type-checks for Windows, but has not been run there.
2. **A place for the file.** At no cost: a branch of the repository that only holds it, read from `raw.githubusercontent.com`, which allows other sites to read it and keeps copies for 5 minutes. The page then needs that address in `DATA` ([`scan.js`](../../site/scan.js)) and in the `connect-src` of [`scan.html`](../../site/scan.html).
3. **Something that uses the chain.** Until the app has payments or registers identities, only our own tests will appear.
4. **The conditions for opening the chain** in [chain-deployment.md](../chain-deployment.md) §2.1.
5. **The number of mailbox nodes**, once a node can count those that answer.
