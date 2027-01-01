# ADR 0023: Releases are signed outside GitHub, with ML-DSA-65

Status: **proposed** (2027-01-01)

Replaces the signature of [ADR 0013](0013-app-updates.md) (point 3) and the test key of the [Android release plan](../android-release-plan.md) §7. The rest of ADR 0013 stays.

## Context

Installed apps accept an update if `update.json` has a valid signature. That signature was RSA, and the workflow that builds the app also made it. ADR 0013 left a separate post-quantum key for the final release. The project lead wants it now: controlling the repository must not be enough to update the installed apps, and the signature must be post-quantum.

An APK has a second signature, its own, which Android checks. Android chooses its algorithms, so the two are solved apart.

## Decision

1. **Keys live with the release manager, never in GitHub.** `app-release` only builds: it has no secrets and no permission to write, and leaves the APK and the installer, unsigned, in one file. [`scripts/release-signing`](../../scripts/release-signing/README.md) signs them on the release manager's computer and opens the page of the new release, ready for the signed files.
2. **`update.json` is signed with ML-DSA-65** (FIPS 204), in `update.json.mldsa65`: 3,309 raw bytes, with an empty context string. The app carries the public key (`app/rust/keys/update.klvk`, encoded as in [spec/01](../../spec/01-identities-and-addresses.md)) and accepts nothing else. The key signs only this file, whose `type` says what it is.
3. **The APK moves to a new RSA-4096 key without installing the app again.** The first key signs a statement that hands over to the new one (*proof of rotation*). From Android 13 the phone then trusts only the new key. Earlier versions keep checking the first one, because Google advises against rotation there **[V]** 2027-01-01, [v3](https://source.android.com/docs/security/features/apksigning/v3), [v3.1](https://source.android.com/docs/security/features/apksigning/v3-1). Data and account stay.
4. **Versions up to 0.9 still update by themselves.** They read `update.json.sig`, made with the first key. The signing program makes it too, for as long as such versions are in use.
5. **The program refuses** to sign an app of another name, a debug build, or an APK that does not carry the public half of the update key it is signing with.

The three keys are in one file with one password, which the program makes up (more than 120 random bits), and a copy on a USB drive.

## Alternatives considered

- **A GitHub environment that asks for approval before signing.** The key would stay in GitHub, and who controls the account also gives the approval.
- **A cloud key service.** It costs money, and GitHub would still be the one that asks it to sign.
- **SLH-DSA, as planned for stable releases** ([release-keys](../../release-keys/README.md)). More conservative. It is for several maintainers who sign each release, and there is one today. It can be added next to this signature.
- **RSA and ML-DSA-65, both required in `update.json`.** It would also protect from a flaw in one of them, but the app would depend again on the first key. The APK keeps a classical signature anyway.
- **Our own signing program in Rust.** It would have to be built and distributed in a way that does not go through GitHub. Java 25 signs with ML-DSA-65 and keeps the keys in a standard file, and Google's library signs the APK, so what has to be trusted from this project is one readable file.
- **Post-quantum APK signature.** Android 17 accepts a hybrid one, v3.2, with a classical and an ML-DSA key **[V]** 2027-01-01, [v3.2](https://source.android.com/docs/security/features/apksigning/v3-2). It needs two more keys and only Android 17 checks it. It can come later through the same rotation. Until then, updates inside the app are post-quantum on every Android, because the signed list has the APK's SHA-256.

## Consequences

- **What it does not protect.** Someone downloading the app for the first time still trusts the website and GitHub. And the release manager signs what GitHub built: a harmful change in the code or the build would be signed too. Reproducible builds of the app and a second maintainer who signs are the answer to that.
- On Android 12 or earlier, an APK signed with the first key and installed by hand is still accepted as an update. Updates inside the app are not affected.
- **If the keys or the password are lost**, installed apps accept no more updates. Everyone installs the next version by hand; on Android that means uninstalling first, which deletes the account on the phone unless it has a [backup](0020-account-backup-in-the-app.md). Hence the copy.
- **If someone steals the keys and the password**, the answer is a new version, signed with the current keys, that carries new ones.
- After the rotation there is no way back to the first key from Android 13 on.
- A release takes a few more minutes of the release manager, on a computer with the keys.
- Android App Links and Android developer verification know apps by certificate: the new one has to be added to `site/.well-known/assetlinks.json` and to the developer console.
