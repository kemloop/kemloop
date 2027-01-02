---
description: "Create a Kemloop account without a phone number, email or password. Learn what the account is, where it lives and what your address means."
---

# Create your Kemloop account

Open the app and choose **Create my account**. That is all: there is no form, phone number, email or password.

## What happens when you create it

Your device generates a secret key. That key **is** your account:

* It is stored on your device and is never sent to a server.
* It gives you an **address** that starts with `kem1…`, which other people use to write to you.
* It signs what you send, so others can check that it comes from you.

Accounts are created only in the app or with the [command-line tool](../command-line/install-the-cli.md), never on a website. Be suspicious of any page that offers to create one or asks for your keys.

## Nobody can reset it

No company holds a copy of your key, so nobody can restore it for you. Make a [backup](protect-your-account.md#make-a-backup), and read [Protect your account](protect-your-account.md) before relying on it.

## One account per device, for now

Each installation of the app creates its own account. Using one account on several devices works in the [command-line tool](../command-line/link-devices.md) and is planned for the app.

## Language, text size and appearance

The app is in English. To use it in Spanish, go to **Settings › Language** and choose **Español**. Up to version 0.9.0, it followed your device's language instead.

To make the text larger, go to **Settings › Text size** and choose **Normal**, **Large** or **Largest**.

The app follows the light or dark mode of your device. To fix one, go to **Settings › Appearance** and choose **Light** or **Dark**.

## Next step

The app enters [the global network](connect-to-a-network.md) by itself, so you can [add a contact](contacts.md) right away.
