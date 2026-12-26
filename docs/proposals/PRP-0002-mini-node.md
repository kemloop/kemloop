# PRP-0002: Mini node (lending space from a phone, with rewards)

- Author: project lead (idea), maintainers (write-up)
- Status: accepted into the plan (2026-12-26); the open questions are settled before the phase 4 prototype
- Type: protocol
- Target: measurements without rewards in phase 2, prototype with test tokens in phase 4 after the vault of [PRP-0001](PRP-0001-encrypted-vault.md), real rewards with mainnet in phase 5 (see [PLAN.md](../../PLAN.md) §4)

## Summary

Any user can turn on **"Help the network"** in the Android app. While the phone is charging and on Wi-Fi, it keeps encrypted pieces of other people's vault files, up to a limit the user sets, and earns for the pieces it proves it holds.

A mini node is **not** a small mailbox node. Phones come and go, so they hold **extra copies** that make the vault safer and cheaper to repair. Nobody's message or file ever depends on a phone being on. Stable nodes, including home computers running the app's node (ADR 0012), carry the network.

The earnings from a phone are small: cents to a few dollars a year with today's assumptions (§6). The app must say so.

## Motivation

- **Users** take part with a device they already own, and get something back.
- **The network** gains copies spread over many homes and operators, which a few servers cannot offer.
- **The vault** repairs more cheaply. Rebuilding a lost fragment needs `k` others; copying it from a phone needs one.

## Why not a full node on the phone

| Limit | Consequence |
|---|---|
| Android 15 and later stops a `dataSync` foreground service after 6 hours in 24 **[V]** ([source](https://developer.android.com/develop/background-work/services/fgs/timeout)) | No permanent service |
| Without charging, background jobs get minutes per hour or per day, depending on how much the app is used; while charging there is no such limit, except for apps the system has restricted **[V]** ([source](https://developer.android.com/topic/performance/power/power-details)) | Work only while charging. The system can still stop a job at any time, and some manufacturers are stricter **[A]** |
| Networks refuse incoming connections. Hole punching works about 70% of the time (± 7.1%) **[V]** ([study](https://arxiv.org/abs/2510.27500)) | The phone always opens the connection |
| Google Play allows proxy services to third parties only in apps whose main purpose is that **[V]** ([policy](https://support.google.com/googleplay/android-developer/answer/9888379)) | A mini node never relays other people's traffic |
| Messages are collected within hours, and an account's directory nodes must always answer (spec/05 §7) | No mailbox or directory role, and no part in the chain's consensus |

## Specification (draft)

### 1. When it works

- Off by default. The user turns it on and chooses the space: 1, 5 or 20 GB **[A]**.
- It works only while charging, on an unmetered network, with battery and free space not low. It runs as a scheduled background job, without a permanent service.
- The screen shows space used, data sent and received, time proven and what was earned. Turning it off frees the space at once.

### 2. What it holds

- Fragments of vault files, already encrypted by their owner (PRP-0001 §1). The phone cannot read them or tell whose they are.
- They are copies **in addition to** the `n` fragments on stable nodes. Durability is calculated without them, and mini nodes never count in the code parameters of spec/05 §2.
- At most one fragment of a file per mini node.

### 3. How it works

1. The phone connects to a few stable nodes, its **anchors**, and asks for work.
2. An anchor gives it copies of fragments to hold, and challenges for those it already holds.
3. The phone answers with the retention proofs of spec/05 §4.
4. When a stable node has lost a fragment, an anchor asks for the copy the next time the phone connects. The receiver checks it against the file's `fragment_root`, so a phone cannot supply false data.

### 4. Separate copies

Two phones with the same fragment hold the same bytes, so one person with many fake phones could store it once and be paid many times. Each copy is therefore **sealed**: encrypted with a key for that fragment and that mini node, with its own Merkle root, which the challenges use. The phone does not know the key. The key derives from a secret in the owner's encrypted manifest, so that a copy can still be opened after its anchor is gone. How stable nodes obtain it without the owner online is open.

### 5. Rewards

- **The price per gigabyte follows the need for capacity** ([PRP-0004](PRP-0004-adaptive-rewards.md), under discussion).
- **Paid by the proven gigabyte and period**, plus the data served for repairs. Nothing for installing the app, being online, inviting people or having more accounts. Ten fake phones that together hold 10 GB earn what one phone with 10 GB earns.
- **Paid from what vault customers pay, not from issuance.** If new tokens paid for storage, storing junk with oneself would be profitable.
- **In money from the start** (decided by the project lead, 2026-12-26). Rewards are paid in the network's token to the user's wallet, with no earlier stage of credit in vault space. They therefore start when real payments do, with mainnet; until then the prototype uses test tokens without value.
- **Batched.** An ML-DSA transaction weighs about 8.8 KB, more than a phone's daily earnings can pay for. Earnings add up off chain and are settled in batches (Merkle root, as in spec/04 §2) above a minimum amount **[A]**.
- **No bond.** A phone that disconnects just stops earning. New mini nodes start with little data and grow as they prove it.

### 6. What a person could earn

From [`sim/economics/results/mini-nodes.md`](../../sim/economics/results/mini-nodes.md), per year, before electricity and wear, with all the lent space in use. Every input is an assumption **[A]**, except the market price.

| Device | At the vault price assumed in the simulation | At the price an existing network pays |
|---|---|---|
| Phone, 1 GB | $0.13 | $0.01 |
| Phone, 5 GB | $0.67 | $0.06 |
| Phone, 20 GB | $2.69 | $0.26 |
| Home computer, 500 GB | $75.60 | $7.29 |

The market price is Storj's: $1.35 per TB stored and month since September 1, 2026 **[V]** 2026-12-26 ([source](https://storj.dev/node/payouts)).

- A phone's earnings are a thank-you, not an income.
- **A home computer is the way to earn more**, with the node that is already in the app. It has the space, stays on and can hold main fragments.
- Nobody earns before there are paying vault customers.

### 7. Steps

| Step | Phase | What | Needs |
|---|---|---|---|
| 1. Measure | 2 | Opt-in test build: a phone holds made-up fragments from a test node and answers challenges. Measures time proven, data and battery by phone model. No rewards | A node on the same Wi-Fi is enough |
| 2. Prototype | 4 | Mini node over the vault prototype, sealed copies, rewards in test tokens | PRP-0001 prototype, `x/storage`, nodes reachable from the internet (open decision 17) |
| 3. Launch | 5 | Real rewards | Audits, mainnet, review of store policies |

Step 2 starts only if step 1 shows that phones prove their data often enough to be worth the traffic.

## Compatibility and migration

Optional and additive. Existing formats do not change. It needs new messages between mini nodes and anchors and a signed record of each sealed copy, both to be specified before step 2.

## Security

- **Content:** a mini node holds ciphertext, sealed once more.
- **False nodes:** paying by proven bytes removes the gain from extra accounts. Many mini nodes of one operator can still disappear together, which is why durability never counts on them.
- **Outsourcing:** a phone could fetch data when challenged instead of storing it. Sealed copies leave it no other source, unless its anchor helps.
- **An anchor in league with its phones** can invent copies and proofs. Challenges from other nodes chosen at random, and a cap on what each anchor can assign, reduce this. It is not solved.
- **Privacy:** anchors see the phone's network address and when it is charging at home. Rewards on chain link an account to being a mini node. The mini node uses its own network key, not the account's.
- **The phone:** a strict space limit, no metered data, and a stop when it is unplugged.

## Google Play

Facts from the [blockchain policy](https://support.google.com/googleplay/android-developer/answer/16302285), **[V]** 2026-12-26:

- Apps may not mine cryptocurrency on the device. A mini node stores data and does no mining or consensus work, but the reviewer decides how to read a storage reward **[A]**.
- Apps that let users earn tokenized assets must declare it in the Play Console.
- Promoting or glamorizing possible earnings from playing or trading is forbidden. Kemloop applies the same rule to mini nodes: no "earn money" in the store, the website or the app, only the measured figures.

If Google objects, the Play version can leave out the rewards or the mini node.

## Alternatives considered

- **Phones as mailbox nodes.** More visible help, but messages would wait for phones that are off.
- **Phones as relays.** Useful between homes, but against the Google Play policy above, and heavy on the user's connection.
- **Rewards from issuance or per device.** Attractive at first; pays for fake devices and junk data.
- **Vault space first, money later.** Recommended by the maintainers, because a backup is worth more to a person than cents and could arrive before real payments. The project lead chose money from the start.
- **No rewards.** Simplest. Remains the fallback if the measurements or the store rules go against them.

## Open questions

- Vault space first or money from the start: **decided**, money (§5).
- **[O]** Price paid per proven gigabyte.
- **[O]** Collusion between an anchor and its mini nodes, and who pays for challenges.
- **[O]** Delivering the sealing keys to stable nodes.
- **[A]** Space options, minimum settlement, number of anchors, and the 80% of time proven used in §6: set with the measurements of step 1.
