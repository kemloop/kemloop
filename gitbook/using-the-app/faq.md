---
description: "Answers about Kemloop: is it free, is it safe, does it need a phone number, what happens to messages, and how it differs from other messengers."
---

# Kemloop FAQ

## General

### Is Kemloop free?

Yes. The app and the source code are free, and chatting with people you know is meant to stay free. Paid services for companies and optional storage are [planned](../project/payments.md).

### Who owns Kemloop?

Nobody owns the network. The code is open source under Apache-2.0, and anyone can run a node.

### Do I need a phone number or email?

No. Your account is a key created on your device.

### Does Kemloop update itself?

From version 0.5.0 it tells you when there is a new version, and you install it with one button. See [Update to a newer version](../get-started/install-kemloop.md#update-to-a-newer-version).

### Is there an iPhone app?

Not yet. It is planned after the Android launch.

## Security

### Is it safe to use now?

Treat it as an experiment. The cryptography follows NIST standards and is tested against independent implementations, but nobody outside the project has audited it.

### What does "post-quantum" mean?

A large quantum computer could break the public-key encryption most apps have relied on. Post-quantum algorithms are designed to resist it. This matters today, because encrypted traffic can be recorded now and decrypted later. See [Post-quantum cryptography](../how-it-works/post-quantum-cryptography.md).

### Can node operators read my messages?

No. They hold encrypted pieces and have no keys. They can see some [metadata](../security/privacy.md), such as when and how much is sent. From version 0.10.0, they do not store who writes to whom.

### Can I recover my account if I lose my phone?

Yes, if you saved a backup before: from version 0.9.0, **Settings › Account backup** makes one. Without it, no. See [Protect your account](protect-your-account.md).

## Messages

### How long do messages last?

On the nodes, until they are collected or for up to 72 hours. On your device, until you remove the app or its data.

### Can I use it without internet?

On your own Wi-Fi, yes, once the app is installed and a Windows computer has [its node turned on](../run-a-node/turn-on-my-node.md).

### Can I send photos and voice notes?

Yes, from version 0.10.0, and files too, of up to 10 MB. See [Send photos, files and voice notes](messages.md#send-photos-files-and-voice-notes).

### Can I chat with someone in another house?

Yes, from version 0.7.0, from any internet connection and without setting anything up, while some node of the network is on. See [The global network](connect-to-a-network.md).

### Is it a blockchain messenger?

Messages never go on a chain. The project includes a [chain](../how-it-works/chain.md) for identities, delivery records and future payments, which the app uses only to [try out payments](test-payments.md).

## Payments

### Is there a Kemloop token or coin?

Nothing is for sale. The coins you can [try out](test-payments.md) have no value. If someone offers you one, it does not come from this project. See [Payments and network economy](../project/payments.md).
