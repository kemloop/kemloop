---
description: "Download and install the Kemloop app on Android 8.0 or later and Windows 10 or later, step by step, including the security warnings you will see."
---

# Download and install Kemloop

The app is free and available for **Android 8.0 or later** and **Windows 10 or later**. Download it from [kemloop.com](https://kemloop.com), or choose any version on [GitHub Releases](https://github.com/kemloop/kemloop/releases).

{% hint style="info" %}
The website delivers the files published on GitHub, where test versions are marked as pre-releases. They are named `kemloop-<version>.apk` for Android and `kemloop-<version>-windows.exe` for Windows.
{% endhint %}

{% tabs %}
{% tab title="Android" %}
1. On your phone, open [kemloop.com](https://kemloop.com) and tap **Android**.
2. Open the downloaded file. Android asks for permission to install apps from your browser: allow it for this installation.
3. Tap **Install**, then **Open**.

After installing, you can turn that browser permission off again in the phone's settings.
{% endtab %}

{% tab title="Windows" %}
1. On your computer, open [kemloop.com](https://kemloop.com) and choose **Windows**.
2. Open the downloaded file. The installer is not signed yet, so Windows SmartScreen warns about it. After [checking the file](../security/verify-downloads.md), choose **More info**, then **Run anyway**.
3. Follow the installer. It installs for your user only and needs no administrator.
{% endtab %}
{% endtabs %}

## Check the file first (recommended)

Each release lists the SHA-256 of its files. Comparing it with your download shows that the file arrived complete and unchanged. The website shows the same values at the foot of the page. See [Verify a download](../security/verify-downloads.md).

## Update to a newer version

From version **0.5.0**, Kemloop tells you when there is a new version. Tap **Update** above your chats or, from version 0.6.1, in the **Network** tab (**My node** on a computer). Your account and messages stay.

* **Windows:** Kemloop closes, updates and opens again.
* **Android:** the first time, Android asks you to let Kemloop install apps. Turn it on, go back and tap **Update** again. Android may also ask you to confirm. When it finishes, open Kemloop again.

The app looks for new versions about every hour while it is open; versions 0.5.0 and 0.6.0 look only twice a day. To look yourself, go to **Settings** and choose **Look for a new version**.

With an older version, or if the update fails, download the new version and install it over the old one.

{% hint style="danger" %}
**On Android, uninstalling the app deletes your account and messages.** [Make a backup](../using-the-app/protect-your-account.md#make-a-backup) first. If Android refuses to install a version over the one you have, the two were signed with different keys. Uninstalling is then the only way forward, and it starts a new account.
{% endhint %}

On Windows, uninstalling keeps the account folder, so installing again brings the account back.

## Not available yet

There is no iPhone, macOS or Linux app, and Kemloop is not in Google Play or F-Droid. On Linux and macOS you can build the [command-line tool](../command-line/install-the-cli.md) and a [node](../run-a-node/run-a-mailbox-node.md).

## Next step

Follow the [Quickstart](quickstart.md) to send your first message.
