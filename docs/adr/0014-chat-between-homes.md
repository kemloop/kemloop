# ADR 0014: Homes reach each other through public bridges (iroh)

Status: **accepted** (2026-12-26, project lead). [ADR 0016](0016-open-network.md) proposes to change how the app asks, how homes meet, and direct connections

## Context

With the node inside the app, people chat on one Wi-Fi (ADR 0012). Two homes cannot reach each other, because home routers refuse incoming connections. Someone that both can reach has to introduce them (open decision 17). The project lead's limits: no rented servers, no addresses copied by hand, and no exposed IP address or open port without telling the user first in plain words.

## Decision

1. **Nodes in other homes are reached with [iroh](https://github.com/n0-computer/iroh)** (MIT or Apache-2.0), as one more libp2p transport next to QUIC. A node keeps a connection to a public relay, called a *bridge* in Kemloop, and publishes which one under its own key. Others reach it by its peer id. The two ends then try to connect directly; when their routers do not allow it, the bridge keeps carrying the traffic. Rules in [spec/05 §9](../../spec/05-mailbox-protocol.md).
2. **For now the bridges are the public ones of the iroh project**, run by the company n0.computer: free, without an account, "for development and hobby use only", rate-limited and without any promise of availability **[V]** 2026-12-26, [iroh documentation](https://docs.iroh.computer/iroh-services/relays/public). That fits test versions, not a release for the general public. The relay software is open source, and the node accepts others (`--relay`, `--directory`), so moving to bridges of the project or of volunteers needs no change of protocol.
3. **The app asks once**, before anything leaves the Wi-Fi, and says who will see the user's IP address. Until the answer is yes, nothing contacts a bridge. Settings and "My node" can change it at any time.
4. **The contact link introduces the homes.** It carries the peer ids of up to two nodes that the sender uses (`&n=`), and no IP address. Adding a contact is enough: the app uses the contact's nodes, and introduces them to its own (`Meet`), so that all of them become one network and find the same directory nodes.
5. **No port is opened on the router.** iroh can ask the router to do it (UPnP, NAT-PMP); that part is left out of the build.
6. **Post-quantum as everywhere else.** The TLS 1.3 handshake between two Kemloop peers offers X25519MLKEM768 first, also when a bridge carries it. Messages are end-to-end encrypted before that, as always.

## Alternatives considered

- **libp2p's own relay and hole punching** (circuit relay v2, DCUtR). No new dependency, but there are no public relays for it that a project may rely on, so it needs a server.
- **The user's router opens a port** (UPnP). No third party, but it exposes the home, and many providers put homes behind a shared address, where it does not work.
- **Tor onion services.** They would hide IP addresses, but starting takes long, each message takes seconds, and the app would carry a whole Tor client. Worth another look for people who need to hide their address **[A]**.
- **Tailscale, ngrok and similar.** An account and a program for each user.
- **A rented server.** Discarded by the project lead for this stage.
- **Turning it on without asking.** One step less, but it shows the user's IP address to others.

## Consequences

- A phone keeps the nodes of its Wi-Fi that can be reached from outside, also before the user allows it, so that allowing it away from home is enough. Nothing leaves the phone until then.
- Two homes chat after one of them sends a link, if both turned this on. **At least one home needs a computer with its node on**; phones only use nodes.
- **IP addresses.** The nodes a device uses, and the bridge, see its IP address. When the nodes run in the homes of contacts, the contacts see it. A node also tells the peers it connects with its local addresses (such as `192.168.1.20`), so that they can connect directly.
- **What the bridge sees:** IP addresses, peer ids, times and amounts of traffic. It cannot read messages or learn which accounts write to each other. The directory maps a node's peer id to its bridge and is public: whoever has the peer id can find out whether that node is on, and connect to it.
- **If the bridges stop or limit the traffic**, chats between homes stop or slow down until they return or the app uses others. Chats on one Wi-Fi do not depend on them. Messages wait on the nodes for 72 hours.
- Versions up to 0.5.0 do not accept a link with nodes in it. Both people need the new version.
- A home computer sleeps. Nodes that do not answer are left alone for five minutes, so that they do not slow down each message, but with few homes a message can still miss the nodes that the other person reads.
- The dependency is large (126 more crates in `Cargo.lock`) and must follow iroh's stable versions, the only ones the public bridges support. A scheduled test (`public-bridges.yml`) warns when they stop accepting ours.
- Before a public launch the project needs its own bridges (open decision 17).
