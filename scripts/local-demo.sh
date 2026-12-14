#!/usr/bin/env bash
# Local demo of phase 1: mailbox nodes, two accounts, one file sent and collected.
#
# Usage: scripts/local-demo.sh [FILE]
#
# Builds the binaries (release, or debug with PROFILE=debug), runs everything under
# a temporary directory, and cleans up. Settings (environment variables):
#   NODES    number of mailbox nodes (default 3)
#   DOWN     how many of them stop after the file is sent and before it is
#            collected (default 0; never the first node)
#   OUT_DIR  if set, the two accounts, the receipt and the collected attestation
#            are copied there (chain/scripts/localnet.sh uses them to put the
#            attestation on chain)
#
# What it checks:
#   1. the fragments are spread over every node;
#   2. with DOWN nodes stopped, Bob still rebuilds the file, identical to the original;
#   3. every node that was up deleted its fragments and keeps a tombstone; the
#      nodes that were down still hold theirs (encrypted, to a receive key that
#      Bob has deleted) until the receipt expires.
set -euo pipefail

NODES="${NODES:-3}"
DOWN="${DOWN:-0}"
[ "$DOWN" -lt "$NODES" ] || { echo "DOWN must be smaller than NODES" >&2; exit 2; }

PROFILE="${PROFILE:-release}"
if [ "$PROFILE" = release ]; then
  cargo build --quiet --release -p mailbox-node -p kemloop-cli
else
  cargo build --quiet -p mailbox-node -p kemloop-cli
fi
BIN="$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/$PROFILE"
WORK="$(mktemp -d)"
declare -A PID
cleanup() {
  for p in "${PID[@]}"; do kill "$p" 2>/dev/null || true; done
  wait 2>/dev/null || true
  rm -rf "$WORK"
}
trap cleanup EXIT

FILE="${1:-$WORK/hello.txt}"
[ -f "$FILE" ] || echo "Hello from Kemloop, $(date -u)" > "$FILE"

start_node() { # number [bootstrap]
  local name="node$1" args=(--data-dir "$WORK/node$1" --listen "/ip4/127.0.0.1/udp/$((4100 + $1))/quic-v1")
  [ -n "${2:-}" ] && args+=(--bootstrap "$2")
  RUST_LOG=warn "$BIN/kemloop-mailbox" "${args[@]}" > "$WORK/$name.addr" &
  PID[$1]=$!
  for _ in $(seq 100); do [ -s "$WORK/$name.addr" ] && break; sleep 0.1; done
  [ -s "$WORK/$name.addr" ] || { echo "node $1 did not start" >&2; exit 1; }
}
stop_node() { kill "${PID[$1]}"; wait "${PID[$1]}" 2>/dev/null || true; unset "PID[$1]"; }
addr() { head -n1 "$WORK/node$1.addr"; }
stats() { "$BIN/kemloop-mailbox" --data-dir "$WORK/node$1" --stats; }

start_node 1
for i in $(seq 2 "$NODES"); do start_node "$i" "$(addr 1)"; done
sleep 2
echo "$NODES mailbox nodes up; bootstrap: $(addr 1)"

ALL=()
for i in $(seq 1 "$NODES"); do ALL+=(--node "$(addr "$i")"); done
UP=$((NODES - DOWN))
LIVE=()
for i in $(seq 1 "$UP"); do LIVE+=(--node "$(addr "$i")"); done

kl() { "$BIN/kemloop" "$@"; }
kl --home "$WORK/alice" identity new
kl --home "$WORK/bob" identity new
BOB=$(kl --home "$WORK/bob" identity show | awk '/address/ {print $2}')
kl --home "$WORK/bob" receive-key "$WORK/bob-receive.pk" > /dev/null

kl --home "$WORK/alice" send --to "$BOB" --key "$WORK/bob-receive.pk" \
   "${ALL[@]}" --receipt "$WORK/packet.klrc" "$FILE" 2> "$WORK/send.log"
cat "$WORK/send.log" >&2
SPREAD=$(sed -n 's/^sent: [0-9]* fragments on \([0-9]*\) nodes.*/\1/p' "$WORK/send.log")
[ "$SPREAD" = "$NODES" ] || { echo "FAIL: fragments on $SPREAD of $NODES nodes" >&2; exit 1; }
kl verify "$WORK/packet.klrc"

if [ "$DOWN" -gt 0 ]; then
  for i in $(seq $((UP + 1)) "$NODES"); do stop_node "$i"; done
  echo "stopped $DOWN of $NODES nodes (nodes $((UP + 1))..$NODES)"
fi

kl --home "$WORK/bob" collect "$WORK/packet.klrc" "${LIVE[@]}" --out "$WORK/received"
kl verify "$WORK/bob/attestations/"*.klat
cmp "$FILE" "$WORK/received" && echo "OK: the received file is identical to the original"

# Stop the remaining nodes and look inside every store.
for i in $(seq 1 "$UP"); do stop_node "$i"; done
for i in $(seq 1 "$NODES"); do
  s=$(stats "$i")
  frags=$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["fragments"])' "$s")
  tombs=$(python3 -c 'import json,sys; print(json.loads(sys.argv[1])["tombstones"])' "$s")
  if [ "$i" -le "$UP" ]; then
    echo "node $i (up):   $s"
    [ "$frags" = 0 ] && [ "$tombs" = 1 ] || { echo "FAIL: node $i did not delete the packet" >&2; exit 1; }
  else
    echo "node $i (down): $s"
    [ "$frags" -gt 0 ] || { echo "FAIL: node $i should still hold its fragments" >&2; exit 1; }
  fi
done
echo "OK: every node that was up deleted its fragments on collection"

if [ -n "${OUT_DIR:-}" ]; then
  mkdir -p "$OUT_DIR"
  cp -r "$WORK/alice" "$WORK/bob" "$WORK/packet.klrc" "$WORK/bob-receive.pk" "$OUT_DIR/"
  cp "$WORK/bob/attestations/"*.klat "$OUT_DIR/collected.klat"
  echo "accounts, receipt and attestation copied to $OUT_DIR"
fi
