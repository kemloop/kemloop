---
description: "How chats work in the Kemloop app: sending, receiving, unread messages, the 72-hour limit and what the notices inside a chat mean."
---

# Send and receive messages in Kemloop

## Send a message

Open a contact, write, and tap the send icon. The first message starts the encrypted chat. Only you and the other person can read it.

The other person does not need to be online. Their message waits, encrypted, on the mailbox nodes.

{% hint style="warning" %}
**Messages wait up to 72 hours.** If the other person does not open Kemloop in that time, the message is deleted from the nodes and never arrives. The app does not show yet whether a message was collected.
{% endhint %}

## Receive messages

The app reads new messages:

* when you open it,
* every 15 seconds while it is on screen,
* when you pull down the chat list.

There are no notifications while the app is closed, so open it from time to time.

## What the notices mean

| Notice | Meaning |
|---|---|
| "Chat started. Messages are end-to-end encrypted." | The encrypted chat is ready |
| "… linked or removed a device" | The other person's devices changed. If you did not expect it, [check with them in person](verify-a-contact.md) |
| "You are no longer in this chat." | You were removed and cannot read later messages |

## Current limits

* Both devices need a node they can reach. That means [the same Wi-Fi, or a node in one of your homes](connect-to-a-network.md).
* Text only: no photos, files, voice messages or calls.
* One-to-one chats only. Groups work in the [command-line tool](../command-line/chat.md).
* The device keeps up to 5,000 messages per chat.
* Two messages sent within the same second may appear in either order.
