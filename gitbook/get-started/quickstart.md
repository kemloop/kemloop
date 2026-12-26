---
description: "Send your first post-quantum encrypted message with Kemloop: install the app on two devices, connect them to a node, add each other and chat."
---

# Quickstart: send your first Kemloop message

This guide takes two people, or two devices, from nothing to a working chat.

## Before you start

* Two devices with Android 8.0 or later, or Windows 10 or later.
* The address of at least one mailbox node that both devices can reach. There is no public network yet, so either someone gives you an address or you [run a node](../run-a-node/run-a-mailbox-node.md) yourself.

## Steps

{% stepper %}
{% step %}
### Install the app on both devices

Follow [Download and install](install-kemloop.md).
{% endstep %}

{% step %}
### Create an account on each one

Open Kemloop and choose **Create my account**. It asks for no phone number, email or password.
{% endstep %}

{% step %}
### Connect both to the same network

Go to **Settings › Network** and enter the node addresses, one per line. A node address looks like this:

```text
/ip4/192.168.1.20/udp/4100/quic-v1/p2p/12D3Koo…
```

The banner at the top of the chat list disappears when the app is connected.
{% endstep %}

{% step %}
### Share your code

On the first device, open **My code** and choose **Share link** or **Copy link**. Send the link to the other person in any way you like.
{% endstep %}

{% step %}
### Add each other

On the other device, choose **Add contact**, paste the link, write a name and choose **Save**. Do the same in the other direction so that both see a name.
{% endstep %}

{% step %}
### Write

Open the contact, write a message and send it. While the other app is open, the message arrives within about 15 seconds.
{% endstep %}
{% endstepper %}

{% hint style="info" %}
**"… has not opened Kemloop yet"** means that the other device has not been online with these nodes. Open the app there once, wait until it is connected, and send again.
{% endhint %}

## Next steps

* [Check who you are talking to](../using-the-app/verify-a-contact.md)
* [Protect your account](../using-the-app/protect-your-account.md)
* [Troubleshooting](../using-the-app/troubleshooting.md)
