---
description: "Add someone on Kemloop with their contact link, QR code or kem1 address. Share your own code, and rename, remove or block contacts."
---

# Add and manage Kemloop contacts

There is no public directory and the app never reads your phone's address book. People find you only if you give them your code.

## Invite friends

From version 0.8.1, choose **Invite friends** in the menu **⋮** at the top of **Chats** (or **Settings › Invite friends**) and pick WhatsApp or any other app. On Windows the invitation is also copied, so you can paste it in any chat.

The link opens a page with the downloads. After installing the app and creating an account, the person opens your invitation again to add you. If Kemloop does not open with it, the page has a button to copy the link, to paste in **Add contact**.

The invitation has your address and nothing else about you: whoever receives it can write to you. Kemloop does not count or track invitations.

## Share your code

1. In **Chats**, open the menu **⋮** at the top and choose **My code**, or open **Settings › My code**.
2. Show the QR code, or choose **Share link** or **Copy link**.

The link looks like `https://kemloop.com/add#kem1…`. It may also name up to two nodes that you use, without any IP address. If Kemloop does not open with it, the page has the downloads and helps to copy the link. Anyone who has it can write to you, so share it as you would share a phone number.

## Add someone

1. In **Chats**, open the menu **⋮** at the top and choose **Add contact**.
2. Paste their link or their `kem1…` address.
3. Write the name you want to see, and choose **Save**.

The name stays on your device. The other person is not told which name you chose, or that you added them.

{% hint style="info" %}
**About QR codes.** The app has no scanner for contacts yet. You can scan the code with your phone's camera app, but depending on the phone the link may open in the browser instead of in Kemloop. If so, copy the link and paste it in **Add contact**. On Windows, always paste it.
{% endhint %}

## Someone wrote to you first

A chat from a person you have not added appears as **Not in your contacts**, with a shortened address. Open it and use the add icon at the top to save them. From version 0.9.0, a bar above the chat also lets you block them. They do not learn that you read their messages until you add them or answer.

## Rename or remove a contact

Open the chat and tap the information icon at the top. There you can rename the contact, remove it, and see its full address.

## Block someone

Needs version 0.9.0 or later. Open the chat, tap the information icon at the top and choose **Block**. If the person is not in your contacts, **Block** is above the chat.

* Their messages no longer reach you, and the chat leaves your list.
* They are not told. Their messages stay at one check, as if your device were off.
* To undo it, open **Settings › Blocked people** and choose **Unblock**. The chat comes back with its earlier messages, but what they wrote meanwhile is lost.
* A [backup of your account](protect-your-account.md) made afterwards keeps the block.

Blocking is for one account: the same person can create another one and write to you again. It does not affect payments to your [test wallets](test-payments.md).

## Messages when adding

| The app says | Meaning |
|---|---|
| "That is not a Kemloop link or code." | Part of the link is missing; copy it again |
| "That is your own code." | You pasted your own link instead of theirs |
| "That contact is already in your list." | You added them before, perhaps with another name |
| "You blocked this person…" | Unblock them first in **Settings › Blocked people** |
