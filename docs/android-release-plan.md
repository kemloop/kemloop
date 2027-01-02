# Android release plan: APK download and Google Play

How the Kemloop Android app is built, signed and distributed through three channels: **direct APK download** from kemloop.com, **Google Play**, and **F-Droid**. Every channel serves the same source code, and anyone can verify it.

Facts marked **[V]** were verified on 2026-12-13 against Google's documentation (sources at the end). They change often: re-check before each release.

---

## 1. Distribution channels

| Channel | Format | Who signs | Why |
|---|---|---|---|
| kemloop.com / GitHub Releases | APK (universal + per-ABI) | Kemloop release key | Direct download, no store account needed, digests published |
| Google Play | AAB (Android App Bundle) | Google Play App Signing (upload key held by Kemloop) | Reach, automatic updates |
| F-Droid | APK built by F-Droid from source | Kemloop release key (reproducible build accepted by F-Droid) | Independent build from source; strong transparency signal |

Package name: `com.kemloop.app` **[O]**. It cannot change after the first Play release.

---

## 2. Requirements checklist

| Requirement | Detail | Status |
|---|---|---|
| Google Play developer account | **Organization** account recommended (needs a D-U-N-S number for the legal entity). Personal accounts created after Nov 13, 2023 must run a closed test with **at least 12 testers opted in for 14 continuous days** before production **[V]** | Done (organization account, verified 2026-12-19) |
| Android developer verification | From **Sept 30, 2026**, certified devices in Brazil, Indonesia, Singapore and Thailand only install apps registered by verified developers, including APKs from outside Play; global expansion in 2027 **[V]**. Verify identity and register `com.kemloop.app` in Play Console / Android Developer Console so the direct APK keeps installing | To do |
| Target API level | New apps and updates must target **Android 16 (API 36)** since Aug 31, 2026 **[V]** | Set `targetSdk = 36` |
| Financial features declaration | Kemloop includes a wallet: complete "Financial features" in App content. Declare it as a **non-custodial software wallet** (keys only on the user's device) **[V]**. Exchanges require licenses in many jurisdictions; Kemloop does not offer an in-app exchange | To do |
| Privacy policy | Public URL (kemloop.com/privacy) | To write |
| Data safety form | Declare: no data collected by Kemloop servers; content end-to-end encrypted; on-chain data is public | To do |
| Content rating questionnaire | Communication app with user-generated content | To do |
| Store listing | Name, short and full description, icon 512×512, feature graphic 1024×500, at least 2 phone screenshots | To do |
| Account deletion | Explain in the app and on the website how a user deletes local data and abandons keys | To do |
| Permissions | Camera (QR; asked when the scanner opens, and the app works without it), notifications, biometrics; justify each one. For notifications without Google's push service ([ADR 0019](adr/0019-message-notifications.md)): the foreground service of type `remoteMessaging` and the exemption from battery limits, both with their own form in Play Console | To do |
| Upload key | Generated on an offline machine, stored on a hardware token, with a backup | To do |
| Release key (APK/F-Droid) | Separate from the upload key; SLH-DSA signatures on top for transparency | To do |

---

## 3. Build pipeline

1. Flutter app in `app/`, Rust core (`crates/client-core`) compiled for `arm64-v8a`, `armeabi-v7a`, `x86_64` through flutter_rust_bridge.
2. Reproducible build: pinned Flutter, Gradle, NDK and Rust versions in Nix; `SOURCE_DATE_EPOCH` fixed; no build timestamps or random IDs.
3. CI (public GitHub Actions) builds **unsigned** APKs and the AAB and publishes their digests.
4. Two maintainers rebuild locally and confirm identical digests.
5. Signing happens offline: APK with the release key, AAB with the upload key.
6. SBOM (CycloneDX) attached to the release.

## 4. Step by step: first release

### Step 1 — Accounts (week 1)
1. Create the Google Play developer account (organization, USD 25 one-time).
2. Complete developer verification and register `com.kemloop.app`.
3. Create the app in Play Console; enable Play App Signing; upload the upload-key certificate.

### Step 2 — Prepare the app (weeks 1–2)
1. Set `applicationId = "com.kemloop.app"`, `targetSdk = 36`, `minSdk` **[A]** 26.
2. Request only needed permissions; add rationale screens.
3. Write the privacy policy and data safety answers; publish the policy on kemloop.com.
4. Prepare the store listing in English and Spanish (localized listing).

### Step 3 — Internal testing (week 2)
1. Upload the AAB to the internal testing track (up to 100 testers).
2. Smoke test on at least 5 devices (different vendors, Android 8–16).

### Step 4 — Closed testing (weeks 3–4, minimum 14 days)
1. Create a closed track with the family test group (≥ 12 people if the account is personal) **[V]**.
2. Collect feedback through GitHub issues or a form linked from the app.
3. Fix blockers; each new build goes through the same pipeline.

### Step 5 — Direct APK and F-Droid (in parallel with step 4)
1. Publish the signed APK in GitHub Releases with SHA-256, SLH-DSA signatures and SBOM.
2. The website download page reads the latest release and shows the digest and the signing certificate fingerprint.
3. Submit the app to F-Droid with reproducible-build metadata so F-Droid ships the APK signed with the Kemloop key after verifying it matches its own build.

### Step 6 — Production (after the gate)
1. Apply for production access (personal accounts) or promote from closed testing (organization).
2. Staged rollout: 5% → 20% → 50% → 100% over about a week, watching crash rate and ANRs.
3. Record the release in `CHANGELOG.md` and the decision log; write the release attestation on chain (once available).

## 5. Update policy

- The APK from kemloop.com updates itself with one button ([ADR 0013](adr/0013-app-updates.md)).
- **Builds for Google Play and F-Droid use `-P store=true`**, for example `flutter build appbundle -P store=true`. It leaves out the permissions to install packages: Google Play does not allow an app to update itself in any other way than its own **[V]** 2026-12-26, [policy](https://support.google.com/googleplay/android-developer/answer/9888379). Without them the app shows nothing about updates, and the store installs them.

- Same version number and same source across the three channels.
- Security fixes: expedited release, still reproducible and multi-signed.
- The app checks the on-chain release attestation and warns if the installed build is not an attested release **[A]**.

## 6. How a user verifies the APK

1. Download the APK from kemloop.com or GitHub Releases.
2. Compare its SHA-256 with the value in `VERIFICATION.md` and on the download page.
3. Check the signing certificate fingerprint (`apksigner verify --print-certs kemloop.apk`) against the one published on the website.
4. Advanced: rebuild from the tagged commit and compare with `diffoscope` (signature block excluded).

## 7. Test versions on the website

Before the first final release, the website offers **test versions**. They are optimized builds (not the debug APK of the `ci` workflow), signed with a **test key** that is separate from the release key and the upload key.

A phone only updates an app when the new version has the same signing key. So test versions update each other, but moving from a test version to the final app, or from a CI debug build to a test version, requires uninstalling first, which deletes the account on that phone.

### Test key, once

The project lead creates it on their own computer, with a long password:

```sh
keytool -genkeypair -keystore kemloop-test.p12 -storetype PKCS12 -alias test \
  -keyalg RSA -keysize 4096 -validity 10000 -dname "CN=Kemloop test"
base64 -w0 kemloop-test.p12 > kemloop-test.txt
```

Then, in the repository's Settings → Secrets and variables → Actions, save the content of `kemloop-test.txt` as `ANDROID_TEST_KEYSTORE_BASE64` and the password as `ANDROID_TEST_KEYSTORE_PASSWORD`. Keep a backup of the `.p12` file and the password, delete the `.txt` file, and never commit any of them.

The app carries the public half of this key (`app/rust/keys/update-test.der`) and only accepts updates signed with it. The final app will have another key, so its first installation is done by hand.

### Each test version

1. Raise `version` in `app/pubspec.yaml`, both the version and the number after `+`, and `appVersion` in `app/lib/update.dart`. Write what it brings in `app/whats_new.json`, at most five short lines in each language: the app shows them when it offers the version. A test fails if that file is of another version.
2. On `main`, run the `app-release` workflow (Actions → app-release → Run workflow). It builds, signs, and leaves a **draft** release with the APK, the Windows installer, their SHA-256, the certificate's SHA-256, and the signed list of files that installed apps read (`update.json` and `update.json.sig`). If the test key secrets are not set yet, the draft has only the Windows installer; once they are, run the workflow again on the same commit to add the APK.
3. Install the draft's APK on a real phone and send a message. The project lead can skip this step for a version meant to try the download itself.
4. Publish the draft. The website offers it from that moment, and installed apps (v0.5.0 or later) offer it the next time they open. If they stay open, v0.6.1 or later take an hour at most; v0.5.0 and v0.6.0, up to 12 hours.

## Sources

- Testing requirements for new personal accounts: https://support.google.com/googleplay/android-developer/answer/14151465
- Target API level requirements: https://support.google.com/googleplay/android-developer/answer/11926878
- Android developer verification rollout: https://android-developers.googleblog.com/2026/03/android-developer-verification-rolling-out-to-all-developers.html
- Cryptocurrency exchanges and software wallets policy: https://support.google.com/googleplay/android-developer/answer/16329703
