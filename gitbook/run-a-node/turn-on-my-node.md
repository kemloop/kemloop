---
description: "Turn a Windows computer into a Kemloop node with one button, to carry encrypted messages in the global network. What it uses, status and fixes."
---

# Turn on your Kemloop node in the Windows app

The Kemloop app for Windows includes a [mailbox node](mailbox-nodes.md). One button turns it on, and it joins the global network by itself. There is nothing else to download and no address to copy.

{% hint style="warning" %}
The node is a test version without an independent audit. It carries encrypted messages for other people too, with up to 5 GB of disk and your internet connection. It serves only your own network if you turn off **Global network** in Settings.
{% endhint %}

## Turn it on

{% stepper %}
{% step %}
### Open My node

Open Kemloop on the computer and choose the **My node** tab. While the app has no network, the chat list offers the same button.
{% endstep %}

{% step %}
### Choose Turn on my node

Windows asks for permission to let other devices reach the node. Answer **Yes**. The permission covers this app and your local network, not the internet.
{% endstep %}

{% step %}
### Check that it says On

The app shows **On** and "Your node is part of the network and carries encrypted messages for you and for other people."
{% endstep %}

{% step %}
### Add your phones

Install Kemloop on each phone and open it. There is nothing to set up. On the phone, the **Network** tab shows how many nodes answer.
{% endstep %}
{% endstepper %}

From then on, the node starts with the app. To stop it, choose **Turn off my node**.

## Keep it on

{% hint style="info" %}
Needs a version later than 0.9.0.
{% endhint %}

The more hours your node is on, the more it helps. Two switches in **My node** do it for you. Both start off, because they use more power and data.

| Switch | What it does |
|---|---|
| **Open with Windows** | When you sign in to Windows, Kemloop opens next to the clock, without a window, and turns your node on. Closing its window does not turn the node off |
| **Keep the computer awake** | The computer does not go to sleep by itself while your node is on and it is plugged in. The screen still turns off |

After a restart, the node comes back when you sign in, not before. Closing the lid of a laptop still puts it to sleep. To close Kemloop completely, right-click its icon next to the clock and choose **Quit Kemloop**.

## What the screen shows

| Line | Meaning |
|---|---|
| Other devices connected | Phones and computers using your node now |
| Other nodes connected | Nodes that work together with yours |
| Encrypted messages waiting | Messages that nobody has collected yet; you cannot read them |
| Delivered since it was turned on | Messages collected by their recipients |
| Space used | Disk space taken by the waiting messages |
| On since | When the node started |

## See recent activity

From version 0.5.0, the bottom of this tab shows **Recent activity**: the last five things the app and its node did, newest first. Phones have it too, in the **Network** tab.

Choose **See all** for the full list, which updates while you watch it. There you can:

* turn on **Only problems** to see just what failed, with the technical detail in English;
* copy the list with the copy icon, to send it to someone who can help;
* delete it with the trash icon.

| You may see | Meaning |
|---|---|
| A device connected | A phone or computer started using your node |
| Encrypted message received by your node | A message is waiting for its recipient |
| Encrypted message delivered by your node | The recipient collected it |
| 2 messages expired without being collected | Nobody collected them in time, so the node deleted them |
| Your node refused a request | The node did not accept what another device asked |
| Could not connect to a node | The app could not connect, or lost the connection |

The list stays on your device and keeps the last 500 events. It does not include your messages or who you talk to.

## What to keep in mind

* **The node needs Kemloop open and the computer awake.** Otherwise it stops. Waiting messages stay on the disk, for up to 72 hours. See [Keep it on](#keep-it-on).
* **Strangers use it, and cannot see where you are.** Other people's nodes and devices reach yours through a public bridge, the only one that sees your IP address. See [who sees what](../using-the-app/connect-to-a-network.md#who-sees-what).
* **One node is enough to chat, but it has no spare.** Nodes join by themselves. [More nodes](mailbox-nodes.md#how-many-nodes-are-needed) tolerate failures.
* **Others on the network can notice it.** Anyone on the same Wi-Fi can find out that a computer runs a Kemloop node, but not read its messages.

## If something fails

| The app says | What to do |
|---|---|
| "It works, but the devices next to this computer cannot find it directly yet." | Follow the notice below that line |
| "Windows is not letting other devices reach your node." | Choose **Allow** and answer **Yes** to Windows |
| "Another program on this computer is using the port that phones search on." | Close other Kemloop nodes, then turn yours off and on |
| "It is on, and still joining the global network." | Check that the computer has internet |
| "Could not turn on" | Check that Kemloop is not open twice, and try again |

If the node is on and a phone does not find it, see [Troubleshooting](../using-the-app/troubleshooting.md). As a last resort, open **Address of the node** on the My node screen, copy the address, and paste it in **Settings › Network** on the phone.

## Without Windows

On Linux or macOS, [build the node from source](run-a-mailbox-node.md).
