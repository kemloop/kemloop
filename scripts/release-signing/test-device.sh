#!/usr/bin/env bash
# On a connected emulator: the app goes from the old key to the new one without
# losing its data. Uses the files that test.sh left in the folder $1.
set -euo pipefail
cd "$1"
api=$(adb shell getprop ro.build.version.sdk | tr -d '\r')
data=/data/data/com.kemloop.app
adb root
adb wait-for-device
adb install old.apk
owner=$(adb shell stat -c %u $data | tr -d '\r')
adb shell "mkdir -p $data/files && echo my-messages > $data/files/messages && chown -R $owner:$owner $data/files"

adb install -r new.apk
test "$(adb shell cat $data/files/messages | tr -d '\r')" = my-messages
test "$(adb shell stat -c %u $data | tr -d '\r')" = "$owner"
adb shell dumpsys package com.kemloop.app | grep -q versionName=1.1.0
echo "Android API $api: updated to the new key with its data"

# From Android 13 the old key alone is worth nothing. Earlier versions still use it.
if adb install -r stolen.apk; then taken=yes; else taken=no; fi
if [ "$api" -ge 33 ]; then test $taken = no; else test $taken = yes; fi
echo "Android API $api: an update with only the old key, accepted: $taken"
