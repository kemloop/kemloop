# ADR 0012: The node runs inside the desktop app and is found on the local network

Status: **accepted** (2026-12-26, project lead; proposed the same day by the maintainers)

## Context

The first people to install the Windows app met "No network set yet. Add a node in Settings › Network". To go on they had to download a second package, run a script and copy long addresses between devices. The project lead asked for the app itself to offer the node, for a quick path to the first chat, and for a section that shows the state of the user's node. The project tests on local nodes, without rented servers (decision log, 2026-12-25).

## Decision

1. **The node is part of the desktop app.** The app's Rust library already contains the `mailbox-node` crate, so the node runs in the app's process and there is nothing else to download. It starts when the user presses one button, and afterwards with the app. It keeps its key and its store in `<app support dir>/node`, apart from the account. Phones only use nodes.
2. **Devices find nodes on the local network by themselves** with a small UDP query and answer (spec/05 §8). The app connects to what it finds plus the addresses set by hand in Settings, and searches again whenever it is not connected. Nodes on one network join each other the same way.
3. **The firewall is opened once, when the user turns the node on.** Windows asks for permission; the rule admits UDP to this program from the local subnet only. If the user refuses, the node still serves its own computer, and the node screen says what is missing.
4. **A "My node" section** shows whether the node is on and reachable, connected devices and nodes, messages waiting and delivered, space used, and since when. The numbers hold no accounts, packet ids or contents.
5. **Small and changing networks must work.** One node is enough. A sender no longer waits for a node that is off for each fragment, and gives its share to the others.

## Alternatives considered

- **mDNS (`libp2p-mdns`).** The standard choice, but on Android it needs a multicast lock (native code), and its interface watcher opens a netlink socket, which Android restricts for apps **[A]**. With a query answered directly, the phone only sends a broadcast and reads the reply.
- **Download the node as a separate program.** A second download, a second warning about an unsigned program, and two versions to keep in step. It would let the node run with the app closed; a background service can be added later around the same code.
- **Start the node without asking.** Fewer steps, but it uses the computer for other people's messages and opens the firewall, so it is the user's choice.
- **Put the node's address in the contact link.** Useful between homes, but it reveals the user's network address to whoever has the link, and does not help behind a router that refuses incoming connections.

## Consequences

- From installing the app to chatting on one Wi-Fi takes one button and one Windows permission.
- **Only on the same local network.** Two homes cannot reach each other's nodes: routers refuse incoming connections. That needs at least one node reachable from the internet, to carry messages or to introduce the two sides (relay and hole punching), or a router that opens a port by itself (UPnP), which many providers prevent **[A]**. See open decision 17, and [ADR 0014](0014-chat-between-homes.md), which proposes how.
- The node stops with the app or when the computer sleeps ([ADR 0024](0024-node-always-on.md) lets the user avoid both). Stored messages stay on disk until they expire.
- An answer on the local network is not authenticated, like any address in the network. A false node can refuse to deliver, but not read or forge messages.
- Anyone on the same Wi-Fi can learn that a computer runs a Kemloop node.
- Networks that keep devices apart (guest Wi-Fi) prevent this; the address can still be typed by hand where the network allows the connection.
- An app that targets Android SDK 37 will have to ask for the `ACCESS_LOCAL_NETWORK` permission. The app targets 36, which needs nothing more than `INTERNET` **[V]** 2026-12-26, [Android documentation](https://developer.android.com/privacy-and-security/local-network-permission).
