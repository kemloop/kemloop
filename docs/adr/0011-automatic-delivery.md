# ADR 0011: Automatic delivery with directory nodes, one-time keys and an inbox

Status: **accepted** (2026-12-19, project lead; proposed the same day by the maintainers)

## Context

Until now a sender needed a receive key of the recipient handed over by hand, and the recipient needed the packet id to fetch it (`kemloop send` / `kemloop receive`). That is fine for tests and demos, but a phone app must deliver messages with nothing more than the contact's address (issue #41). With linked devices (ADR 0009) a message must also reach every device of an account, each with its own keys. The design has to keep the network ownerless (no central server), keep receive keys one-time (forward secrecy for single packets), and leave payment and anti-spam to phase 4.

## Decision

1. **Directory nodes.** Each account has `R = 3` directory nodes: the mailbox nodes closest (Kademlia) to `SHA3-256("kemloop/directory/v1" ‖ address)`. Sender and recipient find the same nodes independently. Three replicas tolerate two nodes being down, which matches the size of the planned testnet.
2. **One-time keys (`KLPR`).** Each device publishes signed one-time keys on its directory nodes: ML-KEM-768 receive keys now, MLS key packages for conversations (kind 2, used by the app's chats next). The device key signs them (context `kemloop/prekey/v1`); a linked device adds its `KLDC` certificate. Nodes check that the device speaks for the account, cap lifetimes at 60 days and counts at 100 per kind and device, and hand out each key once (`TakePrekeys` returns one key per device). A device spreads different keys over the three nodes, so a key is never on two nodes.
3. **Inbox.** After sending one packet per device as before, the sender gives each receipt to all directory nodes (`Notify`). A device lists its account's inbox with a signed query (`KLIQ`, context `kemloop/inbox/v1`, at most 5 minutes old); only devices of the account can list it. The answer also says how many keys the device has left on that node, so it tops them up when they run low (below 4 of 10).
4. **Collecting.** A receipt already names the receive key used, so a device collects the packets for its own keys, skips the rest (they belong to other devices of the account), and saves its position only after a packet is collected or skipped. A network failure never loses a message.
5. **Formats and limits** are in spec/05 §7; the node implements them in `crates/mailbox-node` (new requests `0x06`–`0x09`, responses `0x84`–`0x85`, three redb tables), the formats in `crates/packet::directory`, and the client flow in `crates/client-core::delivery`.

## Alternatives considered

- **Publish keys on the chain** (x/identity). Simple to find, but every message would cost a transaction to consume a key, and one-time keys cannot be deleted from a chain. Rejected; the chain keeps only long-lived identity data.
- **Signal-style server** (one service holding prekeys and queues). Proven and simple, but it is a single owner and point of failure, against the project's goals.
- **Recipient-named mailboxes in the DHT** (store each packet under a key derived from the recipient). Removes the inbox, but every node near that key would learn the full traffic of the account and fragments could not be spread (§2). The inbox stores only receipts, which are small and already signed.
- **Long-lived receive key per device.** No key supply to manage, but a stolen device key would open every past packet still on the network. One-time keys are kept; a last-resort reusable key is left as an open point.

## Consequences

- Two phones can exchange messages with only each other's address, through the testnet's mailbox nodes; the app builds its chats on this.
- Directory nodes learn which accounts receive packets and when (not from whom, and not the content). Reducing that (private information retrieval, rotating directory keys) is future work, recorded in spec/05 open points.
- Anyone can take an account's keys for free, so a stranger could drain them until the account's devices publish more. Rate limits and the anti-spam deposit (phase 4) address this; until then, nodes and clients log it.
- Mailbox nodes now keep small per-account state (keys and receipts) besides fragments; all of it expires (keys at most 60 days, receipts with their packets).
