#!/usr/bin/env bash
# Checks local-nodes.ps1 end to end: starts the nodes with it, reads their
# addresses from the page it serves, and sends a file between two accounts.
#
# Usage: scripts/local-nodes/check.sh BIN_DIR [extra local-nodes.ps1 arguments]
#   BIN_DIR holds kemloop-mailbox and kemloop (with .exe on Windows).
#   POWERSHELL chooses the PowerShell to use (default: pwsh).
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
BIN="$(cd "$1" && pwd)"; shift
EXE=""; [ -f "$BIN/kemloop.exe" ] && EXE=.exe
WORK="$(mktemp -d)"
native() { if command -v cygpath > /dev/null; then cygpath -w "$1"; else echo "$1"; fi; }

"${POWERSHELL:-pwsh}" -NoProfile -ExecutionPolicy Bypass -File "$(native "$HERE/local-nodes.ps1")" \
  -NodeExe "$(native "$BIN/kemloop-mailbox$EXE")" -DataDir "$(native "$WORK/data dir")" "$@" \
  > "$WORK/window.log" 2>&1 &
PID=$!
finish() {
  local status=$?
  # A killed PowerShell does not stop its nodes, unlike Ctrl+C.
  if [ -n "$EXE" ]; then taskkill //F //IM kemloop-mailbox.exe > /dev/null 2>&1 || true
  else pkill -P "$PID" || true; fi
  kill "$PID" 2> /dev/null || true
  wait "$PID" 2> /dev/null || true
  echo "--- what the window showed"; cat "$WORK/window.log"
  exit "$status"
}
trap finish EXIT

URL=""
for _ in $(seq 60); do
  URL=$(grep -oE 'http://[0-9.]+:[0-9]+' "$WORK/window.log" 2> /dev/null | head -n1 || true)
  [ -n "$URL" ] && break
  kill -0 "$PID" || { echo "FAIL: the script stopped" >&2; exit 1; }
  sleep 1
done
curl -fsS "$URL/" > "$WORK/page.html"
[ "$(curl -s -o /dev/null -w '%{http_code}' "$URL/data/node1/node.key")" = 404 ] \
  || { echo "FAIL: the page serves other files" >&2; exit 1; }
NODES=()
while read -r a; do NODES+=(--node "$a"); done < <(grep -oE '/ip4/[^<[:space:]]+/p2p/[A-Za-z0-9]+' "$WORK/page.html")
[ "${#NODES[@]}" -eq 6 ] || { echo "FAIL: expected 3 node addresses on the page" >&2; exit 1; }

# The paths Git Bash would rewrite (/ip4/…) must reach the program as they are.
export MSYS2_ARG_CONV_EXCL='/ip4/'
cd "$WORK"
kl() { local who=$1; shift; "$BIN/kemloop$EXE" --home "$who" "$@"; }
kl alice identity new > /dev/null
kl bob identity new > /dev/null
BOB=$(kl bob identity show | awk '/address/ {print $2}')
echo "hello over the local nodes" > message.txt
kl bob receive-key bob.pk > /dev/null
kl alice send --to "$BOB" --key bob.pk "${NODES[@]}" --receipt r.klrc message.txt
kl bob collect r.klrc "${NODES[@]}" --out got.txt
cmp message.txt got.txt
sleep 2
grep -q '\[node 1\].*request="store" result=ok' window.log \
  || { echo "FAIL: the window does not show what the nodes do" >&2; exit 1; }
echo "LOCAL NODES CHECK: PASSED"
