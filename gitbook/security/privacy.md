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
| Message history, up to 5,000 per chat, with its photos, files and voice notes | You delete the app's data |

## In what you send

From version 0.10.0 you can send photos, files and voice notes. When you send a photo, the app draws it again, so the place, the date and the phone that took it stay out. Voice notes carry none of that either, and the app uses the microphone only while you record. Other files, videos included, go with everything they have inside.

## On the mailbox nodes

| Data | Who can read it | Kept until |
|---|---|---|
| Encrypted pieces of messages and files | Only the recipient can decrypt them | Collected, or 72 hours |
| Receipts: time and size. Up to version 0.9.0, also sender and recipient address | The nodes that hold the packet or the inbox | 72 hours at most |
| Your one-time **public** keys | Anyone who wants to write to you | Used, or up to 60 days |
| Two **public** keys that stand in when those run out | Anyone who wants to write to you | Up to 30 days |

A node on your own Wi-Fi also sees the IP address of your device there. From version 0.7.0, other nodes do not see your IP address.

{% hint style="warning" %}
**From version 0.10.0, nodes do not store who writes to whom.** They keep messages in boxes that only the people in the chat recognise and that change every day. Both people and a node need that version. With an earlier one, the nodes involved can learn that one address wrote to another and when.

Nodes never read messages, but they still see that an address exists, that someone new wrote to it, and when and how much is sent. While your app is connected, a node can also relate your address to the boxes that it asks for.
{% endhint %}

Anyone on the same Wi-Fi can find out that a computer runs a Kemloop node: devices look for nodes with a short question on the local network, and nodes answer it.

## In the global network

From version 0.7.0 the app enters the global network by itself; it says so above **Create my account**. Outside your own network, all connections pass through a public bridge run by n0.computer, which sees your IP address and when and how much data passes, but not its content or your Kemloop address. Neither nodes nor contacts see your IP address.

If you turn on a node, it is listed for anyone to use, by its own identifier and without your IP address. It publishes which bridge it uses, which hints at your region of the world, and others can tell when it is on.

You can turn this off in **Settings › Global network**.

## On the chain

The app does not put your chat account, messages or delivery records on a chain.

From version 0.8.2 you can [try payments](../using-the-app/test-payments.md) on a test chain. **Payments are public**: anyone who can use that chain can see which wallet paid which, when and how much. They have no names, IP addresses or places. A wallet has its own key, unrelated to your chat account. Moving coins between your own wallets relates them, and a wallet that collects rewards belongs to someone with a node. The names you give to other people's wallets stay on your device and in your account backup.

On Android, the app asks for the camera only when you open the scanner to pay. Codes are read on the phone, and no picture is kept or sent.

When identities and delivery records reach the chain, they will be public and permanent. Content will never be there. See [The chain](../how-it-works/chain.md).

## Looking for new versions

From version 0.5.0, the app asks GitHub for the newest version when it opens and about every hour while it is open. GitHub sees your IP address, as any website does, and that the request comes from Kemloop. The app does not send your account, contacts or messages. You can turn this off in **Settings**, with **Tell me about new versions**.

## Recent activity

The app keeps a list of its last 500 events, such as "You sent a message" or "A device connected", with their times. It has no message text, contacts or accounts, and the app never sends it. You can [copy or delete it](../run-a-node/turn-on-my-node.md#see-recent-activity).

## Links and codes

A contact link has your address after the `#` sign and, in the global network, the identifiers of up to two nodes. It never has an IP address. Browsers do not send that part to the website's server when they open the link.

## How to share less

* Give your code only to people you want to hear from.
* Turn off **Global network** and use [your own node](../run-a-node/turn-on-my-node.md) for a closed group on one Wi-Fi.
* Do not post your address together with your real name.
