#!/usr/bin/env bash
# Phase 1 gate (issue #28), as one automated run:
#
#   1. a 1 MiB file goes from Alice to Bob through 5 mailbox nodes
#      (k = 12, n = 20: 4 fragments per node);
#   2. 2 of the 5 nodes stop after sending; Bob still rebuilds the file;
#   3. the 3 nodes that were up delete their fragments on collection;
#   4. Bob's "collected" attestation is verified and stored by the chain
#      (4 kemloopd validators with ML-DSA-65 keys), and a duplicate is refused;
#   5. the formal models find no attack: every Tamarin lemma is verified and
#      Quint finds no invariant violation (formal/check.sh).
#
# Usage: nix develop -c scripts/phase1-gate.sh
#        SKIP_MODELS=1 scripts/phase1-gate.sh   (step 5 is run by its own CI job)
# Prints "PHASE 1 GATE: PASSED" at the end, or stops at the first failure.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

head -c 1048576 /dev/urandom > "$WORK/file.bin"

echo "== steps 1 to 4: 5 mailbox nodes, 2 down, collection, attestation on chain"
NODES=5 DOWN=2 DEMO_FILE="$WORK/file.bin" chain/scripts/localnet.sh

if [ "${SKIP_MODELS:-0}" = 1 ]; then
  echo "== step 5 skipped (SKIP_MODELS=1)"
else
  echo "== step 5: formal models"
  formal/check.sh
fi

echo
echo "PHASE 1 GATE: PASSED"
