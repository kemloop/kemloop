---
description: "Fix common Kemloop problems: the app is not connected, a contact cannot be reached, messages do not arrive, or the app will not install."
---

# Kemloop troubleshooting

## See what failed

From version 0.5.0, the app keeps a list of what it did. Open the **My node** tab (**Node** on a phone), choose **See all** next to **Recent activity**, and turn on **Only problems**. Each problem shows its time and a technical detail. See [Recent activity](../run-a-node/turn-on-my-node.md#see-recent-activity).

## The app is not connected

1. Make sure a node is on. On the Windows computer, **My node** must say **On**, with Kemloop open and the computer awake.
2. Connect the phone to the same Wi-Fi as that computer. Avoid the guest network, and turn off the VPN and mobile data.
3. If the computer shows a notice about Windows, choose **Allow** and answer **Yes**.
4. On the phone, open the **Node** tab and choose **Search again**.
5. If it still finds nothing, the Wi-Fi may keep devices from finding each other. On the computer, open **My node › Address of the node**, copy the address, and paste it in **Settings › Network** on the phone.

If you typed an address by hand, it must be complete, end in `/p2p/12D3Koo…` and be on its own line. A router can give a computer a new IP address after a restart, and then the address changes. For a node built from source, the computer's firewall must allow its UDP port.

## "… has not opened Kemloop yet"

The other person's app leaves keys on the nodes the first time it connects, and you need one to write to them. Ask them to open Kemloop on the same Wi-Fi as the node, wait until it is connected, and try again.

If it worked before, all their keys may have been used while they were offline. Opening the app publishes new ones.

## My messages do not arrive

* The other person must open the app: it does not receive messages while closed.
* Both of you must use nodes of the same network. On the same Wi-Fi this happens by itself. Between homes, see the next section.
* The computer with the node must be awake, with Kemloop open.
* Messages are deleted after 72 hours without being collected.
* Set the date and time of both devices to automatic. Nodes refuse messages from a device whose clock is wrong.

## I cannot chat with someone in another home

This needs version 0.6.0 or later on both sides.

* Both of you must turn on **Settings › Chat outside this Wi-Fi**.
* A computer in at least one of the homes must have its node on and be awake, with Kemloop open.
* The link must come from a home with a node. If **My code** says that the code only works on your Wi-Fi, connect to the node first and share the link again. You can add the same contact again: the app updates it.
* "That is not a Kemloop link or code." on an older version means that it does not know the new links. Update it.
* The public bridge may be unavailable for a while. Messages on one Wi-Fi keep working.

## My phone does not find my node away from home

1. Update Kemloop to version 0.6.1 or later on the phone and the computer.
2. Check that the computer is awake, with Kemloop open and its node on.
3. Turn on **Settings › Chat outside this Wi-Fi** on both.
4. If the phone has never been connected to the node at home, connect it once on your Wi-Fi. See [Use your own node away from home](connect-to-a-network.md#use-your-own-node-away-from-home).
5. Leave the app open for a moment. It keeps trying by itself.

## My node is off after an update

Open **My node** and choose **Turn on my node**. From version 0.6.1, the app keeps trying for 30 seconds if the node cannot start at first.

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
