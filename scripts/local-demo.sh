#!/usr/bin/env bash
# Local demo of phase 1: three mailbox nodes, two accounts, one file sent and collected.
#
# Usage: scripts/local-demo.sh [FILE]
# Builds the binaries (release, or debug with PROFILE=debug), runs everything under
# a temporary directory, and cleans up. With OUT_DIR set, the two accounts, the
# receipt and the collected attestation are copied there first (chain/scripts/
# localnet.sh uses them to put the attestation on chain).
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
cleanup() { kill "${PIDS[@]}" 2>/dev/null || true; rm -rf "$WORK"; }
trap cleanup EXIT

FILE="${1:-$WORK/hello.txt}"
[ -f "$FILE" ] || echo "Hello from Kemloop, $(date -u)" > "$FILE"

start_node() { # name port [bootstrap]
  local args=(--data-dir "$WORK/$1" --listen "/ip4/127.0.0.1/udp/$2/quic-v1")
  [ -n "${3:-}" ] && args+=(--bootstrap "$3")
  RUST_LOG=warn "$BIN/kemloop-mailbox" "${args[@]}" > "$WORK/$1.addr" &
  PIDS+=($!)
  for _ in $(seq 100); do [ -s "$WORK/$1.addr" ] && break; sleep 0.1; done
}

start_node node1 4101
N1=$(head -n1 "$WORK/node1.addr")
start_node node2 4102 "$N1"
start_node node3 4103 "$N1"
sleep 2
echo "mailbox nodes up; bootstrap: $N1"

kl() { "$BIN/kemloop" "$@"; }
kl --home "$WORK/alice" identity new
kl --home "$WORK/bob" identity new
BOB=$(kl --home "$WORK/bob" identity show | awk '/address/ {print $2}')
kl --home "$WORK/bob" receive-key "$WORK/bob-receive.pk" > /dev/null

kl --home "$WORK/alice" send --to "$BOB" --key "$WORK/bob-receive.pk" \
   --node "$N1" --receipt "$WORK/packet.klrc" "$FILE"
kl verify "$WORK/packet.klrc"
kl --home "$WORK/bob" collect "$WORK/packet.klrc" --node "$N1" --out "$WORK/received"
kl verify "$WORK/bob/attestations/"*.klat
cmp "$FILE" "$WORK/received" && echo "OK: the received file is identical to the original"

if [ -n "${OUT_DIR:-}" ]; then
  mkdir -p "$OUT_DIR"
  cp -r "$WORK/alice" "$WORK/bob" "$WORK/packet.klrc" "$WORK/bob-receive.pk" "$OUT_DIR/"
  cp "$WORK/bob/attestations/"*.klat "$OUT_DIR/collected.klat"
  echo "accounts, receipt and attestation copied to $OUT_DIR"
fi
