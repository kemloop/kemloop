---
description: "How the Kemloop app connects: it finds nodes on your Wi-Fi by itself. How to turn one on, connection messages and how to add an address by hand."
---

# Connect Kemloop to a network

Kemloop delivers messages through **mailbox nodes**: computers that hold encrypted pieces until the other person collects them. The app finds the nodes on your Wi-Fi by itself, so normally there is nothing to set up.

{% hint style="info" %}
There is no public network yet. You need a node on the same Wi-Fi or in the home of a contact, and any Windows computer with Kemloop can be one.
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

## Chat with people in other homes

From version 0.6.0, Kemloop can also work outside your Wi-Fi. No router settings, open ports or typed addresses are needed.

1. In each home, choose **Turn on** when the app asks "Chat outside this Wi-Fi too?". You can change it later in **Settings › Chat outside this Wi-Fi**.
2. In at least one of the homes, a Windows computer has [its node on](../run-a-node/turn-on-my-node.md).
3. The person in the home with the node sends their link from **My code**, and the other one [adds it](contacts.md).

### Use your own node away from home

Your phone can also reach your node over mobile data or another Wi-Fi. Turn on **Chat outside this Wi-Fi** on both the computer and the phone, and connect the phone once to your home Wi-Fi while the node is on, so that it learns which node is yours. The computer must stay awake, with Kemloop open.

Install version 0.6.1 or later on both. It finds the node more reliably on slow mobile networks.

{% hint style="warning" %}
**Your IP address becomes visible** to your contacts, to other Kemloop nodes and to the public bridge that connects the homes. An IP address shows your internet provider and your approximate area. None of them but your contact can read your messages.
{% endhint %}

The bridges are run by n0.computer, the company behind the open-source project [iroh](https://www.iroh.computer). They are free, meant for tests, and come without a guarantee. If they stop, chats between homes wait until they return, and chats on one Wi-Fi continue. While this is off, a phone away from home collects its messages when it is back.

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
