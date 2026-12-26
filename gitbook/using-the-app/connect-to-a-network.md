---
description: "The Kemloop app enters the global network by itself, from any internet connection. Who sees your IP address, connection messages, and how to turn it off."
---

# The global network

Kemloop delivers messages through **mailbox nodes**: computers that hold encrypted pieces until the other person collects them. From version 0.7.0, the app finds the nodes of the global network by itself, from any internet connection. There is nothing to set up.

{% hint style="info" %}
The nodes run on computers of people who use Kemloop. The network is new and small: when no node is on, messages wait. [Turning on yours](../run-a-node/turn-on-my-node.md) helps everyone.
{% endhint %}

## See the network

The **Network** tab (**My node** on a computer) shows how many nodes answer now and which ones your device uses. It does not show where they are.

## Connection messages

| The app says | What to do |
|---|---|
| "Connecting to the network…" or "Looking for a node…" | Wait a few seconds |
| "No node of the network is answering" or "No node found" | Check your internet connection. If it works, no node is on: turn one on, or wait |
| "Turn on your node to strengthen the network" (Windows) | No other node answers. Choose **Turn on my node** |
| "Not connected. Pull down to try again." | Check your internet connection |
| "Connected through 2 nodes" | Everything is working |

## Who sees what

| Who | Sees | Does not see |
|---|---|---|
| Your contacts | Your messages to them | Your IP address |
| Nodes | Which Kemloop address writes to which, and when | Your messages, your IP address |
| The public bridge | Your IP address, and when and how much data passes | Your messages, your Kemloop address |

All connections outside your own network pass through a **public bridge**. Bridges are run by n0.computer, the company behind the open-source project [iroh](https://www.iroh.computer). They are free, meant for tests, and come without a guarantee. If they stop, the global network stops until they return; devices on the same Wi-Fi as a node keep working.

## Turn it off

In **Settings**, turn off **Global network**. Kemloop then only works with nodes on your own network, and shows your IP address to nobody outside it. If your account is from an earlier version, the app explains the global network and asks you before connecting.

## Add a node by hand

This is only for a node that the app does not find, such as one [built from source](../run-a-node/run-a-mailbox-node.md) without the `--lan` option on your own network, or one with a public address run by someone you know.

1. Open **Settings › Network**.
2. Enter the node addresses, one per line.
3. Save. The app connects right away, and keeps using the nodes it finds by itself too.

Everyone who wants to chat together must use nodes of the same network. An address looks like this:

```text
/ip4/192.168.1.20/udp/4100/quic-v1/p2p/12D3Koo…
```

| Part | Meaning |
|---|---|
| `/ip4/192.168.1.20` | The IP address of the computer that runs the node |
| `/udp/4100/quic-v1` | The port and the transport, QUIC over UDP |
| `/p2p/12D3Koo…` | The node's own identifier; copy it completely |

## Next step

[Add a contact](contacts.md).
