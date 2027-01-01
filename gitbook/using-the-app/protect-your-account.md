---
description: "Protect your Kemloop account: what happens if you lose the phone or uninstall the app, where keys are stored and how to reduce the risk."
---

# Protect your Kemloop account

{% hint style="danger" %}
**Without a backup, losing the device means losing the account.** The same happens if you uninstall the app on Android. Nobody can restore it for you.
{% endhint %}

## Make a backup

Needs version 0.9.0 or later.

1. Open **Settings** and tap **Account backup**.
2. Write a password of at least 12 characters, or tap **Suggest one**. Keep it somewhere safe, apart from the file.
3. Tap **Save the backup** and choose where. Pick a place outside the device, for example your cloud storage or another computer.

The file holds your account, your contacts and, unless you turn it off, your [test wallets](test-payments.md). **It does not hold your messages.** Make a new one when Settings says that the last one lacks contacts or wallets.

{% hint style="warning" %}
Whoever has the file **and** the password can use your account. If you forget the password, the file is useless: nobody can reset it.
{% endhint %}

## Recover your account

1. [Install Kemloop](../get-started/install-kemloop.md) on the new device.
2. On the first screen, tap **I already have an account** instead of creating one.
3. Choose the file, write its password and tap **Recover my account**.

Your contacts do not have to do anything. Once you are both online, the chat goes on, they see a notice that you use a new device, and what they wrote meanwhile arrives. They also need version 0.9.0 or later; with an earlier one they see a second chat with you.

Use the account on **one device at a time**. If you still have the old one, stop using Kemloop there.

## What to do today

* **Lock your device** with a PIN, password or fingerprint. Kemloop has no lock of its own yet.
* **Make a backup** before you uninstall the Android app or clear its data.
* **Keep the system up to date.** Kemloop cannot protect a device that has malware.
* **Do not send anything important.** This is a test version without an audit.
* **Never share your account files** with anyone who offers to help. Whoever has the key is you.

## Where your account is stored

| System | Location | After uninstalling |
|---|---|---|
| Android | The app's private storage, excluded from Android backups | Deleted |
| Windows | `%APPDATA%\Kemloop\Kemloop\account` | Kept |

The keys and the message history are not encrypted by the app itself yet. Android keeps other apps out of them, but someone with full access to an unlocked or rooted device could copy them.

## If you lose your device without a backup

1. Tell your contacts through another channel that the old account is no longer yours.
2. Create a new account on another device and share the new link.
3. Ask them to remove the old contact.

On Windows, the node keeps its own data in `%APPDATA%\Kemloop\Kemloop\node`, apart from your account. The [test wallets](test-payments.md) are in `…\wallets` and the test chain in `…\chain`.

## What is coming

Using one account on several devices at once, and moving it with a QR code. The [command-line tool](../command-line/account-recovery.md) already links devices, and can also split the key into shares for people you trust.
