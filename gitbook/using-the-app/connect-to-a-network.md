---
description: "How the Kemloop app connects: it finds nodes on your Wi-Fi by itself. How to turn one on, connection messages and how to add an address by hand."
---

# Connect Kemloop to a network

Kemloop delivers messages through **mailbox nodes**: computers that hold encrypted pieces until the other person collects them. The app finds the nodes on your Wi-Fi by itself, so normally there is nothing to set up.

{% hint style="info" %}
There is no public network yet. You need a node on the same Wi-Fi, and any Windows computer with Kemloop can be one.
{% endhint %}

## Connect

1. On a Windows computer, open **My node** and choose **Turn on my node**. Full guide: [Turn on your node](../run-a-node/turn-on-my-node.md).
2. Connect the phones to the same Wi-Fi and open Kemloop on them.
3. On the phone, the **Node** tab shows "Connected through 1 node".

The app keeps looking for a node while it is open and not connected. To search right away, choose **Search again** in the **Node** tab, or pull down the chat list.

## Connection messages

| The app says | What to do |
|---|---|
| "Turn on your node to start chatting" (Windows) | Choose **Turn on my node**, unless another computer already runs one |
| "No node found on this Wi-Fi." or "No node found" | Turn on a node on a computer on this Wi-Fi, then search again |
| "Connecting to the network…" or "Looking for a node…" | Wait a few seconds |
| "Not connected. Pull down to try again." | Check that the node is on and that both devices are on the same Wi-Fi |
| "Connected through 2 nodes" | Everything is working |

## Away from your Wi-Fi

The node in the app serves its own Wi-Fi only. Messages wait on it for up to 72 hours, and a phone collects them when it is back on that Wi-Fi.

## Add a node by hand

This is only for a node that the app does not find, such as one [built from source](../run-a-node/run-a-mailbox-node.md) without the `--lan` option, or one run by someone you know on another network.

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
