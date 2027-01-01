---
description: "Check that your Kemloop download is authentic: compare its SHA-256 on Windows, Linux or macOS and check the Android signing certificate."
---

# Verify a Kemloop download

Before installing, you can check that the file is the one the project published. Download it only from [kemloop.com](https://kemloop.com) or [GitHub Releases](https://github.com/kemloop/kemloop/releases), and compare it with the values in the notes of the same release. The website shows the values of the newest version at the foot of the page.

## Compare the SHA-256

The SHA-256 is a long number that changes completely if a single byte of the file changes.

{% tabs %}
{% tab title="Windows" %}
Open PowerShell in the download folder:

```powershell
Get-FileHash .\kemloop-0.8.2-windows.exe -Algorithm SHA256
```
{% endtab %}

{% tab title="Linux" %}
```sh
sha256sum kemloop-0.8.2.apk
```
{% endtab %}

{% tab title="macOS" %}
```sh
shasum -a 256 kemloop-0.8.2.apk
```
{% endtab %}
{% endtabs %}

The result must match the value in the release notes. Capital or small letters make no difference. If it does not match, delete the file and download it again. If it still differs, do not install it and [tell us](report-a-vulnerability.md).

## Check the Android certificate

Every APK is signed. With the Android SDK build tools installed:

```sh
apksigner verify --print-certs kemloop-0.8.2.apk
```

Versions up to 0.9 are signed with a certificate whose SHA-256 is:

```text
15fed80b6e5a1404ca0095581994781f4c6f5b43d412c59b205aa1e13f1e5a64
```

Later versions have two certificates, whose SHA-256 are in the notes of each release: that one, for Android 12 or earlier, and a new one that it hands over to, for Android 13 or later.

After the first installation, Android itself refuses updates signed with any other key.

## Updates inside the app

From version 0.5.0, the app checks each update by itself before installing it: the list of files must have the project's signature, and the downloaded file must match the list. After version 0.9 that signature is post-quantum (ML-DSA-65), made with a key that is not kept on GitHub.

## What this proves, and what it does not

A match shows that you have the file published on GitHub. It does not prove that the file was built from the public source code.

The command-line tool and the chain program can already be rebuilt byte by byte with [Nix](https://nixos.org/download), which does prove it:

```sh
nix build .#kemloop-cli
sha256sum result/bin/kemloop
```

Reproducible builds of the app, and releases signed by several maintainers, are planned. See [Reproducible builds](https://github.com/kemloop/kemloop/blob/main/docs/reproducible-builds.md).

The Windows installer is not signed yet, so its SHA-256 is the only check available.
