---
description: "Fix common Kemloop problems: the app is not connected, a contact cannot be reached, messages do not arrive, or the app will not install."
---

# Kemloop troubleshooting

## The app is not connected

1. Check **Settings › Network**: each address must be complete, end in `/p2p/12D3Koo…`, and be on its own line.
2. Make sure the node is running.
3. If the node is on your home network, put the phone on the same Wi-Fi. Avoid the guest network and turn off the VPN and mobile data.
4. Check that the node's address has not changed. A router can give a computer a new IP address after a restart.
5. Check that the computer's firewall allows the node's UDP port.
6. Pull down the chat list to try again.

## "… has not opened Kemloop yet"

The other person's app leaves keys on the nodes the first time it connects, and you need one to write to them. Ask them to open Kemloop with the same nodes set, wait until it is connected, and try again.

If it worked before, all their keys may have been used while they were offline. Opening the app publishes new ones.

## My messages do not arrive

* The other person must open the app: it does not receive messages while closed.
* Both of you must use nodes of the same network.
* Messages are deleted after 72 hours without being collected.
* Set the date and time of both devices to automatic. Nodes refuse messages from a device whose clock is wrong.

## Android will not install the app

* **"App not installed" over an older version:** the versions were signed with different keys. You must uninstall the old one, which **deletes its account**.
* **Blocked source:** allow your browser to install apps when Android asks.
* **Android version:** Android 8.0 or later is required.

## Windows shows a blue warning

The installer is not signed yet, so SmartScreen does not know it. [Check the file](../security/verify-downloads.md), then choose **More info** and **Run anyway**.

## The QR code opens the browser

Copy the link and paste it in **Add contact**. See [About QR codes](contacts.md).

## Still stuck?

Ask in [GitHub Discussions](https://github.com/kemloop/kemloop/discussions), or [open an issue](https://github.com/kemloop/kemloop/issues/new/choose) if something is broken. Include the app version from **Settings** and your system version. Leave out addresses, keys and private messages: issues are public.

For a security problem, follow [Report a vulnerability](../security/report-a-vulnerability.md) instead.
