#!/usr/bin/env bash
# Tests ReleaseSigning.java from end to end with keys made for the test and a tiny
# APK. Needs Java 25 (JAVA_HOME), apksig.jar here and the Android build tools.
# Leaves old.apk, new.apk and stolen.apk in the folder $1 for test-device.sh.
set -euo pipefail
cd "$(dirname "$0")"
out=$(realpath "$1")
java="$JAVA_HOME/bin/java"
sdk=${ANDROID_HOME:?}
tools=$(ls -d "$sdk"/build-tools/* | sort -V | tail -1)
platform=$(ls -d "$sdk"/platforms/android-*/android.jar | sort -V | tail -1)
export KEMLOOP_KEYS="$out/my keys" CI=1
mkdir -p "$out/usb" "$out/apk"

# The key of the test versions, as the release plan said to make it.
"$JAVA_HOME/bin/keytool" -genkeypair -keystore "$out/old key.p12" -storetype PKCS12 -alias test \
  -keyalg RSA -keysize 4096 -validity 10000 -dname "CN=Test" -storepass old-password

# Answers as a person would: the password is read from the screen and typed again.
coproc keys { "$java" -cp apksig.jar ReleaseSigning.java create-keys 2>&1; }
printf '%s\n' "\"$out/old key.p12\"" old-password "$out/usb" >&"${keys[1]}"
password=
while IFS= read -r line <&"${keys[0]}"; do
  if [[ $line =~ ^\ {4}([a-z2-9]{5}(-[a-z2-9]{5}){4})$ ]]; then
    password=${BASH_REMATCH[1]}
    printf '%s\n' wrong "$password" >&"${keys[1]}"
  else
    echo "$line"
  fi
done
test -n "$password"
cmp "$KEMLOOP_KEYS/kemloop-release.p12" "$out/usb/kemloop-release.p12"
test "$(stat -c %s "$KEMLOOP_KEYS/update.klvk")" = 1959

run() { "$java" -cp apksig.jar ReleaseSigning.java "$@"; }
# Keys are never replaced.
if run create-keys < /dev/null; then echo "replaced the keys"; exit 1; fi

# build VERSION CODE KEY [ATTRIBUTES]: an unsigned build as the workflow leaves it.
build() {
  local dir="$out/apk/$1"
  mkdir -p "$dir/lib/x86_64"
  cat > "$dir/AndroidManifest.xml" <<XML
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="com.kemloop.app"
  android:versionCode="$2" android:versionName="$1">
  <uses-sdk android:minSdkVersion="26" android:targetSdkVersion="36"/>
  <application android:hasCode="false" android:label="Test" ${4:-}/>
</manifest>
XML
  (head -c 5000 /dev/urandom; cat "$3"; head -c 5000 /dev/urandom) > "$dir/lib/x86_64/libkemloop_bridge.so"
  "$tools/aapt2" link --manifest "$dir/AndroidManifest.xml" -I "$platform" -o "$dir/raw.apk"
  (cd "$dir" && zip -q raw.apk lib/x86_64/libkemloop_bridge.so)
  "$tools/zipalign" -P 16 -f 4 "$dir/raw.apk" "$dir/app-release.apk"
  echo "installer $1" > "$dir/kemloop-$1-windows.exe"
  echo "$1" > "$dir/version.txt"
  printf '%040d\n' 7 > "$dir/commit.txt"
  (cd "$dir" && zip -q "$out/kemloop-$1-to-sign.zip" app-release.apk "kemloop-$1-windows.exe" version.txt commit.txt)
}
refuses() {
  if printf '%s\n' "$2" "$password" | run sign "$out/kemloop-$1-to-sign.zip"; then echo "signed: $3"; exit 1; fi
}

build 1.0.0 1 "$KEMLOOP_KEYS/update.klvk"
build 1.1.0 2 "$KEMLOOP_KEYS/update.klvk"
build 1.2.0 3 /dev/null
build 1.3.0 4 "$KEMLOOP_KEYS/update.klvk" 'android:debuggable="true"'

refuses 1.1.0 1.0.0 "without the person's yes"
refuses 1.2.0 1.2.0 "an app with another update key"
refuses 1.3.0 1.3.0 "a debug build"
if printf '%s\n' 1.1.0 wrong | run sign "$out/kemloop-1.1.0-to-sign.zip"; then echo "opened the keys"; exit 1; fi

printf '%s\n' 1.1.0 "$password" | run sign "$out/kemloop-1.1.0-to-sign.zip"
signed="$out/kemloop-1.1.0-signed"
ls -l "$signed"
test "$(ls "$signed" | wc -l)" = 5
test "$(stat -c %s "$signed/update.json.mldsa65")" = 3309
test "$(jq -r '.files[] | select(.system == "android").sha256' "$signed/update.json")" = \
  "$(sha256sum "$signed/kemloop-1.1.0.apk" | cut -d' ' -f1)"
# What app 0.9 and earlier check: the signature of the first key.
openssl pkcs12 -in "$out/old key.p12" -passin pass:old-password -nokeys -clcerts |
  openssl x509 -noout -pubkey > "$out/old.pub"
openssl dgst -sha256 -verify "$out/old.pub" -signature "$signed/update.json.sig" "$signed/update.json"

# The app installed today, its update, and what someone with only the old key could make.
sign_old() {
  "$tools/apksigner" sign --ks "$out/old key.p12" --ks-pass pass:old-password --out "$2" "$out/apk/$1/app-release.apk"
}
sign_old 1.0.0 "$out/old.apk"
cp "$signed/kemloop-1.1.0.apk" "$out/new.apk"
sign_old 1.3.0 "$out/stolen.apk"
"$tools/apksigner" verify --verbose --print-certs "$out/new.apk"
echo "release signing: OK"
