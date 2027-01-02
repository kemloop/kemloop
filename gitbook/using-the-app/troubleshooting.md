---
description: "Fix common Kemloop problems: the app is not connected, a contact cannot be reached, messages do not arrive, or the app will not install."
---

# Kemloop troubleshooting

## See what failed

From version 0.5.0, the app keeps a list of what it did. Open the **My node** tab (**Network** on a phone), choose **See all** next to **Recent activity**, and turn on **Only problems**. Each problem shows its time and a technical detail. See [Recent activity](../run-a-node/turn-on-my-node.md#see-recent-activity).

## The app is not connected

1. Check that the device has internet, and that **Settings › Global network** is on.
2. Open the **Network** tab and choose **Search again**.
3. If no node is found, none may be on. On a Windows computer, turn on **My node**, with Kemloop open and the computer awake.
4. If the computer shows a notice about Windows, choose **Allow** and answer **Yes**.
5. If it still finds nothing, turn off the VPN and try another connection. The public bridge may also be unavailable for a while; devices on the same Wi-Fi as a node keep working.

If you typed an address by hand, it must be complete, end in `/p2p/12D3Koo…` and be on its own line. A router can give a computer a new IP address after a restart, and then the address changes. For a node built from source, the computer's firewall must allow its UDP port.

## "… cannot receive messages right now"

The other person's app leaves keys on the nodes the first time it connects, and you need one to write to them. Ask them to open Kemloop, wait until it is connected, and try again.

If it worked before, they may not have opened Kemloop for a month. With a version earlier than 0.9.0, on their device, on yours or on the node, it also happens after some ten messages while they are offline. Opening the app publishes new keys.

Before version 0.9.0 this message said "… has not opened Kemloop yet".

## A message says that it was not sent

From version 0.8.0, this appears after about a minute without a way to send it. Check your internet connection and that a node is on, and use the button to try again. The [marks of a message](messages.md#follow-your-message) show how far each one got.

## My messages do not arrive

* The other person must open the app: it does not receive messages while closed.
* Both of you need version 0.7.0 or later with **Settings › Global network** on, unless you share a Wi-Fi with a node.
* A node must be on. If the only one that had the message is off, the message waits until it is back.
* Before version 0.10.0, one message whose node was off could hold back the ones after it. Update the device that receives.
* Messages are deleted after 72 hours without being collected. From version 0.10.0, your message then shows a warning and the button **Send again**.
* Set the date and time of both devices to automatic. Nodes refuse messages from a device whose clock is wrong.

## A photo, a file or a voice note does not arrive

* Both devices need version 0.10.0 or later.
* Something large takes longer to leave on a slow connection. Its [mark](messages.md#follow-your-message) tells how far it got.
* To record, allow the microphone to Kemloop in the device's settings.

## The app is in English after an update

From version 0.10.0 the app is in English until you choose another language. Go to **Settings › Language** and choose **Español**.

## My node is off after an update

Open **My node** and choose **Turn on my node**. From version 0.6.1, the app keeps trying for 30 seconds if the node cannot start at first.

## A test payment does not work

See [If something fails](test-payments.md#if-something-fails) on the page about test payments.

## Android will not install the app

* **"App not installed" over an older version:** the versions were signed with different keys. You must uninstall the old one, which **deletes its account**.
* **Blocked source:** allow your browser to install apps when Android asks.
* **Android version:** Android 8.0 or later is required.

## Windows shows a blue warning

The installer is not signed yet, so SmartScreen does not know it. [Check the file](../security/verify-downloads.md), then choose **More info** and **Run anyway**.

## The QR code opens the browser

Copy the link and paste it in **Add contact**. See [About QR codes](contacts.md).

## Still stuck?

Ask in [GitHub Discussions](https://github.com/kemloop/kemloop/discussions), or [open an issue](https://github.com/kemloop/kemloop/issues/new/choose) if something is broken. Include the app version from **Settings**, your system version and, if it helps, the list copied from **Recent activity**. Read the list before you post it, because an error can contain a network address. Leave out addresses, keys and private messages: issues are public.

For a security problem, follow [Report a vulnerability](../security/report-a-vulnerability.md) instead.
