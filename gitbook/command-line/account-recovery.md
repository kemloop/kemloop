---
description: "Recover a Kemloop account: move it to a new device, make a passphrase backup, or split the key into shares held by people you trust."
---

# Back up and recover a Kemloop account

Your account is a secret key, so losing it means losing the account. The command-line tool offers three ways to be safe. Set one up **before** you need it.

| Method | When to use it | What you need to recover |
|---|---|---|
| [Move to a new device](#move-to-a-new-device) | You have both devices | The old device |
| [Passphrase backup](#passphrase-backup) | Everyday safety | The backup file and its passphrase |
| [Shares](#shares-for-people-you-trust) | You do not want to depend on one file | Enough shares, for example 3 of 5 |

{% hint style="danger" %}
A backup with its passphrase, or enough shares, gives full control of the account. Treat them like the key itself.
{% endhint %}

These commands run on the device that holds the main key, and restore into a **new, empty** account folder. They recover the account, not old messages.

## Move to a new device

```sh
# New device: shows a QR code with a fingerprint
kemloop recovery receive --out phone.pk

# Old device: use the fingerprint shown by the new one
kemloop recovery send phone.pk --fingerprint kemloop:transfer:… --out id.sealed

# New device: restore, checking that it is the account you expect
kemloop recovery accept id.sealed --account kem1…
```

## Passphrase backup

```sh
kemloop recovery backup --out kemloop.klbk
```

The tool asks for a passphrase. Choose a long one that you use nowhere else: whoever gets the file can try to guess it. Keep the file and the passphrase in different places.

To restore:

```sh
kemloop recovery restore-backup kemloop.klbk
```

## Shares for people you trust

Split the key so that any 3 of 5 shares rebuild it, and fewer reveal nothing:

```sh
kemloop recovery split --threshold 3 --shares 5 --out-dir shares/
```

Give each share to a different person or place, then delete the `shares/` folder. To restore:

```sh
kemloop recovery combine share-1.klsh share-4.klsh share-5.klsh
```

## After recovering

Check that `kemloop identity show` prints your usual address. If a device was stolen, [remove it from your chats](link-devices.md#remove-a-lost-device).

To see all three methods at work, run `scripts/recovery-demo.sh` in the repository.
