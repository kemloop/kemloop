# 05 — Mailbox protocol

Status: **v0.1** (2026-12-14), §7 added 2026-12-19 (ADR 0011), §12 on 2027-01-01 (ADR 0028). Implemented by `crates/mailbox-node` (node and client) and `crates/packet` (formats, retention proofs). Test vectors: [`test-vectors/kemloop/mailbox-v1.json`](test-vectors/kemloop/mailbox-v1.json) (code parameters for 1 to 20 nodes, placement keys, retention challenges and proofs, one frame of every message), checked by `crates/mailbox-node` and independently by `tools/check_mailbox.py`; the directory objects of §7 in [`test-vectors/kemloop/directory-v1.json`](test-vectors/kemloop/directory-v1.json), checked by `crates/packet`, by the chain with Cloudflare CIRCL (byte for byte) and by `tools/check_directory.py`.

## 1. Roles

- **Sender** fragments the envelope ([03](03-packets-and-receipts.md)), signs a receipt and stores fragment `i` on the node responsible for it.
- **Mailbox node** stores fragments for at most `expires_at`, answers retention challenges, hands fragments to the recipient, and deletes them on a collected attestation or on expiry.
- **Recipient** fetches any `k` fragments, rebuilds and opens the envelope, and signs a collected attestation.

## 2. Placement

The **placement key** of fragment `i` is `SHA3-256(packet_id ‖ index u16)`. A different key per fragment spreads the fragments over different nodes.

1. The sender looks up the nodes closest to the placement key (Kademlia XOR distance; libp2p compares SHA-256 of the key with SHA-256 of each peer id).
2. It stores the fragment on the closest node that holds fewer than `ceil(n / N)` fragments of this packet so far (`N` = mailbox nodes known), trying the next one if a node refuses or does not answer.

Code parameters depend on the size of the network, so that losing nodes never loses the packet:

| Mailbox nodes `N` | Parameters | Nodes that may fail |
|---|---|---|
| 1 | `k = 10, n = 16` (no redundancy across nodes) | 0 |
| 2 … 15 | `m = ceil(16 / N)` fragments per node, `n = m·N`, `f = max(1, ⌊(N−1)/2⌋)`, `k = n − m·f` | `f` (e.g. N = 5: k = 12, n = 20, f = 2) |
| 16 or more | `k = 10, n = 16`, one fragment per node | 6 |

The recipient asks the nodes closest to each placement key which fragment indices they hold (`List`), fetches until it has `k` fragments that verify against `fragment_root`, rebuilds the envelope and checks `packet_id`.

## 3. Acceptance and lifetime

A node accepts `Store` only if: the receipt parses and its signature verifies; the fragment verifies against the receipt's `fragment_root` and matches its `packet_id`, `k`, `n` and `envelope_len`; `expires_at` is in the future; `expires_at − created_at` is at most 72 h; `created_at` is at most 5 minutes in the future; the fragment is at most 8 MiB; and the packet was not already collected.

Nodes MUST delete a fragment when either happens first:
1. they receive a valid `collected` attestation (spec/04) whose `subject` is the `packet_id`, whose `receipt` equals the stored receipt's digest, and whose signer is the receipt's `recipient`;
2. the receipt's `expires_at` has passed (default 72 h).

A node that is down when the recipient collects never receives the attestation from the recipient, and deletes at expiry. Its fragments are encrypted to a receive key the recipient has already deleted. Learning collections from the chain is an open point (below).

After a collection the node keeps a tombstone (the `packet_id`) until `expires_at`, so the same packet cannot be stored again. The reference node keeps fragments in redb, with an index ordered by `expires_at` that a sweeper walks every minute.

## 4. Proofs of retention

A challenger that knows only the receipt (`fragment_root`, `envelope_len`, `k`, `n`) checks that a node still holds fragment `i`:

```text
challenge = packet_id(32) ‖ fragment_index u16 ‖ nonce(32)          (fresh random nonce)
block     = BLAKE3("kemloop/retention/v1" ‖ nonce ‖ packet_id ‖ fragment_index)[0..8] as u64
            mod blocks_per_fragment
response  = block_len u32 ‖ block(1024) ‖
            m u8 ‖ path from leaf(block) to fragment_digest (m × 32) ‖
            p u8 ‖ path from fragment_digest to fragment_root (p × 32)
```

The challenger recomputes `fragment_digest` from the block and the first path, then `fragment_root` from the second. Because the block is chosen by a fresh nonce, a node cannot answer from a few saved blocks.

Limits (to be addressed with the phase 1 simulation and phase 4 incentives):
- A node could fetch the block from another node when challenged ("outsourcing"). Mitigations: short response deadlines, and fragments assigned to different operators.
- A single challenge checks one block; confidence grows with the number of challenges.

## 5. Messages (`/kemloop/mailbox/1`)

Request-response over libp2p streams. Each message is one frame `length u32 ‖ body` (big-endian, at most 9 MiB); `var` is `length u32 ‖ bytes`.

| Request | Tag | Body | Answer |
|---|---|---|---|
| Store | `0x01` | `var(KLRC or KLSR receipt) ‖ var(fragment)` | Ok or Error |
| Fetch | `0x02` | `packet_id(32) ‖ index u16` | Fragment or Error |
| List | `0x03` | `packet_id(32)` | Indices |
| Challenge | `0x04` | `var(challenge)` | Proof or Error |
| Collected | `0x05` | `var(KLAT attestation or KLSC claim)` | Ok or Error |
| PublishPrekeys | `0x06` | `var(KLDC certificate or empty) ‖ list(KLPR key)` | Ok or Error (§7.2) |
| TakePrekeys | `0x07` | `account(20) ‖ kind u8` | Prekeys or Error (§7.2) |
| Notify | `0x08` | `var(KLRC receipt or KLSN notice)` | Ok or Error (§7.3, §12.4) |
| Inbox | `0x09` | `var(KLDC certificate or empty) ‖ var(KLIQ or KLSQ query)` | Inbox or Error (§7.3, §12.4) |
| Meet | `0x0A` | `list(peer_id)` | Ok (§9) |
| Chain | `0x0B` | `var(question)` | Chain or Error (§11) |

| Response | Tag | Body |
|---|---|---|
| Ok | `0x80` | — |
| Fragment | `0x81` | `var(KLFR fragment)` |
| Indices | `0x82` | `count u16 ‖ index u16 × count` |
| Proof | `0x83` | `var(retention proof)` |
| Prekeys | `0x84` | `count u16 ‖ (var(certificate or empty) ‖ var(KLPR key)) × count` |
| Inbox | `0x85` | `list(KLRC receipt or KLSN notice) ‖ more u8 (0 or 1) ‖ count u8 ‖ keys_left u16 × count` (one count per prekey kind, in kind order, for the asking device; none for a `KLSQ`) |
| Chain | `0x86` | `var(answer)` |
| Error | `0xFF` | `code u8 ‖ var(UTF-8 message)`; codes: 1 malformed, 2 invalid, 3 not found, 4 gone, 5 limit, 6 internal |

`list(x)` is `count u16 ‖ var(x) × count`.

In phase 1 anyone may `Fetch` and `List` (content is encrypted); rate limits and payment come in phase 4.

## 6. Transport

- QUIC v1 (`/udp/<port>/quic-v1`) with TLS 1.3 by rustls and the aws-lc-rs provider, which offers the hybrid post-quantum key exchange **X25519MLKEM768** first; two Kemloop peers always agree on it. The traffic between peers is therefore protected against "harvest now, decrypt later".
- Kademlia protocol `/kemloop/kad/1`; identify `/kemloop/id/1`; ping.
- Peer identities are libp2p **Ed25519** keys (classical). That is acceptable for now because nothing a node stores or serves depends on transport authentication: content is end-to-end encrypted, and receipts, fragments and attestations carry their own ML-DSA-65 signatures and digests. Binding node ids to ML-DSA keys is future work, together with node bonds (phase 4).

## 7. Automatic delivery (directory and inbox)

Sections 1 to 4 assume the sender already holds a receive key of the recipient and that the recipient knows which packets to fetch. This section removes both manual steps (ADR 0011), so that two phones can exchange messages with nothing more than each other's address.

### 7.1 Directory nodes

The **directory key** of an account is `SHA3-256("kemloop/directory/v1" ‖ address(20))`. The account's **directory nodes** are the `R = 3` mailbox nodes closest to it (Kademlia, as in §2). Every device of the account publishes its one-time keys there, and every sender puts receipts for the account there. Using a fixed set derived from the address means the sender and the recipient find the same nodes without talking to each other first.

### 7.2 One-time keys (`KLPR`)

A device publishes keys that others take, once each, and two that stand in when those run out:

```text
KLPR = "KLPR" ‖ 0x01 ‖ 0x0101 ‖ kind u8 ‖ account(20) ‖ device_key(1952) ‖
       created_at u64 ‖ expires_at u64 ‖ var(payload) ‖ signature(3309)
signature = ML-DSA-65(device key, everything before it, context "kemloop/prekey/v1")
```

| Kind | Value | Payload |
|---|---|---|
| Receive key | `0x01` | A `KLPK` ML-KEM-768 public key; the device keeps its secret part until it collects the one packet encrypted to it |
| Key package | `0x02` | A `KLCM` frame of kind 1 (an MLS key package, [06](06-conversations.md)), to add the device to one conversation |
| Last-resort receive key | `0x03` | As `0x01`, but for any number of packets |
| Last-resort key package | `0x04` | As `0x02`, with the MLS `last_resort` extension, for any number of conversations |

The **device key** is the account's identity key on the device that holds it, or a linked device's own key; in that case `PublishPrekeys` carries the device's `KLDC` certificate ([01](01-identities-and-addresses.md) §6). A node accepts `PublishPrekeys` only if: every key parses and its signature verifies; all keys belong to the same account and device key; that key speaks for the account (it is the identity key, whose address is the account, or the certificate certifies it for the account); `expires_at` is in the future and at most 60 days after `created_at`; `created_at` is at most 5 minutes in the future; the payload is at most 32 KiB (a key package whose credential is a device certificate is about 18 KiB); and the request holds 1 to 100 keys. A node keeps at most 100 keys of each one-time kind per device and **one of each last-resort kind**, the one with the latest `expires_at` (of two with the same, the one that came last), and deletes them at `expires_at`. Keeping the latest means that nobody can bring back an earlier one by sending it again.

`TakePrekeys(account, kind)`, where `kind` is `0x01` or `0x02`, returns **one key per device** of the account and deletes it, so the same key is never handed out twice by that node. For a device that has none left it returns its last-resort key (`0x03` or `0x04`), which stays. A sender asks the next directory node before it uses a last-resort key. Each device spreads different keys over the three nodes, so a key taken from one node is not also held by another. The sender verifies every key and its certificate again and drops any that fail.

The reference client publishes 10 receive keys per node, valid 30 days, and publishes 10 more on a node whose count falls below 4 (the `keys_left` that `Inbox` returns). It publishes the same two last-resort keys on every directory node, valid 30 days, makes new ones every 7 days, and deletes the secrets of the earlier ones 34 days after making them (ADR 0022). Nodes of version 0.8 and earlier return only two counts in `keys_left`, and refuse the last-resort kinds.

### 7.3 Inbox (`Notify`, `KLIQ`)

To send, a client takes one receive key per device of the recipient, sends one packet per device as in §2 and §3, and sends its receipt with `Notify` to each directory node of the recipient. A node accepts `Notify` if the receipt parses and verifies, has not expired, meets the retention limits of §3, and was created at most 15 minutes ago (by the node's clock); it files it under the receipt's `recipient`, ordered by `(created_at, packet_id)`, keeps at most 10 000 entries per account, and deletes each at the receipt's `expires_at`. Notifying twice keeps one entry.

A device reads its account's inbox with a signed query:

```text
KLIQ = "KLIQ" ‖ 0x01 ‖ 0x0101 ‖ account(20) ‖ device_key(1952) ‖
       after_created u64 ‖ after_packet(32) ‖ time u64 ‖ signature(3309)
signature = ML-DSA-65(device key, everything before it, context "kemloop/inbox/v1")
```

The node checks the signature, that `time` is within 5 minutes of its clock, and that the device key speaks for the account (with the certificate as in §7.2). It answers with up to 100 receipts after the position `(after_created, after_packet)` (all zeros: from the start), whether more follow, and how many keys of each kind the device has left on that node. Only devices of the account can list its inbox, so a stranger cannot learn when and how much an account receives from these nodes.

The device asks all its directory nodes, merges and deduplicates the receipts, and handles them in order. A receipt names the receive key it was encrypted to (its `receive_key` fingerprint, [03](03-packets-and-receipts.md)); the device collects the packet if it holds that key's secret part and skips it otherwise (it is for another device of the account). It saves the position of the last receipt handled, and only moves past a packet once it has been collected, skipped or set aside, so a network failure never loses a message. It **sets aside** a packet when it is connected but fewer than `k` fragments can be fetched: it keeps the receipt, goes on with the next one, and looks for the packet again from time to time until `expires_at` (ADR 0025). Entries are ordered by the sender's `created_at`, so an entry can appear before the saved position after it was read (another sender's clock, or the same second with a smaller packet id); a device therefore lists from 30 minutes before its saved position, twice the 15-minute limit of `Notify`, and recognises packets it already collected by the `collected` attestation that it keeps (§3); a last-resort key is still there after it was used.

Collecting deletes the packet from the nodes, so a device first writes what it held to its own disk, and keeps it until the message is stored.

## 8. Finding nodes on the local network

A device finds the mailbox nodes of its local network without anyone typing an address (ADR 0012). It sends a UDP datagram to port **24100** of the broadcast address of each IPv4 network it is on, and of its own loopback address; nodes answer to the address and port it came from.

```text
query  = "KLLQ" ‖ 0x01 ‖ nonce(16) ‖ zeros, 128 bytes in total
answer = "KLLR" ‖ 0x01 ‖ nonce(16) ‖ quic_port u16 ‖ peer_id (libp2p multihash bytes)
```

- The node's address is `/ip4/<source address of the answer>/udp/<quic_port>/quic-v1/p2p/<peer_id>`. The answer does not carry an IP address, so it cannot point at another computer.
- The device ignores answers with another nonce, port 0 or a malformed peer id. A node ignores datagrams that are not exactly a query. Both ignore addresses that are not private, link-local or loopback.
- An answer is never longer than the query, so a node cannot be used to amplify traffic.
- Answers are not authenticated. QUIC checks the peer id on connecting, and a node learns nothing it could not learn anywhere else in the network (§6).

The reference client repeats the query every 400 ms, for at most 1.5 seconds, and stops 0.5 seconds after the first answer. A node also searches every 30 seconds and joins the nodes it finds. Only one node per computer can hold the port; the others are reached through it.

## 9. Nodes outside the local network

A node in one home reaches a node in another through a public **bridge**, without opening a port on either router (ADR 0014). This part is optional: a node or client uses it only when its user allowed it.

- **Transport.** [iroh](https://github.com/n0-computer/iroh) 1.x connections, with the ALPN `/kemloop/outside/1` and the TLS rules of §6 (X25519MLKEM768 first). Each libp2p stream is one bidirectional QUIC stream of the connection. The iroh key is the node's libp2p Ed25519 key, so the two identities are the same.
- **Address.** `/p2p/<peer id>`, with no IP address or port.
- **Directory.** A node publishes, signed with its key, the URL of the bridge it is connected to as a [pkarr](https://github.com/pubky/pkarr) record at the directory service. It does not publish its IP addresses. A client publishes nothing.
- **No direct connections (ADR 0016).** iroh runs without IP transports: the traffic stays on the bridge, and neither end learns the IP address of the other.
- **IP addresses stay private.** A node that uses this part announces through identify only its `/p2p/<peer id>` address. Such nodes and clients connect directly (§6) only to IP addresses given by their user or found as in §8, never to one that another peer told.

**Contact link.** `https://kemloop.com/add#<address>[&n=<peer id>[,<peer id>]]` names up to two nodes that the account uses. A reader ignores parts it does not know and peer ids that are not Ed25519. Everything after `#` stays out of the request that a browser sends to the website.

**Meet.** Different homes start as separate networks, whose directory nodes (§7.1) differ. A client connected to nodes of several homes sends each of them `Meet` with the peer ids (libp2p multihash bytes) of the others, at most 8. A node that allows outside connections connects to those it does not know; others answer Ok and do nothing. `Meet` is a hint: a false peer id costs one failed connection. A node remembers the last 32 outside nodes it has met and tries again every 2 minutes those that are not connected.

**Nodes that are off.** The reference client waits at most 12 seconds for an outside node, tries again every 2 seconds for 20 seconds while none has answered, starts working 2.5 seconds after the first node answers, and leaves alone for 5 minutes a node that did not. The addresses of a node on the Wi-Fi and outside it are one attempt.

## 10. Entering the open network

A device that knows no node finds one without a server of the project (ADR 0016). Nodes and clients take part only when their user allowed it.

A network has a name (`global`; tests use others) and **8 entry slots** per hour. A slot is a record in the directory of §9, under an Ed25519 key that anyone can derive:

```text
period = unix_time / 3600
seed   = SHA3-256("kemloop/entry/v1" ‖ network ‖ period u64 ‖ slot u8)      (seed of the slot's key pair)
record = pkarr packet of the slot's key, with a TXT record named _kemloop:
         "1 " ‖ hex(node_key(32) ‖ time u64 ‖ signature(64))
signature = Ed25519(node key, "kemloop/entry/v1" ‖ slot_public_key(32) ‖ node_key ‖ time)
```

Check: the public key of slot 0 of `global` in period 500000 is `c51715f0c60f5b2cf255686337055a5480edb46d8d6e496f3ed49c54aaad0094`.

- **Offering.** Every 10 minutes, a node connected to a bridge reads the 8 slots of the current period. It refreshes the slot that holds its own entry or, if none does, takes a free one: without an entry, or with one that is not valid. If there is none it writes nothing, because the network has entries enough. It also connects to the nodes it reads.
- **Reading.** An entry is valid if its signature verifies and its `time` is at most 30 minutes old and at most 5 minutes in the future. If the current period has none, the reader looks at the previous one. The reference client looks again every 4 seconds, for 20 seconds, until a node answers.
- An entry is a hint, as in `Meet`: it proves that the node offered itself, not that it behaves well. The rest of the network is learned through Kademlia.

**Limits of an open node.** The reference node keeps at most 4 GiB of fragments and 1 GiB of keys, certificates and inbox entries, and answers `Limit` (code 5) to what does not fit and to a peer that sends more than 1200 requests in a minute; senders go on to the next node. It accepts at most 512 incoming connections.

## 11. Questions about the test chain

One computer keeps the test chain ([ADR 0017](../docs/adr/0017-test-chain-in-the-app.md)). Its RPC server listens only on that computer; wallets reach the chain through its mailbox node, over the same encrypted connections as messages. A node that does not keep the chain answers `NotFound` (code 3).

Question and answer are JSON in UTF-8. A name alone, or an object with a single name:

| Question | Answer |
|---|---|
| `"about"` | `{"about": {"chain", "height", "operator"}}` |
| `{"wallet": {"address"}}` | `{"wallet": {"balance", "account": {"number", "sequence"} or null}}` |
| `{"payments": {"address"}}` | `{"payments": [{"hash", "at", "from", "to", "amount", "ok"}]}`, the newest 50 |
| `{"test_coins": {"address"}}` | `{"done": {"hash"}}` |
| `{"submit": {"tx"}}`, a signed transaction in hex | `{"done": {"hash"}}` once a block has it |
| `{"rewards": {"address"}}` | `{"rewards": {…}}`, the state of `x/rewards` and what the wallet earned |

Any of them can be answered with `{"refused": {"code", "reason"}}`, when the chain refused the transaction, or `"not_now"`, when it is starting or busy. Amounts are in `utkem` (1 TKEM = 10^6 `utkem`). A question has at most 32 KiB. The wallet signs the transaction on its own device; the node only carries it.

- The node sees which device asks about which wallet, but not its IP address when it connects through a bridge. It must not write either down.
- **[O]** The answers are not proven: the computer that keeps the chain could lie. That is acceptable only while the coins have no value.

## 12. Sealed delivery

Status: **v0.1** (2027-01-01, [ADR 0028](../docs/adr/0028-sealed-delivery.md)). Test vectors: [`test-vectors/kemloop/sealed-v1.json`](test-vectors/kemloop/sealed-v1.json), checked by `crates/packet`, by `tools/check_sealed.py` and, for the signature of the hello, by the chain with Cloudflare CIRCL.

With §7, every receipt tells the nodes who wrote to whom. Here a receipt names nobody. Fragments, placement, lifetimes and proofs of retention (§2 to §4) do not change. `derive` is defined in [02](02-envelope.md) §8.

### 12.1 Packet description

```text
info = packet_id(32) ‖ fragment_root(32) ‖ envelope_len u64 ‖ k u8 ‖ n u8 ‖ created_at u64 ‖ expires_at u64      (90 bytes)
```

The fields and their rules are those of the receipt ([03](03-packets-and-receipts.md) §3).

### 12.2 Receipt and notice

```text
claim_hash = SHA3-256("kemloop/claim/v1" ‖ claim(32))
KLSR = "KLSR" ‖ 0x01 ‖ 0x0601 ‖ claim_hash(32) ‖ info(90)                                     (129 bytes)
KLSN = "KLSN" ‖ 0x01 ‖ 0x0601 ‖ kind u8 ‖ inbox(32) ‖ receive_key(32) ‖ KLSR                  (201 bytes)
```

The **receipt** goes with each fragment. The **notice** goes only to the nodes that keep the inbox, so those that only hold fragments do not learn which inbox they are for. The **claim** is a secret of the recipient, which shows it to delete the packet.

| `kind` | Inbox | `receive_key` |
|---|---|---|
| `0x01` Conversation | §12.3 | Zeros; anything else MUST be refused |
| `0x02` Account | `SHA3-256("kemloop/sealed/account/v1" ‖ address(20))` | Fingerprint of the receive key of the envelope |

The receipt has no signature. A node cannot tell whether it is true, and does not need to: a fragment has to fit `fragment_root`, and the recipient checks the rest.

**Content.** Before it is encrypted, a content is padded with zeros: `len u32 ‖ data ‖ zeros`, up to the first of 8, 32, 128 and 512 KiB that fits it, or else up to a multiple of 1 MiB.

### 12.3 Messages in a conversation

`S` is the delivery secret of one device in one conversation ([06](06-conversations.md) §4.1). All members can derive it. With `period = created_at / 86400`:

```text
inbox           = derive(S, "kemloop/sealed/inbox/v1", period u64)
envelope_secret = derive(S, "kemloop/sealed/envelope/v1", period u64)
claim           = derive(S, "kemloop/sealed/claim/v1", info)
```

The sender makes one packet for each device: an envelope of suite `0x0003` ([02](02-envelope.md) §8) under `envelope_secret`, with empty associated data. It sends the notice to the `R = 3` nodes closest to `inbox`, which is used directly as the key of the lookup of §2. It takes no one-time key.

The recipient computes the claim from `info` and MUST ignore a notice whose `inbox` or `claim_hash` does not fit, before it asks for the packet. Only a member can make one that fits.

**First contact.** Who is not in a conversation with the device yet (a welcome, [06](06-conversations.md) §4) takes a receive key as in §7.2, and sends the notice to the directory nodes of the account. The envelope has suite `0x0001`, associated data `"kemloop/sealed/account/v1"`, and this content, before padding, with a random claim:

```text
claim(32) ‖ created_at u64 ‖ data
```

The recipient MUST refuse it if `created_at` or the hash of the claim is not that of the receipt.

### 12.4 Requests

The requests are those of §5, with other objects inside. Nodes of app 0.9.0 and earlier answer them with Error 2 (invalid).

| Request | What changes |
|---|---|
| Store | `receipt` is a `KLSR` |
| Notify | `receipt` is a `KLSN`. The limits of §7.3 apply to each inbox |
| Inbox | `certificate` is empty and `query` is a `KLSQ`. The answer has `KLSN` notices and no key counts |
| Collected | `attestation` is a `KLSC` |

```text
KLSQ = "KLSQ" ‖ 0x01 ‖ 0x0601 ‖ count u16 ‖ (inbox(32) ‖ after_created u64 ‖ after_packet(32)) × count      1 ≤ count ≤ 256
KLSC = "KLSC" ‖ 0x01 ‖ 0x0601 ‖ packet_id(32) ‖ claim(32)
```

- **Reading.** Whoever knows the id of a conversation's inbox may read it, so the query has no signature. An inbox of kind `0x02` is never given to a `KLSQ`: its notices come in the answer to the signed `KLIQ` of the account, among the receipts and in the same order. Devices of app 0.9.0 and earlier cannot read them, and senders do not use them for those devices.
- **Collecting.** A node that holds a packet with a sealed receipt deletes it, and its notices, when it gets a claim whose hash is in the receipt. It keeps a tombstone, as in §3. A node that has only the notice deletes it in the same way.
- The device sends the claim to the nodes of the inbox and to those of the fragments. If a node that was off shows the notice later, the device sends the claim again.

The reference client reads the inbox of the day, and that of the day before or after when it is near. Every 10 minutes, and when something was left, it reads those of the last 72 hours. When the members change, it goes on reading the inboxes of the secret before for 72 hours.

### 12.5 Who can receive it

A device that reads its sealed inboxes lists the MLS extension type `0xf4b1` in the capabilities of its leaf ([06](06-conversations.md) §4.1). In conversations where it did not, because they began with an earlier version, it says so with a **hello**, sent as in §12.3 to each other device, once:

```text
KLHI = "KLHI" ‖ 0x01 ‖ 0x0101 ‖ device(32) ‖ knows_you u8 (0 or 1) ‖ signature(3309)
signature = ML-DSA-65(device key, everything before it ‖ conversation id, context "kemloop/hello/v1")
```

`device` is the fingerprint of the key with which the device signs in the conversation. `knows_you` says whether the sender already knows that the recipient reads its sealed inbox; if not, the recipient sends its own hello again. The reference client sends hellos only together with something that its user sends.

A sender uses §12.3 for an account if all its devices in the conversation support it, and §7 otherwise. In a first contact it looks at the capabilities in each key package.

### 12.6 Earlier nodes

A client that gets Error 2 for a sealed object treats the node as one of an earlier version for 10 minutes, and uses others. If it finds none, it delivers as in §7. This fallback is for the transition and will be removed.

### 12.7 What nodes can still tell

- Which accounts have one-time keys (§7.2), and that an account got a first contact.
- On a live connection, which inboxes a device asks for and, if it also asks for that of its account, whose they are. Nodes SHOULD NOT write it down.
- When a packet is sent and collected, its padded size, and how many an inbox gets in a day.

## Open points

- **[O]** Who runs the bridges when the network is public (open decision 17).
- **[O]** Anyone can use an open node, or write in the entry slots. The limits of §10 stop accidents and simple abuse, not someone with many identities; a cost for abuse comes with the anti-spam work (phase 4).
- **[O]** Requiring X25519MLKEM768 (refusing classical-only peers) needs a hook in `libp2p-quic`; today it is preferred, not enforced.
- **[O]** Challenge frequency, deadlines, and what a failed challenge costs (phase 4, `x/mailbox`).
- **[O]** Who challenges: the sender's client, other nodes chosen at random, or both.
- **[O]** A node that answers both the signed query of an account and its sealed queries can link them while the device is connected (§12.7). Two hops are the next step ([PRP-0003](../docs/proposals/PRP-0003-metadata-privacy.md) §3).
- **[O]** Taking keys is free, so a stranger can drain an account's one-time keys and force the use of the last-resort ones. Rate limits per requester, or the anti-spam deposit, will address this in phase 4.
- **[O]** Nodes that missed a collection could delete earlier by reading collected attestations from the chain (`x/attestations`) when they come back (phase 4).
