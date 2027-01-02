# PRP-0003: Privacy of who, with whom and from where

- Author: project lead (goal), maintainers (write-up)
- Status: steps 1 to 4 accepted into the plan (2026-12-26), with step 4 as a function the user turns on; public payments, and wallets apart from the chat account, decided (§5). Step 1 is built ([ADR 0016](../adr/0016-open-network.md)); step 2 is built and not released ([ADR 0028](../adr/0028-sealed-delivery.md))
- Type: protocol
- Target: steps 1 and 2 in phase 2, before the network is offered to the general public; step 3 in phases 2 and 3; payments in phase 4 (see [PLAN.md](../../PLAN.md) §4)

## Summary

Kemloop already hides **what** people say. This proposal hides, as far as is practical, **who** writes to or pays whom, and **from where**. It has four steps for the network and rules for payments, whose wallets and amounts are public but not the place of anyone (§5):

1. **Bridge only.** Devices never connect directly to contacts or to other people's nodes.
2. **Sealed delivery.** Nodes stop seeing the sender and the recipient of a message.
3. **Two hops.** One node passes on a sealed request to another. The first knows the connection but not the account, the second the account but not the connection.
4. **Maximum privacy mode**, optional: the bridge is reached through Tor.

No step promises anonymity. The security section lists what stays visible.

## Motivation

A person who sends money or a message may not want to reveal where they are, or to whom they write. Today (app 0.6.0):

| Leak | Who learns it | Where |
|---|---|---|
| IP address, and with it the approximate place | Contacts whose node is used, any other node, the bridge | [ADR 0014](../adr/0014-chat-between-homes.md) |
| Sender and recipient of each message, with a signature that proves it | Every node that holds a fragment or the inbox entry | `sender`, `sender_key` and `recipient` of the receipt, [spec/03](../../spec/03-packets-and-receipts.md) §3 |
| Who collected a message | The same nodes | `collected` attestation, [spec/04](../../spec/04-attestations.md) §1 |
| Account and IP address together | The three directory nodes of the account | Signed inbox query, [spec/05](../../spec/05-mailbox-protocol.md) §7.3 |
| Approximate region of a node | Anyone with its peer id | The published bridge, spec/05 §9 |

**Hiding the IP address alone is not enough**: a node would still see that account A writes to account B. That is why step 2 comes before more hops.

One thing is already right and must stay: a client uses a new network key for each connection, so its peer id does not identify the account.

## Specification (draft)

### 1. Bridge only

- Clients, and nodes towards other people, run iroh without IP transports: `clear_ip_transports()` in iroh 1.7.0 **[V]** 2026-12-26 (source of the crate). No direct path is tried and no IP address is exchanged with the other end.
- A device connects directly only on its own Wi-Fi.
- Outside the local network, `identify` must not announce local addresses.
- The app shows how many nodes there are, never where.

The bridge still sees the IP address, the node at the other end, times and amounts of traffic. Its limits (ADR 0014) now apply to all traffic, which makes open decision 17 more urgent.

### 2. Sealed delivery

**Built**, with one change: the receipt has no signature, because one made with a key that nobody knows proves nothing. [ADR 0028](../adr/0028-sealed-delivery.md) has the design and its limits, [spec/05 §12](../../spec/05-mailbox-protocol.md#12-sealed-delivery) the formats. What follows is the draft.

- **Sealed receipt** (a new suite). Nodes get what they need to store and check a packet: `packet_id`, `fragment_root`, sizes and times, signed with a **key made for that packet**. The sender's address, key and signature move inside the envelope, where only the recipient reads them. The recipient's address is replaced by an inbox.
- **An inbox per conversation that changes.** After the first contact, both sides derive inbox ids from a secret of the conversation and the date. Nodes cannot link the inboxes of a person to each other or to the account. Hiding only the sender is not enough: with one fixed inbox per person, researchers linked users of Signal's sealed sender in as few as 5 messages **[V]** 2026-12-26 ([NDSS 2021](https://www.ndss-symposium.org/ndss-paper/improving-signals-sealed-sender)).
- **First contact** keeps the inbox derived from the address. Its nodes learn that the account received a request, not from whom.
- **Collection without a signature.** The recipient shows a secret from the envelope whose hash is in the sealed receipt, instead of signing with the account key. Signed attestations stay for uses in which the user wants proof.
- **Sizes.** Envelopes are padded to a few fixed sizes.

A new format gets a new suite and version, as usual. Nodes accept both during a transition of a few app versions. **It is cheaper to change before the network is open**, because old nodes and old receipts then hardly exist.

### 3. Two hops

The mailbox protocol is request and response, which fits the pattern of Oblivious HTTP ([RFC 9458](https://www.rfc-editor.org/rfc/rfc9458.html)):

```text
device ──(bridge)──▶ node P ──▶ node N
         sealed for N with ML-KEM; P passes it on without reading it
```

| | IP address | Account or inbox | Destination node |
|---|---|---|---|
| Bridge | Yes | No | P only |
| P | No (step 1) | No | N |
| N | No | Yes | Itself |

- **P is any stable Kemloop node**, such as a volunteer's home computer. It passes on requests only to Kemloop nodes and is not an exit to the internet.
- **Post-quantum.** The [`ohttp`](https://crates.io/crates/ohttp) crate (MIT or Apache-2.0) supports X-Wing, which combines ML-KEM-768 and X25519 **[V]** 2026-12-26 (source of version 0.8.0). Its README says "use at your own risk", and we found no audit. The external audit of phase 5 must cover this part.
- **Choice of P.** A device keeps a few P nodes for a long time, instead of new ones each day, so that it does not end up meeting a hostile one. P and N must differ. The user's **own node is never the only P**: N would see the same home node each time.
- **Condition.** With P and N run by the same person, this step hides nothing from that person. It needs several independent operators, and the app must not announce it before.
- **Large files** go through the same path with a size limit set by measurement **[O]**.

### 4. Maximum privacy mode (optional)

A switch in Settings, off by default, that any user can turn on (decided by the project lead, 2026-12-26). For people at higher risk, the app reaches the bridge through Tor. iroh accepts an HTTP proxy for its bridge traffic (`proxy_url`, 1.7.0 **[V]** 2026-12-26). Whether the bridge connection works well over Tor, on Android included, has to be tested **[O]**. The directory and DNS lookups must use the same path. It is slower and uses more battery, and the switch says so. The layers of Kemloop inside keep the post-quantum protection that Tor's circuits do not have yet.

Small random delays and queries at regular times also belong to this mode. They make it harder to match a message that leaves with one that arrives, at a cost in battery and data to be measured **[O]**.

### 5. Payments

**Decided by the project lead on 2026-12-26 (open decision 6): payments are public, and the place of a person is not.** Anyone can see which wallet paid which, when and how much. Nobody should learn the IP address or the place of who pays or who is paid, not even someone who sends money only to find out.

The chain holds no IP address or place. The risk is in what the devices do around a payment.

**Rules from the first prototype (phase 4):**

1. The wallet sends transactions **and asks for balances** only through the private path, step 1 at least and step 3 when it exists. If it is not available, the wallet says so and waits; it never falls back to a direct connection.
2. The app asks for no location permission and adds no place, device or network data to a payment. A note written by the user is public, and the app says so.
3. **The chain never holds one record per message.** The present plan locks a payment for each message (`x/mailbox`) and a deposit for each first contact (`x/antispam`), which would publish for ever who writes to whom. Public payments do not change this. Instead, people buy delivery in bulk and spend it with **blind tokens**, in the way of Privacy Pass ([RFC 9576](https://www.rfc-editor.org/rfc/rfc9576.html)). A post-quantum token scheme is an open question **[O]**.

#### Money sent to find out where someone is

A payment needs nothing from the person who receives it: the chain changes the balance, and their device takes no part. The payer learns something only if that device then reacts in a way the payer can see.

| What could give the person away | Rule |
|---|---|
| The wallet asks for its balance at a node of the attacker | That node sees a wallet, but not the IP address (step 1). With step 3 it does not learn which connection asked either |
| The wallet asks right after the payment, which shows that the person is online | It asks at its own regular times, for the balance as a whole. An incoming payment never triggers a query |
| An automatic answer, such as "received", or money returned or moved by itself | The app never answers, returns or moves money by itself. "Paid" on the payer's screen comes from the chain, not from the other device |
| A notification through an outside service | The notice is made on the device after its own query. If a push service is ever used, it carries no wallet, amount or sender |
| A note with a link or an image, which reports the IP address when it is opened | Notes are plain text: no links to tap, no previews, nothing downloaded. Notes from strangers are hidden until the user asks to see them |
| The payment request names the person's own node, and with it the region of its bridge (spec/05 §9) | A payment code holds the wallet address and, if wanted, an amount. Never a node, a chat address or a name |

**What remains:** when the person later spends the money, the time is public. Over months, the hours of the payments can suggest a time zone. Until step 4, the bridge sees the IP address of everyone who uses it, but not their wallet.

**Gate:** a test in which the payer controls the node that the receiver asks, sends payments with every kind of note, and learns neither an IP address nor whether the receiver is online.

#### Wallets are not the chat account

**Decided by the project lead on 2026-12-26:** wallets are separate from the chat, and a user can make as many as they want, each with one tap, and change from one to another.

Today the Kemloop identity **is** the chain account, with the same key and address ([spec/01](../../spec/01-identities-and-addresses.md) §2). With public payments, every contact, and anyone who sees a contact code, could read a person's balance and history. No payments exist yet, so this can change without a migration:

- **Each wallet has its own key.** All of them derive from one wallet secret, which is not the secret of the chat account and is kept in the same backup, so a new wallet needs no new backup **[A]**. Without that secret, nobody can tell that two wallets come from it, or link them to the chat address.
- **One tap makes a wallet, on the device.** Nothing is sent or registered. The chain first knows the wallet when it receives money, and never who made it.
- **The contact code never holds the wallet address**, and the payment code never holds the chat address.
- **Paying a contact:** the app asks for the wallet address inside the encrypted chat, and the other person **accepts once for each contact**. The app says what it means: "This person will be able to see the balance and the payments of this wallet." Without that yes, nothing is sent, and the payer sees only that there is no answer yet.
- **Each wallet asks for its balance on its own**, over separate connections and at different times, also when a backup is restored. Asking for all of them together would show a node that they belong to one person.
- **Fees.** Registering a chat identity (`x/identity`) must not be paid from the wallet, because that would link the two for ever. Who pays instead is open **[O]**.

What several wallets separate, and what they do not:

| Action | Does it leave a public trace between the wallets? |
|---|---|
| Make a new wallet | No |
| Use one for sales, another for friends, each paid by different people | No, if no money moves between them |
| Restore the wallets on another phone | No |
| **Move money from one own wallet to another** | **Yes, for ever**: the chain shows the payment, its amount and its time. Going through a third wallet only makes the chain of payments longer |
| Empty one wallet into another | Yes, and it suggests that both belong to one person |

So a person can start again with a new wallet without a trace, but cannot carry the old money there without one. The app says so before a transfer between own wallets. Hiding that link needs private payments, which were not chosen.

A contact who pays or is paid still knows whose wallet it is, and can tell others. Public payments make this unavoidable.

#### Alternatives considered for payments

- **A new address for each payment.** Hides who is paid, until the money is spent together. Possible later as an option: more than one wallet allows a part of it now.
- **Private pool with zero-knowledge proofs.** Would hide wallets and amounts. We found none in production that is post-quantum. Zcash's project for one, Epoch, aims at production-ready cryptography at the end of 2027 **[V]** 2026-12-26 ([report](https://www.kucoin.com/blog/shielded-labs-epoch-zcash-quantum-resistant-privacy-pool)). The maintainers had recommended this as the goal; the project lead chose public payments.

## Order and gates

| Step | Phase | Needs servers | Gate |
|---|---|---|---|
| 1. Bridge only | 2, with the automatic connection to the network | No | A test shows that neither end learns the other's IP address |
| 2. Sealed delivery | 2, before the network is offered to the general public | No | Node stores contain no address of a sender or recipient after the first contact; formal model extended to metadata |
| 3. Two hops | 2 to 3 | No, volunteers' computers | Several independent operators; delay and data measured on phones |
| 4. Maximum privacy mode | 3 | No | Works on Android without leaks outside Tor |
| 5. Payments | 4 | — | Rules 1 to 3, the test of a hostile payer, and a wallet key apart from the chat account |

Bridges of the project or of volunteers (open decision 17) run beside these steps. A home computer rarely accepts incoming connections, so most volunteers can be P or N but not a bridge.

## Compatibility and migration

Step 1 changes no format. Step 2 needs a new receipt suite, a new inbox and collection by secret, in spec/03, 04 and 05. Step 3 adds one request that carries another. The separate wallet key changes spec/01 §2 before any payment exists. Limits against abuse must not depend only on the IP address or the peer id, because many people arrive through one P.

## Security: what stays visible

- **Payments:** wallets, amounts and times, for ever (§5).
- **The bridge sees the IP address** and that the device uses Kemloop, except in step 4. The internet provider sees it as well.
- **The contact knows who writes to them**, and can tell others.
- **Collusion.** The bridge, P and N together can rebuild the path. So can one operator that runs many nodes. Bonds and reputation (phases 3 and 4) make this more expensive, not impossible.
- **Someone who watches the whole network** can match times and sizes. Only mixing with delays and cover traffic resists this, and only in part.
- **First contacts** show that an account received a request.
- **A public address** posted beside a real name undoes most of this.
- **The device itself**, if it is stolen or infected.
- **Files** can carry a place inside, such as the GPS data of a photo. The app must remove it before it sends photos.

## Alternatives considered

- **Tor for everyone.** Mature, free and with many operators. As of December 2026 the keys of its circuits are still classical, and about 45% of relays offered a post-quantum link in June 2026 **[V]** 2026-12-26 ([summary](https://anoni.net/en/articles/post-quantum/)). It adds delay to every message and is blocked in some networks. Better as an option.
- **Tor onion services through iroh.** The transport is experimental and needs a separate Tor program **[V]** 2026-12-26 ([documentation](https://docs.iroh.computer/transports/tor)).
- **Nym mixnet.** The best protection against someone who watches the network. About 1 to 3 seconds per round trip and 15 to 20 KiB/s, with an experimental iroh transport **[V]** 2026-12-26 ([documentation](https://docs.iroh.computer/transports/nym)). Access is paid in its own token ([pricing](https://nym.com/fr/blog/nym-pay-as-you-go)), and its packet format is not post-quantum yet ([roadmap](https://nym.com/fr/blog/lewes-protocol-post-quantum)). To be looked at again for step 4.
- **Our own onion network or mixnet.** A small network gives little cover, and the design is easy to get wrong.
- **Two bridges in a row.** Two hops with P give the same separation, with nodes that already exist.
- **Phones as intermediate hops.** Google Play allows proxy services to third parties only in apps whose main purpose is that ([policy](https://support.google.com/googleplay/android-developer/answer/16559646)), as [PRP-0002](PRP-0002-mini-node.md) already found. Phones also sleep and change networks. Home computers do this work.
- **Sender hidden, fixed inbox** (Signal's sealed sender). Weaker, see §2.

## Open questions

- **[O]** Who pays the fee for registering a chat identity.
- **[O]** Abuse limits when nodes do not know the sender, and a post-quantum blind token.
- Answered in ADR 0028: inboxes change every day, and devices of one account do not share them.
- **[O]** How P nodes are found without trusting one directory, and whether they are rewarded. Paying by traffic invites people to send traffic to themselves.
- **[A]** Padding sizes and the size limit for files through two hops, to be measured.
