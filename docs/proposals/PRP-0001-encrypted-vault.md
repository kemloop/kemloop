# PRP-0001: Encrypted vault (paid, end-to-end encrypted storage on network nodes)

- Author: project lead (idea), maintainers (write-up)
- Status: under discussion
- Type: protocol
- Target: design and testnet prototype in phase 4, paid launch with mainnet in phase 5 (see [PLAN.md](../../PLAN.md) §4)

## Summary

Today a received photo or file lives only on the recipient's phone: the mailbox deletes it once collected (or after 72 hours). Many people do not want to keep everything on the phone, or want a backup that survives losing it.

The **vault** is an optional, paid service: a person's files are stored long-term on nodes of the network, encrypted on the device before they leave it, so nodes never see the content. It reuses what the mailbox already has (envelopes, Reed-Solomon fragments, Merkle roots, proofs of retention) with a longer lifetime and periodic payment. It is also a source of income for node operators and for the project, alongside the existing business model (free chat; paid business API and business nodes), see [business-model.md](../business-model.md).

## Motivation

- Users: backup and space on the phone without handing readable data to anyone.
- Node operators: steady income for storage they already run, beyond the 72-hour mailbox.
- Network: real demand for the token that does not depend on issuance (the phase 4 gate asks for profitable nodes "without relying only on issuance").

## Specification (draft)

### 1. Client-side encryption (nodes never see content)

- Each account gets a **vault key**: an ML-KEM-768 key pair used only for the vault, separate from identity keys and receive keys.
- Every file is encrypted on the device with the envelope format to the vault key (spec/02; large files with the streaming suite `0x0002`, to be specified first).
- File names, folders and dates go into an encrypted **manifest**, itself stored in the vault. Nodes see only opaque fragments, their sizes and when they are accessed.
- Sizes are padded to buckets to hide exact lengths **[A]**.

### 2. Redundancy and placement

- Each encrypted file is cut into Reed-Solomon fragments exactly as packets are (spec/03 §2, suite `0x0301`), with parameters chosen for long-term durability (for example `k = 10, n = 20` **[A]**), placed on distinct nodes and, when possible, distinct operators and regions.
- A signed **storage contract** replaces the 72-hour receipt: same fields as a receipt (spec/03 §3) plus duration, renewal period and price, under a new magic (`KLSC`, to be registered by this PRP).

### 3. Proofs of retention

- The vault uses the existing challenge format (spec/05 §4): a random 1 KiB block of a fragment, checked against `fragment_root` with Merkle paths.
- Challenges are sent by the owner's devices when online and by randomly chosen auditor nodes otherwise, so files stay checked while the phone is off.
- A node is paid per period only for fragments it proved it held; repeated failures cost part of its bond (same mechanism as `x/mailbox`, phase 4).

### 4. Repair

- When a node fails challenges or leaves, the missing fragments are rebuilt from any `k` others and placed on new nodes. Rebuilding needs only ciphertext, so the owner can delegate it to a repair node without giving up any key.

### 5. Payment

- **In the token:** the owner locks a balance in a chain module (`x/storage` **[A]**, sharing code with `x/mailbox`); payouts go to nodes per period against retention proofs.
- **In ordinary money:** a plan bought in the app (card or store billing) from an operator that pays the network in the token on the user's behalf. This keeps the app simple for people who do not hold the token. Which of the two comes first is an open decision **[O]**.
- When a balance or plan runs out: a grace period with warnings, then nodes may delete. Expiry is announced in the app well before.

### 6. Account recovery

- The vault key is protected by the same recovery layers as the rest of the account (other devices, Argon2 + Shamir with guardians; `spec/09`, phases 2–3). Recovering the account recovers the vault key, and with it the manifest and every file.
- If every recovery path is lost, the files cannot be decrypted by anyone, including the project. The app must say this plainly when the vault is turned on.

### 7. Deletion

- The owner can ask nodes to delete (a signed request) and stop paying, but cannot prove a node really deleted. Real deletion is **cryptographic**: the per-file key is destroyed, so leftover copies are useless.

### 8. What is free and what is paid (decided 2026-12-13: mixed model)

Mailbox packets are deleted 72 hours after sending if nobody collects them. Two options for how the vault relates to that, to be chosen by the project lead:

| | **Option A: automatic download is a paid feature** (project lead's proposal) | **Option B: automatic download is free; backup and longer retention are paid** |
|---|---|---|
| Free plan | The app does not download files on its own; the person opens the chat and downloads them. Files not downloaded within 72 h are lost. | The app downloads files to the phone automatically, as other messengers do. Files live only on the phone. |
| Paid plan | Files are downloaded automatically and kept in the vault. | Files are also backed up automatically to the vault and survive losing the phone; packets wait longer than 72 h when the phone is offline. |
| Incentive to pay | Strong: the risk of losing files pushes people to a plan. | Moderate: pay for backup, space and peace of mind. |
| Risks | Lost family photos and documents feel like a broken app; people may leave for messengers where nothing is lost; complaints and bad reviews. Phones offline for 3 days (travel, no signal) lose messages even when the person did nothing wrong. | Lower conversion to paid plans. |

**Decision (project lead, 2026-12-13): mixed model.**

- **Free:** the app downloads small files (text, photos and other small media) to the phone automatically, over Wi-Fi by default.
- **Paid plan:** automatic download of large files, automatic backup of everything to the vault, and packets that wait longer than 72 hours when the phone is offline.
- The size threshold and the exact plan contents are parameters to set with the phase 4 simulation and user tests **[A]**.

Whatever the plan, the app must warn clearly, before 72 hours pass, about packets that are still waiting. Recommendation of the maintainers: **Option B**, possibly with a middle ground (free automatic download of small media over Wi-Fi, paid automatic download of large files), because losing messages in a family chat undermines trust in the whole network.

## Compatibility and migration

New, optional service. No change to existing formats; adds a magic (`KLSC`), a chain module and a client feature. Mailbox nodes opt in to the vault role.

## Security

- Confidentiality rests on the envelope (ML-KEM-768 + AES-256-GCM): protected against "harvest now, decrypt later".
- Metadata visible to nodes: number and size of fragments, access times, the owner's address on payment transactions. Padding and paying through a plan reduce it; full metadata privacy is future work (Nym, see PLAN.md "After phase 5").
- Node operators hold only ciphertext; the threat model gains a row for vault nodes (collusion of `n − k + 1` nodes can make a file unavailable, never readable).

## Alternatives considered

- **Use an existing decentralized storage network** (Storj, Sia, Filecoin, Arweave) as the backend, with our client-side encryption on top. Fits the rule "prefer existing components" and should be evaluated first in phase 4: compare price, post-quantum readiness of their transport and payments, and whether our own nodes add enough value.
- **A central cloud bucket run by the project.** Simpler, but contradicts "no owner" and makes the project a single point of failure and of control.
- **Phone-only storage (today).** Free and private, but data is lost with the phone.

## Open questions

- **[O]** Token, ordinary money, or both at launch; who operates the plans.
- **[A]** Durability target, `k/n`, padding buckets, challenge frequency; to be set with the economic simulation.
- **[O]** Whether vault and mailbox nodes are the same role or separate roles with separate bonds.
- Free versus paid features: **decided**, mixed model (§8); size threshold still to set **[A]**.
