#!/usr/bin/env bash
# Local demo of conversations (spec/06) with the `kemloop` command: three
# accounts, three mailbox nodes, a group chat, and a member removed.
#
# Usage: scripts/chat-demo.sh
#
# Builds the binaries (release, or debug with PROFILE=debug) and runs
# everything under a temporary directory. Every conversation frame (key
# package, welcome, commit, message) travels as a mailbox packet: the
# recipient makes a one-time receive key, the sender sends the frame with
# `kemloop send`, and the recipient collects it with `kemloop collect` and
# processes it with `kemloop chat receive` (or `chat join`).
#
# What it checks:
#   1. Alice creates a conversation and adds Bob and Carol from their key packages;
#   2. a message from Alice and a reply from Bob reach every other member;
#   3. Alice removes Carol: Carol learns it, and cannot read the next message;
#   4. Alice links a laptop by its QR fingerprint (ADR 0009) and adds it to the
#      conversation: Bob's message reaches both of her devices; after she unlinks
#      the laptop, it cannot read the next message and Alice is still a member;
#   5. every command runs as a new process, so the state on disk is what carries
#      the conversation from one step to the next.
set -euo pipefail

PROFILE="${PROFILE:-release}"
if [ "$PROFILE" = release ]; then
  cargo build --quiet --release -p mailbox-node -p kemloop-cli
else
  cargo build --quiet -p mailbox-node -p kemloop-cli
fi
BIN="$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/$PROFILE"
WORK="$(mktemp -d)"
PIDS=()
cleanup() {
  for p in "${PIDS[@]}"; do kill "$p" 2>/dev/null || true; done
  wait 2>/dev/null || true
  rm -rf "$WORK"
}
trap cleanup EXIT

for i in 1 2 3; do
  args=(--data-dir "$WORK/node$i" --listen "/ip4/127.0.0.1/udp/$((4200 + i))/quic-v1")
  [ "$i" -gt 1 ] && args+=(--bootstrap "$(head -n1 "$WORK/node1.addr")")
  RUST_LOG=warn "$BIN/kemloop-mailbox" "${args[@]}" > "$WORK/node$i.addr" &
  PIDS+=($!)
  for _ in $(seq 100); do [ -s "$WORK/node$i.addr" ] && break; sleep 0.1; done
  [ -s "$WORK/node$i.addr" ] || { echo "node $i did not start" >&2; exit 1; }
done
sleep 2
NODES=()
for i in 1 2 3; do NODES+=(--node "$(head -n1 "$WORK/node$i.addr")"); done
echo "3 mailbox nodes up"

kl() { local who=$1; shift; "$BIN/kemloop" --home "$WORK/$who" "$@"; }
for who in alice bob carol; do kl "$who" identity new > /dev/null 2>&1; done
addr() { kl "$1" identity show | awk '/address/ {print $2}'; }
ALICE=$(addr alice); BOB=$(addr bob); CAROL=$(addr carol)

# deliver FROM TO FILE: carries FILE as a mailbox packet; prints the collected path.
# (It runs in a subshell, so each call takes a fresh name from mktemp.)
deliver() {
  local N
  N=$(basename "$(mktemp -u "$WORK/XXXXXXXX")")
  kl "$2" receive-key "$WORK/rk$N.pk" > /dev/null
  kl "$1" send --to "$(addr "$2")" --key "$WORK/rk$N.pk" "${NODES[@]}" \
     --receipt "$WORK/p$N.klrc" "$3" > /dev/null 2>&1
  kl "$2" collect "$WORK/p$N.klrc" "${NODES[@]}" --out "$WORK/got$N.klcm" 2> /dev/null
  echo "$WORK/got$N.klcm"
}
expect() { # output pattern
  grep -qF -- "$2" <<< "$1" || { echo "FAIL: expected '$2' in: $1" >&2; exit 1; }
}

# 1. Bob and Carol send key packages to Alice; Alice creates and adds them.
kl bob chat key-package --out "$WORK/bob.kp" 2> /dev/null
kl carol chat key-package --out "$WORK/carol.kp" 2> /dev/null
BOB_KP=$(deliver bob alice "$WORK/bob.kp")
CAROL_KP=$(deliver carol alice "$WORK/carol.kp")
ID=$(kl alice chat create)
kl alice chat add "$ID" "$BOB_KP" "$CAROL_KP" --commit "$WORK/add.commit" --welcome "$WORK/add.welcome" 2> /dev/null
for who in bob carol; do
  got=$(kl "$who" chat join "$(deliver alice "$who" "$WORK/add.welcome")" 2> /dev/null)
  [ "$got" = "$ID" ] || { echo "FAIL: $who joined $got, not $ID" >&2; exit 1; }
done
echo "OK: Alice, Bob and Carol are in conversation $ID"
kl bob chat list

# 2. Messages both ways.
kl alice chat send "$ID" "hello everyone" --out "$WORK/m1"
for who in bob carol; do
  expect "$(kl "$who" chat receive "$(deliver alice "$who" "$WORK/m1")")" "$ALICE: hello everyone"
done
kl bob chat send "$ID" "hi Alice" --out "$WORK/m2"
for who in alice carol; do
  expect "$(kl "$who" chat receive "$(deliver bob "$who" "$WORK/m2")")" "$BOB: hi Alice"
done
echo "OK: messages reached every other member"

# 3. Alice removes Carol.
kl alice chat remove "$ID" "$CAROL" --out "$WORK/rm.commit" 2> /dev/null
expect "$(kl bob chat receive "$(deliver alice bob "$WORK/rm.commit")")" "removed $CAROL"
expect "$(kl carol chat receive "$(deliver alice carol "$WORK/rm.commit")")" "you were removed"
kl alice chat send "$ID" "Carol cannot read this" --out "$WORK/m3"
expect "$(kl bob chat receive "$(deliver alice bob "$WORK/m3")")" "Carol cannot read this"
if kl carol chat receive "$(deliver alice carol "$WORK/m3")" 2> /dev/null; then
  echo "FAIL: Carol read a message sent after her removal" >&2; exit 1
fi
[ -z "$(kl carol chat list)" ] || { echo "FAIL: Carol still lists the conversation" >&2; exit 1; }
echo "OK: Carol was removed and cannot read later messages"

# 4. Alice links a laptop. The laptop shows a QR code with its key fingerprint;
#    Alice's phone (which holds the identity key) checks the carried key against
#    it and certifies it; the laptop installs the certificate.
QR=$(kl alice-laptop device new --out "$WORK/laptop.klvk" 2> /dev/null)
kl alice device link "$WORK/laptop.klvk" --fingerprint "$QR" --out "$WORK/laptop.kldc" 2> /dev/null
kl alice-laptop device install "$WORK/laptop.kldc" 2> /dev/null
[ "$(addr alice-laptop)" = "$ALICE" ] || { echo "FAIL: the laptop does not speak for Alice" >&2; exit 1; }
# A key that does not match the scanned fingerprint is refused.
kl mallory device new --out "$WORK/mallory.klvk" > /dev/null 2>&1
if kl alice device link "$WORK/mallory.klvk" --fingerprint "$QR" --out "$WORK/bad.kldc" 2> /dev/null; then
  echo "FAIL: a key that does not match the QR code was certified" >&2; exit 1
fi
kl alice-laptop chat key-package --out "$WORK/laptop.kp" 2> /dev/null
LAPTOP_KP=$(deliver alice-laptop alice "$WORK/laptop.kp")
kl alice chat add "$ID" "$LAPTOP_KP" --commit "$WORK/dev.commit" --welcome "$WORK/dev.welcome" 2> /dev/null
expect "$(kl bob chat receive "$(deliver alice bob "$WORK/dev.commit")")" "added $ALICE"
kl alice-laptop chat join "$(deliver alice alice-laptop "$WORK/dev.welcome")" > /dev/null 2>&1
kl bob chat send "$ID" "to both of your devices" --out "$WORK/m4"
for who in alice alice-laptop; do
  expect "$(kl "$who" chat receive "$(deliver bob "$who" "$WORK/m4")")" "$BOB: to both of your devices"
done
echo "OK: Alice's laptop is linked and reads the conversation"
kl alice chat list

# 5. The laptop is lost: Alice unlinks it from her phone.
LAPTOP_FP=$(kl alice-laptop device show | awk '/^device:/ {print $2}')
kl alice chat unlink "$ID" "$LAPTOP_FP" --out "$WORK/unlink.commit" 2> /dev/null
expect "$(kl alice-laptop chat receive "$(deliver alice alice-laptop "$WORK/unlink.commit")")" "you were removed"
kl bob chat receive "$(deliver alice bob "$WORK/unlink.commit")" > /dev/null
kl bob chat send "$ID" "after the unlink" --out "$WORK/m5"
expect "$(kl alice chat receive "$(deliver bob alice "$WORK/m5")")" "$BOB: after the unlink"
if kl alice-laptop chat receive "$(deliver bob alice-laptop "$WORK/m5")" 2> /dev/null; then
  echo "FAIL: the unlinked laptop read a later message" >&2; exit 1
fi
echo "OK: the unlinked laptop cannot read later messages; Alice is still a member"
echo "CHAT DEMO: PASSED"
