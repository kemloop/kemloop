---
description: "How chats work in the Kemloop app: sending, receiving, unread messages, the 72-hour limit and what the notices inside a chat mean."
---

# Send and receive messages in Kemloop

## Send a message

Open a contact, write, and tap the send icon. The first message starts the encrypted chat. Only you and the other person can read it.

The other person does not need to be online. Their message waits, encrypted, on the mailbox nodes.

{% hint style="warning" %}
**Messages wait up to 72 hours.** If the other person does not open Kemloop in that time, the message is deleted from the nodes and never arrives.
{% endhint %}

## Follow your message

From version 0.8.0, the message shows as soon as you send it. You can write without a connection: it leaves when there is one. The mark next to the time tells how far it got:

| Mark | Meaning |
|---|---|
| Clock | Waiting to leave |
| One check | Sent: it waits on the nodes |
| Two checks | It arrived at the other person's device |
| Two blue checks | The other person opened the chat |

If a message cannot leave for about a minute, the app says that it was not sent and shows a button to try again.

Arrived and read need version 0.8.0 on both sides; with an earlier one, the mark stays at one check. Only people you added or wrote to learn that you received or read their messages. This cannot be turned off yet.

## Receive messages

The app reads new messages:

* when you open it,
* every 15 seconds while it is on screen, and every 5 with a chat open,
* when you pull down the chat list.

There are no notifications while the app is closed, so open it from time to time.

## What the notices mean

| Notice | Meaning |
|---|---|
| "Chat started. Messages are end-to-end encrypted." | The encrypted chat is ready |
| "… linked or removed a device" | The other person's devices changed. If you did not expect it, [check with them in person](verify-a-contact.md) |
| "You are no longer in this chat." | You were removed and cannot read later messages |

## Current limits

* Messages need [a node that is on](connect-to-a-network.md).
* Text only: no photos, files, voice messages or calls.
* One-to-one chats only. Groups work in the [command-line tool](../command-line/chat.md).
* The device keeps up to 5,000 messages per chat.
