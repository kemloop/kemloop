#!/usr/bin/env bash
# Checks on an Android emulator that the app, never opened, tells about new
# messages (ADR 0019): with the job of Android, with the service that stays
# running, and with the phone asleep. Needs a running emulator whose system
# allows `adb root` (not one with Google Play).
#
# Usage: scripts/check-android-notifications.sh APK PHONE_PEER [SCREENSHOT]
#   PHONE_PEER is the program of app/rust/examples/phone_peer.rs.
set -euo pipefail

APK=$1 PEER=$2 SHOT=${3:-}
APP=com.kemloop.app
WORK=$(mktemp -d)
fail() { echo "FAIL: $*" >&2; exit 1; }

coproc NODE { "$PEER" "$WORK/account"; }
IN=${NODE[1]} OUT=${NODE[0]}
finish() {
  local status=$?
  if [ "$status" -ne 0 ]; then
    echo "--- the log of the phone"; adb logcat -d -t 300 | grep -iE "kemloop|AndroidRuntime" || true
    echo "--- the activity log of the app"; adb shell run-as $APP cat files/activity.log || true
  fi
  kill "${NODE_PID:-}" 2> /dev/null || true
  rm -rf "$WORK"
  exit "$status"
}
trap finish EXIT
read -r -t 60 ADDRESS <&"$OUT" || fail "the node did not start"
echo "node: $ADDRESS"

send() { echo "$1" >&"$IN"; read -r -t 60 _ <&"$OUT" || fail "'$1' was not sent"; echo "sent: $1"; }
in_app() { adb shell "run-as $APP sh -c '$1'"; }
notices() { adb shell dumpsys notification --noredact | grep "android.title=" || true; }
# Waits up to $2 seconds for a notification that says $1.
expect() {
  local start=$SECONDS
  while [[ $(notices) != *"$1"* ]]; do
    [ $((SECONDS - start)) -lt "$2" ] || { notices; fail "no notification '$1' in $2 s"; }
    sleep 2
  done
  echo "'$1' after $((SECONDS - start)) s"
}
# Chooses how to look for messages, as Flutter would, and starts it, as a restart of the phone would.
mode() {
  adb shell am force-stop $APP
  cat > "$WORK/background.xml" <<XML
<?xml version='1.0' encoding='utf-8' standalone='yes' ?>
<map>
    <string name="mode">$1</string>
    <string name="root">/data/data/$APP/files</string>
    <string name="nodes">$ADDRESS</string>
    <boolean name="outside" value="false" />
</map>
XML
  adb push "$WORK/background.xml" /data/local/tmp/background.xml > /dev/null
  in_app "mkdir -p shared_prefs && cp /data/local/tmp/background.xml shared_prefs/background.xml"
  adb shell am broadcast --include-stopped-packages -n $APP/.WakeReceiver > /dev/null
}

# A phone that has just started may drop its connection, also while it changes to root.
for try in {1..20}; do
  [[ $(timeout 10 adb shell id -u 2> /dev/null) != 0 ]] || break
  [ "$try" -lt 20 ] || fail "no root access to the phone"
  timeout 10 adb root > /dev/null 2>&1 || true
  sleep 3
done
adb install -r "$APK" > /dev/null
adb shell pm grant $APP android.permission.POST_NOTIFICATIONS
# What the user accepts when turning notifications on.
adb shell dumpsys deviceidle whitelist +$APP
tar -C "$WORK" -cf "$WORK/account.tar" account
adb push "$WORK/account.tar" /data/local/tmp/account.tar > /dev/null
adb shell chmod 644 /data/local/tmp/account.tar
in_app "mkdir -p files && tar -xf /data/local/tmp/account.tar -C files"

echo "--- now and then"
mode periodic
send "secret one"
adb shell cmd jobscheduler run -f $APP 1
expect "You have a new message" 90

echo "--- every few minutes"
mode instant
sleep 5
[[ $(adb shell dumpsys activity services $APP) == *"isForeground=true"* ]] || fail "the service is not running"
send "secret two"
expect "You have 2 new messages" 240
if [ -n "$SHOT" ]; then
  adb shell input keyevent KEYCODE_WAKEUP; adb shell wm dismiss-keyguard
  adb shell cmd statusbar expand-notifications; sleep 3
  adb exec-out screencap -p > "$SHOT"
  adb shell cmd statusbar collapse
fi

echo "--- asleep"
adb shell dumpsys battery unplug
adb shell input keyevent KEYCODE_SLEEP
adb shell dumpsys deviceidle force-idle
send "secret three"
expect "You have 3 new messages" 300

if [[ $(adb shell dumpsys notification --noredact) == *secret* ]]; then fail "the notification shows the message"; fi
echo "ANDROID NOTIFICATIONS CHECK: PASSED"
