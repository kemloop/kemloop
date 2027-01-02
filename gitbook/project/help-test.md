---
description: "Help test Kemloop on real phones and computers: tests still pending, each with short steps, the expected result and what has been tried so far."
---

# Help test Kemloop

Automatic tests run on every change, but they do not replace real phones, routers and people. This page lists what still has to be tried with the published app, **0.10.0**, and the last known result.

Last updated: 2 January 2027.

{% hint style="warning" %}
Use test messages only. Kemloop has not been independently audited.
{% endhint %}

## Before you start

1. [Install or update Kemloop](../get-started/install-kemloop.md) on every device. **Settings** shows the version.
2. A node must be on. Today few people run one, so [turn on yours](../run-a-node/turn-on-my-node.md) on a Windows computer if none answers.
3. Create an account on each device and [add each other](../using-the-app/contacts.md).

## Summary

| Test | State |
|---|---|
| 1. Enter the network with no Wi-Fi in common | Tried in part |
| 2. Two different homes | Pending |
| 3. Message to a device that is off | Pending |
| 4. The computer sleeps and wakes | Pending |
| 5. Update from inside the app | Tried in part |
| 6. Contact link on Android | Pending |
| 7. A node leaves | Pending: needs two computers |
| 8. Several days of use | Pending |
| 9. Pay from a phone | Pending |
| 10. Rewards for a node | Pending |
| 11. The marks of a message | Pending |
| 12. Recover an account on another device | Pending |
| 13. Scan, pay from a chat and name a wallet | Pending |
| 14. Block someone | Pending |
| 15. Notifications with the app closed | Pending |
| 16. A node that stays on | Pending |
| 17. Photos and files | Pending |
| 18. Voice notes | Pending |
| 19. Edit and delete messages | Pending |
| 20. A node goes off with messages in it | Pending |
| 21. Update one side first | Pending |

## The tests

### 1. Enter the network with no Wi-Fi in common

1. On a phone where Kemloop was never installed, turn off Wi-Fi and use mobile data.
2. Install Kemloop and create an account.
3. Open the **Network** tab.
4. Exchange messages with someone on another connection.

**Expected:** within a minute or so the tab says "Connected through 1 node" or more, and messages arrive both ways.

**So far:** passes in the automatic tests, also through the real public bridges. With 0.7.0, a phone on mobile data exchanged messages both ways, but its account and chat already existed. Missing: a new account on a phone that was never on the Wi-Fi of a node.

### 2. Two different homes

1. Each person stays in their own home, on their own Wi-Fi.
2. One of them, or someone else, has a node on.
3. Write to each other, in both directions.

**Expected:** messages arrive both ways, with nothing to set up.

**So far:** not tried.

### 3. Message to a device that is off

1. Close Kemloop on the second device, or turn the device off.
2. Send it more than ten messages, and keep the node on.
3. After ten minutes or more, open Kemloop on the second device.

**Expected:** all the messages arrive, in order, when the app opens. This works for up to 72 hours. For more than about nine, both devices and the node need version 0.9.0, and the second device must have been open once with it.

**So far:** passes in the automatic tests. Not tried on real devices.

### 4. The computer sleeps and wakes

1. Turn on the node, and put the computer to sleep for ten minutes.
2. Wake it, without touching Kemloop.
3. Look at **My node**, and send a message between two other devices.

**Expected:** the node is on again and the message arrives.

**So far:** not tried.

### 5. Update from inside the app

1. With an earlier version installed, wait for the notice or choose **Settings › Look for a new version**.
2. Tap **Update**.
3. Check that your messages are still there. On a computer whose node was on, open **My node**.

**Expected:** the new version opens with the same account and messages, and the node is on.

**So far:** Android offered 0.6.0 by itself. After the update to 0.6.1, the messages were kept and the node of the computer connected again, and both devices were later updated to 0.7.0. To confirm: that Windows updates with the button and opens again by itself.

### 6. Contact link on Android

1. Share your link from **Settings › My code**.
2. On an Android phone with Kemloop, open the link from another app.

**Expected:** Kemloop opens and offers to add the contact. If the browser opens instead, the page helps to copy the link.

**So far:** not tried on a phone.

### 7. A node leaves

1. Turn on the node on two computers, and wait until each one shows another node connected.
2. Send some messages, then turn off one node.
3. Keep writing.

**Expected:** the devices continue through the other node. A message that was only on the node that left waits until it is back.

**So far:** passes in the automatic tests.

### 8. Several days of use

Use Kemloop with another person for a few days and note what fails, when, and on which device.

**So far:** not tried.

### 9. Pay from a phone

1. On a Windows computer with its node on, [turn on the test chain](../using-the-app/test-payments.md).
2. On a phone, use mobile data, create a wallet and get test coins.
3. Pay a wallet of the computer, and then pay back.
4. Close Kemloop on the computer, open it again and look at both wallets.

**Expected:** each payment arrives in a few seconds, and the balances are the same after opening the app again.

**So far:** payments work on a Windows computer with 0.8.2. Closing and opening the app again, and a phone on mobile data, are not confirmed.

### 10. Rewards for a node

1. On the computer of the previous test, open **My node** and choose **Collect in my wallet**.
2. Leave the node on for fifteen minutes.
3. In **Test chain**, raise **Nodes the network needs**, and wait fifteen minutes more.

**Expected:** a reward arrives every 5 minutes, and it grows little by little.

**So far:** passes in the automatic tests.

### 11. The marks of a message

Both devices need version 0.8.0.

1. Turn on airplane mode on a phone, write a message and look at its [mark](../using-the-app/messages.md#follow-your-message).
2. Turn off airplane mode and watch the mark, with Kemloop closed on the other device.
3. Open Kemloop on the other device, and then open the chat.
4. Repeat step 1 and wait two minutes before you turn off airplane mode.

**Expected:** the mark goes from a clock to one check, two checks and two blue checks. In step 4 the app says that the message was not sent and offers to try again. Also note how long messages take to leave on mobile data: with 0.7.0 they were slow.

**So far:** passes in the automatic tests.

### 12. Recover an account on another device

Every device needs version 0.9.0. Use a test account, and two people or devices that have already written to each other.

1. On the first device, [make a backup](../using-the-app/protect-your-account.md#make-a-backup) and save it outside it. Then close Kemloop there and do not open it again.
2. From the contact's device, write two messages.
3. On a third device, or after deleting the app's data on the first one, [recover the account](../using-the-app/protect-your-account.md#recover-your-account).
4. Wait a minute with Kemloop open on both sides, and write in both directions.

**Expected:** the contacts are there, the two messages arrive, and the contact sees the notice of a new device in the same chat, not in a second one. If there was a test wallet, it has its coins when the test chain is on.

**So far:** passes in the automatic tests.

### 13. Scan, pay from a chat and name a wallet

1. On an Android phone, open **Wallet › Send** and touch the button next to **Wallet to pay**. Scan the code that another device shows in **Receive**.
2. Send the address of a wallet in a chat. On the other device, choose **Send TKEM** below the message and pay.
3. Tap that payment and give the wallet a name.

**Expected:** the scanner asks for the camera only the first time and fills in the wallet. The button in the chat opens the payment ready for the amount. The name shows in the payments and in **Send**.

**So far:** passes in the automatic tests, without a real camera. It needs version 0.9.0.

### 14. Block someone

The person who blocks needs version 0.9.0. Use two devices that have already written to each other.

1. On the first device, [block the other person](../using-the-app/contacts.md#block-someone).
2. From the second one, write two messages and wait a minute with Kemloop open on both.
3. On the first device, unblock them in **Settings › Blocked people**.
4. Write in both directions.

**Expected:** while blocked, nothing shows on the first device, and the two messages stay at one check on the second. After unblocking, the chat is back without those two messages, and new ones arrive both ways.

**So far:** passes in the automatic tests.

### 15. Notifications with the app closed

Needs version 0.9.0.

1. On a phone, [turn on notifications](../using-the-app/messages.md#notifications) and close Kemloop.
2. Write to it from another device, and wait five minutes.
3. Leave the phone unused for an hour, and write again.
4. Do the same on a Windows computer, closing only the window.

**Expected:** each time a notification says that there are new messages, without who wrote them. Tell us the phone's model, how long it took, and how much battery Kemloop used in a day.

**So far:** passes on an Android 14 emulator and in the automatic tests on Windows.

### 16. A node that stays on

Needs version 0.10.0, on a Windows computer that is plugged in.

1. In **My node**, turn on the node, **Open with Windows** and **Keep the computer awake**.
2. Restart the computer and sign in, without opening Kemloop. Look for its icon next to the clock.
3. Leave the computer alone for longer than it usually takes to go to sleep.
4. From a phone on mobile data, write to another device.

**Expected:** Kemloop opens by itself without a window, the screen turns off but the computer does not go to sleep, and the message arrives.

**So far:** passes in the automatic tests on Windows, without a real restart or a long wait.

### 17. Photos and files

Both devices need version 0.10.0. Use a phone and a computer, and a photo that you do not mind sharing.

1. On the phone, [send a photo](../using-the-app/messages.md#send-photos-files-and-voice-notes) taken with its camera. Use mobile data.
2. On the computer, open it and save a copy. Look for the place in the details of the copy.
3. Send a document of several megabytes in the other direction, and open it.

**Expected:** both arrive complete, and the copy of the photo does not say where or with which phone it was taken. Tell us how long each one took.

**So far:** passes in the automatic tests, with two devices and a node on one computer.

### 18. Voice notes

Both devices need version 0.10.0.

1. Record a note on a phone, send it and play it on a computer.
2. Do the same in the other direction.
3. Jump to the middle of a note, and try the speeds.

**Expected:** the sound is clear on both, and the device asks for the microphone only the first time.

**So far:** passes in the automatic tests, without a real microphone or speaker.

### 19. Edit and delete messages

Both devices need version 0.10.0.

1. Send three messages. [Edit one and delete another](../using-the-app/messages.md#edit-or-delete-a-message).
2. Close Kemloop on the other device, edit the third one, and open it again there.

**Expected:** the other device shows the new text with **Edited**, and **Message deleted** in place of the deleted one.

**So far:** passes in the automatic tests.

### 20. A node goes off with messages in it

Use two computers with their nodes on and a phone, all with version 0.10.0.

1. Close Kemloop on the phone and write to it from another device.
2. Turn off one of the nodes, and write again.
3. Open Kemloop on the phone. Then turn on the node again.

**Expected:** the messages that the other node has arrive without waiting, and the rest when the first node is back.

**So far:** passes in the automatic tests.

### 21. Update one side first

1. With 0.9.0 on two devices that write to each other, update only one to 0.10.0.
2. Write in both directions.
3. Update the other device and the computer with the node, and write again.

**Expected:** the chat goes on at every step, without losing messages or starting a second chat.

**So far:** passes by hand on one computer, in twelve combinations of versions.

## Tell us the result

Success is useful too. Write in [GitHub Discussions](https://github.com/kemloop/kemloop/discussions), or [open an issue](https://github.com/kemloop/kemloop/issues/new/choose) if something fails, with:

* the number of the test and what happened;
* the app version, and your device and system version;
* the list from **Recent activity**, if something failed. [How to copy it](../run-a-node/turn-on-my-node.md#see-recent-activity).

Leave out addresses, keys, IP addresses and private messages: these pages are public.

## Already tried on real devices

| Test | Version | Result |
|---|---|---|
| A phone finds the node of a computer on the same Wi-Fi, and messages go both ways | 0.4.0 | Passed |
| A phone on mobile data chats through a node at home, after being once on the home Wi-Fi | 0.6.0 | Passed, after some failed attempts that 0.6.1 corrects |
| The node turns off, on and reconnects on Windows | 0.6.1 | Passed |
| A phone on mobile data and a computer at home write to each other through the global network | 0.7.0 | Passed. Messages from the phone were slow to leave; 0.8.0 sends them faster |
| Make a wallet on a phone | 0.8.1 | **Failed**: wallets could not be saved. 0.8.2 corrects it |
| Get test coins, pay and be paid on a Windows computer | 0.8.2 | Passed |
| Pay and be paid on a Windows computer, after updating | 0.9.0 | Passed. The coins and payments from 0.8.2 were still there |

The [status report](https://github.com/kemloop/kemloop/blob/main/docs/status-report.md) has the details.
