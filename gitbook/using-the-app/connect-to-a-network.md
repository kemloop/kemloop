---
description: "Connect the Kemloop app to mailbox nodes in Settings, Network. Node address format, connection messages and how to test on your own Wi-Fi."
---

# Connect Kemloop to a network

Kemloop delivers messages through **mailbox nodes**: computers that hold encrypted pieces until the other person collects them. The app needs the address of at least one.

{% hint style="info" %}
There is no public network yet, so the list is empty when you install the app. A later version will fill it in for you.
{% endhint %}

## Add the nodes

1. Open **Settings › Network**.
2. Enter the node addresses, one per line.
3. Save. The app connects right away.

Everyone who wants to chat together must use nodes of the same network.

## What a node address looks like

```text
/ip4/192.168.1.20/udp/4100/quic-v1/p2p/12D3Koo…
```

| Part | Meaning |
|---|---|
| `/ip4/192.168.1.20` | The IP address of the computer that runs the node |
| `/udp/4100/quic-v1` | The port and the transport, QUIC over UDP |
| `/p2p/12D3Koo…` | The node's own identifier; copy it completely |

## Where to get one

* **From someone who runs a node.** Ask them for the complete address.
* **From your own computer.** Follow [Run a mailbox node](../run-a-node/run-a-mailbox-node.md). Phones on the same Wi-Fi can then use it, and nothing leaves your home network.

## Connection messages

| The app says | What to do |
|---|---|
| "No network set yet" | Add at least one node address |
| "Connecting to the network…" | Wait a few seconds |
| "Not connected. Pull down to try again." | Check the address, that the node is running, and that both are on the same network |
| "Connected through 2 nodes" (in Settings) | Everything is working |

## Next step

[Add a contact](contacts.md).
