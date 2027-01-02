# ADR 0013: The app updates itself from signed releases

Status: **accepted** (2026-12-26, project lead)

## Context

The app is downloaded from kemloop.com. Nothing told its users that a new version existed, and to update they had to visit the website, download the file and install it again. The project lead expects it to be as easy as in WhatsApp, which the app store keeps up to date.

Two things make this delicate. The Windows installer has no certificate that Windows knows, so Windows cannot tell a file of the project from any other. And an update mechanism is a way to run code on every user's device, so whoever controls it controls the app.

## Decision

1. **The app looks for new versions** when it opens, every hour, and when the user comes back to it (at most every 10 minutes), in the GitHub releases that the website also offers. A switch in Settings turns this off, and a button looks at once.
2. **The user installs it with one button.** The app never downloads or closes by itself: a version is about 50 MB, which matters on mobile data, and closing could interrupt a message.
3. **Each release has a signed list of its files.** `update.json` has the version and the name, size and SHA-256 of each file. `update.json.sig` is its signature (RSA PKCS#1 v1.5 with SHA-256), made by the `sign` job with the key that signs the APK. The app carries the public key and checks, in this order: the signature, that the version is newer than its own, and the SHA-256 of the downloaded file. If anything fails, it installs nothing.
4. **Windows:** the app stops its node, runs the installer without questions and closes. The installer replaces it and opens it again.
5. **Android:** the app hands the APK to the system's installer. Android checks that it is signed with the key of the installed app. The user must allow Kemloop to install apps once. From Android 12, an app that updates itself can do it without another question, but Android decides, so the app is ready for it to ask **[V]** 2026-12-26, [Android documentation](https://developer.android.com/reference/android/content/pm/PackageInstaller.SessionParams#setRequireUserAction(int)).
6. **App stores update their own versions.** Builds made with `-P store=true` do not have the permissions to install packages, and then the app hides everything about updates. Google Play requires it **[V]** 2026-12-26, [policy](https://support.google.com/googleplay/android-developer/answer/9888379).

## Alternatives considered

- **Trust HTTPS and the SHA-256 that GitHub shows.** Simpler, but whoever could replace a file in a release could also replace its SHA-256, and every Windows user would run the file.
- **A separate key for updates, with ML-DSA-65.** The right end state, together with releases signed by several maintainers. It needs a new secret to create, keep and back up, for test versions whose APK already depends on the RSA key. Nothing recorded today can be used to forge a signature later, so the quantum risk starts only when such a computer exists. To be done with the final release key.
- **A ready-made updater (WinSparkle, Flutter packages).** WinSparkle covers only Windows and brings its own windows and C++ library, so Android would need a second mechanism **[A]**. What is needed is small, and `ring`, which checks the signature, was already in the app.
- **Only a notice that opens the website.** Less code, but the user would still download, find and open the file, and on Windows pass the SmartScreen warning each time.

## Consequences

- Versions before 0.5.0 cannot do this. Their users install 0.5.0 by hand, once.
- Whoever holds the test key can sign an update for every test version. The key is a secret of the repository, used only by the `sign` job on `main`; a maintainer still publishes each draft.
- If the key is lost, installed apps accept no more updates, and the next version has to be installed by hand. The final release key will also be a different one ([android-release-plan.md](../android-release-plan.md) §7).
- Someone who can block or delay the app's connections can keep it from learning about a new version, but cannot make it install an older or changed one.
- GitHub sees the IP address of the devices that ask, without account or version. Without an account, GitHub answers at most 60 questions an hour from one address, so many users behind one address may find out later.
- Changed on 2026-12-26: the first version looked every 12 hours. On a computer the app stays open because of the node, and the project lead's laptop did not learn of v0.6.0 while the phone, opened later, did.
- After an Android update the user opens Kemloop again: Android closes an app to replace it.
- Changed on 2027-01-01: `update.json` may have `news`, what the version brings, a few short lines in each language, from `app/whats_new.json`. The app shows them when the notice is opened. They are covered by the signature, and a list without them, or with others than expected, still works.
- A version published by mistake is fixed by publishing a newer one.
