---
description: "What works in Kemloop today and what is still planned: app features, nodes, chain, payments and security audits."
---

# Kemloop project status

Last updated: 26 December 2026. Current app version: **0.6.0 (test version)**.

{% hint style="warning" %}
No part of Kemloop has been independently audited. Do not use it to protect real secrets or real money.
{% endhint %}

## What works, and what does not yet

| Feature | Status |
|---|---|
| App for Android 8.0 or later and Windows 10 or later | Available as a test version |
| One-to-one encrypted text chats in the app | Available, on a Wi-Fi with a node |
| Running a node from inside the app | Available on Windows, for the devices on the same Wi-Fi |
| Finding nodes on the same Wi-Fi without typing addresses | Available |
| Light and dark mode in the app | Available |
| A list of recent activity and failures in the app | Available |
| New versions offered and installed inside the app | Available |
| Separate mailbox nodes | Available, run from source |
| Command line: file encryption, file delivery, group chats, linked devices, recovery | Available, run from source |
| Chain for identities and delivery records | Prototype, local network only |
| Chatting between different homes | Available, through public bridges, if one home has a node |
| Public test network | Planned |
| Notifications while the app is closed | Planned |
| Group chats, linked devices and recovery in the app | Planned |
| Photos and files in the app | Planned |
| Vouches between people and anti-spam | Planned |
| Payments | Planned, nothing to buy or use today |
| iPhone app | Planned, after the Android launch |
| Independent security audits | Planned, before any network with real money |

## What this means for you

* **You need a node.** No public network exists yet. One button in the Windows app [turns your computer into a node](../run-a-node/turn-on-my-node.md), and the phones on that Wi-Fi find it by themselves.
* **You can lose your account.** The app has no backup yet. See [Protect your account](../using-the-app/protect-your-account.md).
* **Things will change.** Formats and features may change before the first stable release.

## Follow the progress

The [roadmap](../project/roadmap.md) lists the phases. In the repository, the [changelog](https://github.com/kemloop/kemloop/blob/main/CHANGELOG.md) records each change and the [status report](https://github.com/kemloop/kemloop/blob/main/docs/status-report.md) gives a dated summary.
