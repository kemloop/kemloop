---
description: "Protect your Kemloop account: what happens if you lose the phone or uninstall the app, where keys are stored and how to reduce the risk."
---

# Protect your Kemloop account

{% hint style="danger" %}
**The app has no backup or recovery yet.** If you lose the device, or uninstall the app on Android, the account and its messages are gone, and nobody can restore them.
{% endhint %}

## What to do today

* **Lock your device** with a PIN, password or fingerprint. Kemloop has no lock of its own yet.
* **Do not uninstall the Android app** or clear its data unless you accept losing the account.
* **Keep the system up to date.** Kemloop cannot protect a device that has malware.
* **Do not send anything important.** This is a test version without an audit.
* **Never share your account files** with anyone who offers to help. Whoever has the key is you.

## Where your account is stored

| System | Location | After uninstalling |
|---|---|---|
| Android | The app's private storage, excluded from Android backups | Deleted |
| Windows | `%APPDATA%\Kemloop\Kemloop\account` | Kept |

The keys and the message history are not encrypted by the app itself yet. Android keeps other apps out of them, but someone with full access to an unlocked or rooted device could copy them.

## If you lose your device

1. Tell your contacts through another channel that the old account is no longer yours.
2. Create a new account on another device and share the new link.
3. Ask them to remove the old contact.

On Windows, the node keeps its own data in `%APPDATA%\Kemloop\Kemloop\node`, apart from your account. The [test wallets](test-payments.md) are in `…\wallets` and the test chain in `…\chain`. Wallets have no backup either.

## What is coming

Kemloop already has three recovery methods: moving the account to a new device, a passphrase backup, and shares given to people you trust. They work in the [command-line tool](../command-line/account-recovery.md) and will come to the app.
