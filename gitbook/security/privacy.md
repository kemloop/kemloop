---
description: "What data Kemloop keeps on your device, on mailbox nodes and on the chain, who can see it and for how long, including metadata."
---

# Privacy: what is stored where

Kemloop asks for no name, phone number or email, and the app has no analytics or ads. This page explains what data exists and who can see it.

{% hint style="info" %}
This page describes how the software works. It is not a legal privacy policy.
{% endhint %}

## On your device

| Data | Kept until |
|---|---|
| Your secret keys | You delete the app's data |
| Contacts and the names you give them | You remove them |
| Message history, up to 5,000 per chat | You delete the app's data |

## On the mailbox nodes

| Data | Who can read it | Kept until |
|---|---|---|
| Encrypted pieces of messages and files | Only the recipient can decrypt them | Collected, or 72 hours |
| Receipts: sender address, recipient address, time and size | The nodes that hold the packet or the inbox | 72 hours at most |
| Your one-time **public** keys | Anyone who wants to write to you | Used, or up to 60 days |

Nodes also see the IP address of each device that connects, as any internet server does.

{% hint style="warning" %}
**Metadata is visible to nodes.** They cannot read messages, but the nodes involved can learn that one address wrote to another and when. An address is not a name, but it stays the same over time.
{% endhint %}

Anyone on the same Wi-Fi can find out that a computer runs a Kemloop node: devices look for nodes with a short question on the local network, and nodes answer it.

## Chatting outside your Wi-Fi

The app asks before it does this. If you accept, your IP address is visible to your contacts, to other nodes and to a public bridge run by n0.computer. The bridge also sees when and how much data passes, but not its content or your Kemloop address. Your node publishes which bridge it uses, so whoever has your contact link can find out when it is on. You can turn it off in **Settings › Chat outside this Wi-Fi**.

## On the chain

The app does not use the chain yet. When it does, identities and delivery records will be public and permanent. Content will never be there. See [The chain](../how-it-works/chain.md).

## Looking for new versions

From version 0.5.0, the app asks GitHub for the newest version when it opens and about every hour while it is open. GitHub sees your IP address, as any website does, and that the request comes from Kemloop. The app does not send your account, contacts or messages. You can turn this off in **Settings**, with **Tell me about new versions**.

## Recent activity

The app keeps a list of its last 500 events, such as "You sent a message" or "A device connected", with their times. It has no message text, contacts or accounts, and the app never sends it. You can [copy or delete it](../run-a-node/turn-on-my-node.md#see-recent-activity).

## Links and codes

A contact link has your address after the `#` sign and, if you chat outside your Wi-Fi, the identifiers of up to two nodes. It never has an IP address. Browsers do not send that part to the website's server when they open the link.

## How to share less

* Give your code only to people you want to hear from.
* Use [your own node](../run-a-node/turn-on-my-node.md) for a closed group.
* Do not post your address together with your real name.
