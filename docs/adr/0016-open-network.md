# ADR 0016: One open network that devices enter by themselves

Status: **accepted** (2026-12-26, project lead). It changes points 3 and 4 of [ADR 0014](0014-chat-between-homes.md), and its direct connections.

## Context

With ADR 0014 two homes chat after someone shares a link, turns on "Chat outside this Wi-Fi", and connects the phone to the home Wi-Fi once. The project lead tried it on mobile data and asked for something else: whoever opens the app should be in one global network of nodes, from any internet connection, see that network, and never deal with the Wi-Fi. The limits stay the same: no rented servers and no addresses copied by hand. The project lead also asked what is best for security, given that the IP address was shown to nodes and contacts.

## Decision

1. **Entry slots.** Nodes that offer themselves write their peer id in one of 8 public slots, and a new device reads them ([spec/05 §10](../../spec/05-mailbox-protocol.md)). The slots are records in the directory that ADR 0014 already uses, under keys that anyone derives from the network's name and the hour. Any node leads to the others through Kademlia, and a device also remembers up to 16 nodes for the next time.
2. **Outside the own network, everything goes through the bridge.** iroh runs without its IP transport, so the two ends never learn each other's IP address. Nodes stop announcing their IP addresses, and a device connects directly only to addresses it was given by its user or found on its own local network: a false node cannot make it show its address.
3. **On by default, said before.** The screen that creates the account says, above the button, that the app connects by itself and who sees what. Accounts from earlier versions read the same and choose; until then nothing changes for them. The switch leaves the node tab, and a single one, "Global network", stays in Settings for who does not want the bridge to see their IP address.
4. **A node that is on serves everyone.** Its owner reads so next to the button. Limits: 4 GiB of messages and 1 GiB of directory, 512 incoming connections, 1200 requests per minute and peer. A full node refuses, and senders go on to the next one. Expired keys and the certificates of devices without keys are deleted every hour.
5. **The app shows the network**: how many nodes answer now, and which ones this device uses, without places. Nobody measures or publishes locations.

## Alternatives considered

- **A list of nodes on kemloop.com, signed by the project.** Harder to abuse, but the project would have to add and remove each volunteer's computer by hand, and one person's home computer would be named in a public file for good. It remains a good addition once there are nodes that are always on.
- **The BitTorrent DHT (mainline).** No company in the middle, but announcing there publishes the node's IP address, and many mobile networks block or slow it down.
- **Direct connections when possible** (as in ADR 0014). Faster and lighter for the bridges, but any stranger's node would see the IP address of the people who use it.
- **Asking on a separate screen.** One more step, against what was asked, for the same information.

## Consequences

- Two people with new phones chat without a shared Wi-Fi, through nodes of people they do not know. When a node leaves, the app enters again through another.
- **The network exists only while someone's node is on.** Today that is one home computer. With one node there is no spare: if it is off, nobody sends or receives, and what it kept waits, up to 72 hours, until it is back. With 3 or more, messages survive some of them leaving (spec/05 §2). Being always available needs volunteers' nodes in several homes, some always on.
- **Dependence on one company.** The bridges and the directory are run by n0.computer, free, for "development and hobby use", rate-limited and without guarantee. That company can see the IP address of every user, the nodes they connect to, times and amounts, though no contents or account addresses. All traffic outside the own network now passes there. This fits a test with few people; own or volunteer bridges are needed before a public launch (open decision 17), ideally of several operators.
- **Nodes see metadata.** Receipts name sender and recipient, so the nodes that carry a message learn which account writes to which and when. With an open network they are strangers' nodes. The app says it. Hiding it needs a new receipt format (open point in spec/05).
- **Anyone can write in the slots**: fill them with false or malicious nodes, or erase entries, and so keep new devices out for a while. Those that already know a node are not affected. Entries are signed by the node they name, and the keys change every hour, so a slot cannot be blocked for long without repeating the effort. A malicious node can drop messages, not read them.
- **Limits by peer do not stop someone with many identities**, who can fill a node for up to 72 hours. A real cost for abuse comes with the anti-spam deposit (phase 4).
- A node publishes the bridge it uses, which hints at its region of the world.
