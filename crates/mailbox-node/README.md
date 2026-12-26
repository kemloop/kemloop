# mailbox-node

The Kemloop mailbox node and the client side of its protocol ([spec/05](../../spec/05-mailbox-protocol.md)).

A node stores encrypted fragments ([spec/03](../../spec/03-packets-and-receipts.md)) for at most the time the sender's receipt allows (72 hours by default), proves it still holds them, serves them to the recipient, and deletes them as soon as the recipient attests collection, or when they expire. Nodes only ever see ciphertext.

| Module | What it does |
|---|---|
| `protocol` | `/kemloop/mailbox/1` messages and their binary encoding |
| `store` | Persistent store on [redb](https://github.com/cberner/redb) with an expiry index and tombstones; also the accounts' one-time keys and inboxes of receipts, which expire too |
| `mailbox` | The rules: what is accepted, served, proven and deleted (no networking, easy to test) |
| `net`, `node` | libp2p node: QUIC (TLS 1.3 with hybrid X25519MLKEM768 key exchange), Kademlia, identify, ping |
| `outside` | Nodes in other homes, through public bridges: [iroh](https://github.com/n0-computer/iroh) as a libp2p transport (spec/05 §9) |
| `client` | Placing fragments on nodes, fetching any `k` of them, confirming collection, challenging nodes; finding an account's 3 directory nodes, publishing and taking one-time keys, notifying and reading inboxes (spec/05 §7) |

## Run a node

```sh
cargo run --release -p mailbox-node -- --data-dir ./node1 --listen /ip4/0.0.0.0/udp/4100/quic-v1
# prints its address, e.g. /ip4/127.0.0.1/udp/4100/quic-v1/p2p/12D3Koo…

cargo run --release -p mailbox-node -- --data-dir ./node2 --listen /ip4/0.0.0.0/udp/4101/quic-v1 \
    --bootstrap /ip4/127.0.0.1/udp/4100/quic-v1/p2p/12D3Koo…
```

With `--lan`, devices on the same local network find the node without an address, and it joins other nodes there (spec/05 §8, UDP port 24100).

With `--outside`, nodes and devices in other homes can reach it through a public bridge, by its peer id and without opening a port (spec/05 §9). They and the bridge see your IP address. `--relay` and `--directory` choose other services than the public ones of the iroh project.

The node keeps its libp2p key in `<data-dir>/node.key` and its database in `<data-dir>/mailbox.redb`. Logging follows `RUST_LOG` (default `info`); `RUST_LOG=mailbox_node=debug` shows every request by name and result, without contents, accounts or packet ids.

## Tests

- Unit tests for the protocol encoding, the store and the rules (including one-time keys taken once per device, and inboxes readable only by the account's devices).
- `tests/network.rs`: five nodes on 127.0.0.1; a packet goes from one person to another while two nodes are down; every holder answers a retention challenge; all fragments are deleted on collection; uncollected packets expire.
- `tests/outside.rs`: two nodes that know only each other's peer id meet through a local bridge.

> **Not independently audited.** Phase 1 prototype: no payments or bonds yet (phase 4).
