# ADR 0028: Nodes deliver a message without knowing whose it is

Status: **accepted** (2027-01-01). The project lead asked for issue #108, step 2 of [PRP-0003](../proposals/PRP-0003-metadata-privacy.md), and approved the change; the design is the maintainers'.

## Context

Until app 0.9.0, every packet came with a receipt signed by its sender, which names the sender and the recipient. Every node that held a piece of it, and the nodes with the recipient's inbox, could tell who wrote to whom, with a proof. In the open network (ADR 0016) those nodes belong to strangers.

PRP-0003 set the direction: receipts that name nobody, inboxes that change, and a secret instead of a signature to delete a packet. It left open how often inboxes change, how the devices of an account share them, and how both kinds of delivery live together.

## Decision

The formats are in [spec/05 §12](../../spec/05-mailbox-protocol.md#12-sealed-delivery).

1. **The secret comes from MLS.** Each conversation derives one secret for each device in it (the MLS exporter, spec/06 §4.1). Only members can. It changes when members do, so who left cannot follow the inboxes that come after.
2. **One inbox for each device, conversation and day.** Devices of one account do not share inboxes, so none deletes what another has not read. Nodes cannot link two inboxes to each other, to an account or to another day.
3. **Messages in a conversation take no one-time key.** The envelope is encrypted with the same secret and a fresh salt (suite `0x0003`). Asking for a key would tell a node for whom the next message is. It also means that a contact who is off can no longer run out of keys, and that a message takes fewer requests to send.
4. **The receipt is not signed.** PRP-0003 proposed a key made for each packet. A signature by a key that nobody knows proves nothing, and costs 5 KB. What protects a receipt is its **claim**, derived from the secret and from everything that the receipt says: if the hash fits, a member wrote it and nobody changed it. Showing the claim deletes the packet.
5. **First contacts keep the inbox of the account**, readable only with its signed query. Its nodes learn that the account got something, not from whom.
6. **Contents are padded** to 8, 32, 128 or 512 KiB, or to a multiple of 1 MiB. Nodes store whole blocks of 1 KiB for each piece, so a short message takes the space that it took before.
7. **Devices say that they can.** New key packages list it among their MLS capabilities. In a conversation that began before, a device sends a signed **hello** to the sealed inbox of each other device, once, when it sends something. Earlier versions never look there, so they see nothing strange. If any device of a person cannot read sealed inboxes, that person is written to through the account.
8. **Nodes keep their protocol.** The new objects travel in the requests that exist, so a node of an earlier version answers that they are not valid. The device then leaves that node alone for 10 minutes and uses others; if there are none, it delivers as before.

## Alternatives considered

- **One sealed inbox for each account.** Simpler, but a fixed inbox shows how much a person gets and when, and with replies it can be enough to tell who talks to whom (see PRP-0003 §2).
- **Deriving the secret at the first contact, apart from MLS.** It would not change when a member leaves, and would be one more secret to protect.
- **Refusing nodes and contacts of earlier versions.** Nobody would fall back to signed receipts, but every user and every node would have to update on the same day.
- **A new protocol version with new requests.** Cleaner, but nodes would have to speak both, and an old node would cut the connection instead of answering.
- **Private information retrieval.** Nodes would not even learn which inbox is read. Too heavy for phones and home computers.

## Consequences

- After the first contact, what a node **stores** about a message does not name, in any form, who wrote it or who gets it.
- **What nodes can still see:**
  - That an account exists: its one-time keys are published under its address, as before.
  - **On a live connection**, a device asks for the inbox of its account, signed, and for its sealed inboxes. A node that gets both can link them while it watches. Two hops (step 3) are the answer.
  - Times, sizes in steps, and how many packets an inbox gets in a day. In a small network that may be enough to guess.
  - That an account got a first contact.
- **The members of a group** can derive each other's inboxes in it: one could see when another collects, or delete a message before it is read. They cannot in other conversations.
- **Someone who steals a device** can derive the inboxes of its conversations, and open the outer layer of packets recorded earlier, since the members last changed. MLS still protects the content, with its own keys, which are deleted.
- **During the transition**, a hostile node that says it is of an earlier version makes a device use others. If all those that it finds do so, it delivers as before, with a signed receipt. The fallback goes away once earlier versions are no longer used; a later decision sets the date.
- A person with the earlier version, or whose node has it, is written to as before. Each side has to update, and so does at least one node.
- Blocking (ADR 0021) does not change. A hello is sent only together with something that the user sends, so nobody learns more about who blocked them.
- Collecting in secret leaves no attestation. `x/attestations` has to work without one for messages; paying nodes for delivery needs the blind tokens of PRP-0003 §5.

## How it is checked

- **The gate of step 2**, `crates/client-core/tests/sealed.rs`: two people write to each other through three nodes, and the test looks for their addresses, keys and fingerprints in everything that the nodes store. They are only in the one-time keys.
- The same file: several devices, a message of 10 MB, a phone that was off for two days, and networks with nodes of both kinds.
- **Against the released version**: accounts and nodes built from the code of app 0.9.0 and from this one wrote to each other in twelve combinations, updating one side and then the other in the middle of a chat (2027-01-01, by hand). Chats that began before moved to sealed delivery once both sides had it.
- `app/rust/tests/`: blocking, recovery, expired messages and the reading used by notifications, with sealed delivery.
- **Formal models** ([formal/](../../formal/README.md)): only members can deliver into a conversation, only the recipient can delete, and an observer of everything the nodes get cannot tell whether Alice writes to Bob or Carol to Dave. With the signed receipts of before, the same model finds the difference.
- Vectors: `spec/test-vectors/kemloop/sealed-v1.json`, also checked by a program written from the spec alone.
- Not checked yet: real phones.
