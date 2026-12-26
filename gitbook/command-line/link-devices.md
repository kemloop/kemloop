---
description: "Use one Kemloop account on several devices: link a new device with a QR fingerprint, add it to chats, and unlink a lost phone."
---

# Link several devices to one Kemloop account

Each device gets its own key, approved by the device that created the account. The main key never leaves its device, and you can remove a lost device without changing your address.

{% hint style="info" %}
Linking works in the command-line tool. The app does not have it yet.
{% endhint %}

## Link a device

**1. On the new device**, create its key. The command shows a QR code with the fingerprint:

```sh
kemloop device new --out laptop.klvk
```

**2. On the device that holds the main key**, approve it. Use the fingerprint that the new device shows, not one sent with the file:

```sh
kemloop device link laptop.klvk --fingerprint kemloop:link:3f9a… --out laptop.kldc
```

**3. Back on the new device**, install the certificate:

```sh
kemloop device install laptop.kldc
kemloop device show
```

`device show` prints the same `kem1…` address as your main device, and the new device's own fingerprint.

## Add it to your chats

The new device creates a [key package](chat.md) and any device of your account adds it to each conversation with `kemloop chat add`.

## Remove a lost device

Find its fingerprint and remove it from each conversation:

```sh
kemloop chat list
kemloop chat unlink <id> <fingerprint> --out unlink.commit
```

Deliver `unlink.commit` to the members. The lost device cannot read messages sent afterwards. It can still read what it already had.

## If you lose the main device

You need a [backup or shares](account-recovery.md) to recover the main key. Linked devices do not hold it.
