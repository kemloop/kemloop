# ADR 0015: The network explorer is a page of the website that reads a summary file

Status: **accepted** (2026-12-26, project lead, who approved publishing the page). Real data since 2027-01-01, see the [last section](#real-data-2027-01-01), which replaces points 2, 3 and 4 of the decision

## Context

The project lead asked for a page like the explorers of other networks (Etherscan), to see the chain, count transactions, failures and reports, and improve the app with them. Payments are public: which wallet paid which, when and how much ([PRP-0003](../proposals/PRP-0003-metadata-privacy.md)). What must never appear is the IP address or the location of a person.

Three facts limit it today:

- The chain runs only in local tests. There is no public network and no real transaction. The app does not use the chain: chats go through the mailbox nodes, and payments are not built yet.
- There is no budget for servers.
- The chain signs with ML-DSA-65, which existing explorers do not know.

## Decision

1. **`kemloop.com/scan`** is one more static page of [`site/`](../../site/), without dependencies.
2. **The page reads one file, `scan-data.json`, and never talks to a node.** `chain/scripts/scan.py` writes that file next to a node, from its RPC. The RPC stays closed, because its `net_info` method gives the IP address of every connected node.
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

## Real data (2027-01-01)

The test chain now lives in the Windows app ([ADR 0017](0017-test-chain-in-the-app.md)), and the app pays with it. The project lead asked for its payments on the page, knowing that the page also tells **when the computer that keeps the chain is on**.

1. **A scheduled task of GitHub Actions asks for the payments.** [`scan.yml`](../../.github/workflows/scan.yml) runs every 15 minutes, at no cost, and builds [`crates/scan`](../../crates/scan/). Nothing new runs on the computer of the chain, which holds no GitHub key, and no port is opened.
2. **It asks as a phone does**, through the public bridges ([ADR 0016](0016-open-network.md)), with the questions that the app already uses. Each answer lists the payments of one wallet. Every test coin comes from the account that gives them, so following the payments from that account reaches every wallet. This works with the published app 0.9.0.
3. **The file goes to the branch `scan-data`**, one commit that is replaced each time, and the page reads it from `raw.githubusercontent.com`. If the computer is off, the file stays as it was and the page says when the last answer was.
4. **Only the node of the project counts.** Anyone can keep a test chain and give it any id, so the task has the SHA-256 of the peer id of that node (`SCAN_NODE`) and ignores the rest.
5. **What the file has:** the chain's id, its height, the nodes that earned in the last reward period (a node that does not collect rewards is not counted), and the latest 1,000 transactions with payments: hash, time, wallets, amount and whether they worked. No peer id, IP address or location; the task does not write them in its log either.

This replaces `chain/scripts/scan.py`, which read the RPC of a node next to it. The app keeps that port closed and different each time, so the script could not be used with it.

Limits:

- **No list of blocks and no reason of each failure.** The app does not answer that yet. A question that returns a summary of the chain can come in a later version. The errors of the chain are in My node, on its computer.
- The app gives the latest 50 payments of each wallet. Each run adds to the previous file, so a payment is missed only if its two wallets make more than 50 others before the next run.
- At most 500 wallets are asked about each time. Rewards are not payments and do not appear.
- GitHub may run the task late or not at all, and stops it after 60 days without changes in the repository. On the first day it ran no scheduled task in 6 hours, so the task also runs with every change in `main`, and can be started by hand.
- The time of a payment is the one that the payer's device wrote.
