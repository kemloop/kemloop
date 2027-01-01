# Signing the app's releases

`app-release` builds the app in GitHub, and this program signs it on the release manager's Windows computer. The keys never leave it. Why: [ADR 0023](../../docs/adr/0023-release-signing-outside-ci.md).

**Copy this folder to your computer once and use that copy.** Do not replace it with each version: if someone changed it in the repository, your copy would not change. When there is a new version of it, read the changes first.

The first time, it installs Java 25 from Microsoft and downloads Google's `apksig` library, whose SHA-256 is in `apksig.txt`.

## Make the keys, once

1. Plug in a USB drive and double-click `create-keys.cmd`.
2. Give it the file of the test key (`kemloop-test.p12`), its password, and the USB drive.
3. Write on paper the password it shows, and type it.

It leaves in `Kemloop release keys`, in your user folder:

| File | What it is |
|---|---|
| `kemloop-release.p12` | The keys, locked with the password. **Private.** The USB drive has a copy |
| `update.klvk` | Public. Goes in `app/rust/keys/update.klvk` |
| `android-certificate.txt` | Public. Goes in `site/.well-known/assetlinks.json`, next to the one there |

Keep the USB drive in another place than the computer, and the paper apart from both. Without the keys or without the password, installed apps can never be updated again.

## Sign a release

1. Run `app-release` on `main`. When it ends, download `kemloop-VERSION-to-sign` from the foot of its page.
2. Double-click `sign-release.cmd`. Check that the version and the commit are the ones you expect, type the version and then the password.
3. A folder with 5 files and a page of GitHub open. Drag the files to the page, wait for them to upload, and press **Publish release**.

To try the APK on a phone before, take it from that folder.

## Files of a release

| File | Who reads it |
|---|---|
| `kemloop-VERSION.apk`, `kemloop-VERSION-windows.exe` | Users |
| `update.json` | Installed apps: names, sizes and SHA-256 of the two above |
| `update.json.mldsa65` | Installed apps: its ML-DSA-65 signature |
| `update.json.sig` | Apps up to 0.9: its RSA signature, with the first key |

## Tests

The `release-signing` workflow runs `create-keys.cmd` and `sign-release.cmd` on Windows, `test.sh` on Linux with keys made for the test, and `test-device.sh` on Android emulators: the app keeps its data when it goes from one key to the other.
