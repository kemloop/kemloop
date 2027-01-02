---
description: "What works in Kemloop today, what is built but not released, and what is planned: app, nodes, global network, chain, payments and audits."
---

# Kemloop project status

Last updated: 2 January 2027. Current app version: **0.10.0 (test version)**.

{% hint style="warning" %}
No part of Kemloop has been independently audited. Do not use it to protect real secrets or real money.
{% endhint %}

## Works today

You can use all of this in version 0.10.0.

| Feature | Notes |
|---|---|
| App for Android 8.0 or later and Windows 10 or later | Test version, with light and dark mode |
| One-to-one encrypted chats | From any internet connection, while a node is on |
| Global network that the app enters by itself | Runs on volunteers' computers, without guarantee |
| Your own node with one button | In the Windows app. Devices on the same Wi-Fi find it without typing addresses |
| New versions offered and installed inside the app | From version 0.5.0 |
| Recent activity and failures | On your device only |
| Messages that show at once, with marks for sent, delivered and read | From version 0.8.0, on both sides |
| [Test payments and rewards for nodes](../using-the-app/test-payments.md) | From version 0.8.2, with coins without any value |
| [Account backup](../using-the-app/protect-your-account.md) and recovery on another device | From version 0.9.0. Messages are not in it |
| [Blocking people](../using-the-app/contacts.md#block-someone) | From version 0.9.0 |
| [Notifications](../using-the-app/messages.md#notifications) while the app is closed | From version 0.9.0, if you turn them on |
| [Photos, files and voice notes](../using-the-app/messages.md#send-photos-files-and-voice-notes) | From version 0.10.0, on both sides, of up to 10 MB |
| [Editing and deleting messages](../using-the-app/messages.md#edit-or-delete-a-message) | From version 0.10.0, on both sides |
| Nodes do not store [who writes to whom](../security/privacy.md) | From version 0.10.0, on both sides and on a node |
| [Node that stays on](../run-a-node/turn-on-my-node.md#keep-it-on): opens with Windows and keeps the computer awake | From version 0.10.0, if you turn it on |
| Command line: file encryption, file delivery, group chats, linked devices, recovery | Run from source |
| Separate mailbox node | Run from source |

Some of it has only been tried on a few devices. [Help test it](../project/help-test.md).

## Built, not released yet

| Feature | State |
|---|---|
| Chain for identities and delivery records | Prototype. It runs on a developer's computer only, and the app does not use it |

## Planned

| Feature | When |
|---|---|
| Nodes and bridges that are always on | Next |
| Linked devices and group chats in the app | Next |
| Vouches between people and anti-spam | Phase 3 |
| Payments with real value | After external audits. Nothing to buy or use today |
| iPhone app | After the Android launch |

The [roadmap](../project/roadmap.md) explains the phases.

## What this means for you

* **The network depends on volunteers.** Messages move only while someone's node is on. One button in the Windows app [turns your computer into a node](../run-a-node/turn-on-my-node.md).
* **You can lose your account** if you do not make a backup. See [Protect your account](../using-the-app/protect-your-account.md).
* **Things will change.** Formats and features may change before the first stable release.

## Follow the progress

In the repository, the [milestones](https://github.com/kemloop/kemloop/blob/main/docs/milestones.md) list every task, the [changelog](https://github.com/kemloop/kemloop/blob/main/CHANGELOG.md) records each change and the [status report](https://github.com/kemloop/kemloop/blob/main/docs/status-report.md) gives a dated summary.
