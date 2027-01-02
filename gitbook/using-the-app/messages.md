---
description: "How chats work in the Kemloop app: messages, photos, files and voice notes, editing and deleting, the 72-hour limit and what the notices mean."
---

# Send and receive messages in Kemloop

## Send a message

Open a contact, write, and tap the send icon. The first message starts the encrypted chat. Only you and the other person can read it. On a computer, Enter sends and Shift+Enter starts a new line.

The other person does not need to be online. Their message waits, encrypted, on the mailbox nodes.

{% hint style="warning" %}
**Messages wait up to 72 hours.** If the other person does not open Kemloop in that time, the message is deleted from the nodes and never arrives.
{% endhint %}

## Send photos, files and voice notes

From version 0.10.0, on both sides.

* **Photo or file:** tap the button next to the text, choose one and look at it before you send it. The limit is 10 MB.
* **Voice note:** tap the microphone to start, and then send the note or discard it. It can last 10 minutes. The device asks for the microphone the first time.

Photos leave without the place, the date or the phone that took them. Voice notes carry no date, place or device either. **Other files go as they are**: a video, for example, can carry the place where it was recorded.

A photo from someone who is not in your contacts stays closed until you tap it. Tap a file to save a copy. In a voice note you can jump to any moment and change the speed.

## Edit or delete a message

From version 0.10.0, on both sides. Press and hold a message you sent, or right-click it on a computer, and choose **Edit** or **Delete**. Photos, files and voice notes can be deleted, but not edited.

The message changes on the other device too, and it says **Edited** or **Message deleted**. With an earlier version, the other person goes on seeing the original. Copies that they already made cannot be removed.

## Follow your message

From version 0.8.0, the message shows as soon as you send it. You can write without a connection: it leaves when there is one. The mark next to the time tells how far it got:

| Mark | Meaning |
|---|---|
| Clock | Waiting to leave |
| One check | Sent: it waits on the nodes |
| Two checks | It arrived at the other person's device |
| Two blue checks | The other person opened the chat |

If a message cannot leave for about a minute, the app says that it was not sent and shows a button to try again.

From version 0.10.0, a message that nobody confirmed in 3 days shows a warning, because the nodes no longer keep it. Choose **Send again** if you still want it to arrive. If it had arrived after all, the other person sees it twice.

Arrived and read need version 0.8.0 on both sides; with an earlier one, the mark stays at one check. Only people you added or wrote to learn that you received or read their messages. This cannot be turned off yet.

## Receive messages

The app reads new messages:

* when you open it,
* every 15 seconds while it is on screen, and every 5 with a chat open,
* when you pull down the chat list.

While the app is closed, it tells you only if you turn on notifications.

If the app closes while it is reading, the messages appear when you open it again (from version 0.9.0).

## Notifications

Needs version 0.9.0 or later. Touch **Turn on** in the card above your chats, or in **Settings › Message notifications**. They say how many messages you have, never who wrote or what, and no other company takes part.

* **On Android**, Kemloop looks about every 2 minutes, shows a small fixed icon and uses some battery. To avoid the icon, turn off **Fast notifications**: they can then be 15 minutes late, or hours if the phone is not being used. Some phones close apps in the background; if yours does, allow Kemloop in its battery settings.
* **On Windows**, closing the window leaves Kemloop next to the clock, with your node working. To close it completely, right-click its icon and choose **Quit Kemloop**. After you restart the computer, open Kemloop once, or let it [open with Windows](../run-a-node/turn-on-my-node.md#keep-it-on).

## What the notices mean

| Notice | Meaning |
|---|---|
| "Chat started. Messages are end-to-end encrypted." | The encrypted chat is ready |
| "… linked or removed a device" | The other person's devices changed. If you did not expect it, [check with them in person](verify-a-contact.md) |
| "You are no longer in this chat." | You were removed and cannot read later messages |

## Current limits

* Messages need [a node that is on](connect-to-a-network.md).
* No calls.
* One photo or file at a time, of up to 10 MB. A Windows computer cannot open photos in the HEIC format of some phones to send them as photos.
* One-to-one chats only. Groups work in the [command-line tool](../command-line/chat.md).
* The device keeps up to 5,000 messages per chat.
