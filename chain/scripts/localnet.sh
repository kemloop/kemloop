#!/usr/bin/env bash
# Local chain of phase 1: four kemloopd validators with ML-DSA-65 consensus
# keys and ML-DSA-65 accounts, on one machine.
#
# Usage:
#   chain/scripts/localnet.sh            start the chain, run the checks, stop
#   KEEP=1 chain/scripts/localnet.sh     leave the chain running at the end
#   SKIP_DEMO=1 chain/scripts/localnet.sh  skip the Rust mailbox demo (identity
#                                          check only; no cargo needed)
#   NODES=5 DOWN=2 DEMO_FILE=f chain/scripts/localnet.sh
#                                        passed to scripts/local-demo.sh: number of
#                                        mailbox nodes, how many stop before
#                                        collection, and the file to send
#                                        (scripts/phase1-gate.sh uses this)
#
# What it checks:
#   1. the four validators produce blocks, signed with ML-DSA-65;
#   2. unless SKIP_DEMO=1: scripts/local-demo.sh sends a file from Alice to Bob
#      through the mailbox nodes (three by default), Bob's Kemloop identity is imported into the
#      chain keyring (same seed, same kem1... address), registered in
#      x/identity, and Bob's "collected" attestation is verified and stored by
#      x/attestations;
#   3. a second copy of the same attestation is refused;
#   4. with SKIP_DEMO=1, scan.py writes the summary of the network explorer.
#
# Needs: go (chain/go.mod version or newer), jq, curl, python3, od, base64; cargo for
# the demo. In the Nix dev shell everything is there: nix develop -c chain/scripts/localnet.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
CHAIN_ID="${CHAIN_ID:-kemloop-local-1}"
DENOM=utkem
WORK="$(mktemp -d)"
BIN="$WORK/kemloopd"
PIDS=()

cleanup() {
  if [ "${KEEP:-0}" = 1 ]; then
    echo "chain left running in $WORK (pids ${PIDS[*]}); stop with: kill ${PIDS[*]}"
    return
  fi
  [ ${#PIDS[@]} -gt 0 ] && kill "${PIDS[@]}" 2>/dev/null || true
  wait 2>/dev/null || true
  rm -rf "$WORK"
}
trap cleanup EXIT

step() { printf '\n== %s\n' "$*"; }
hexof() { od -An -v -tx1 | tr -d ' \n'; }

step "building kemloopd"
(cd "$ROOT/chain" && go build -o "$BIN" ./cmd/kemloopd)
K() { "$BIN" "$@" 2> >(grep -v '^WARNING: sonic' >&2); }

step "creating 4 validators (ML-DSA-65 consensus and account keys)"
K testnet init-files --validator-count 4 --output-dir "$WORK/net" --chain-id "$CHAIN_ID" \
  --keyring-backend test --single-host --commit-timeout 1s > /dev/null
H="$WORK/net/node0/kemloopd"
KR=(--home "$H" --keyring-backend test)
TXF=("${KR[@]}" --chain-id "$CHAIN_ID" --fees "4000$DENOM" --gas 600000 -y --output json)

for i in 0 1 2 3; do
  "$BIN" start --home "$WORK/net/node$i/kemloopd" > "$WORK/node$i.log" 2>&1 &
  PIDS+=($!)
done

height() { curl -s localhost:26657/status | jq -r '.result.sync_info.latest_block_height // 0' 2>/dev/null || echo 0; }
for _ in $(seq 120); do [ "$(height)" -ge 3 ] && break; sleep 1; done
[ "$(height)" -ge 3 ] || { echo "no blocks; see $WORK/node0.log"; tail -20 "$WORK/node0.log"; exit 1; }
KEYTYPE=$(curl -s localhost:26657/status | jq -r .result.validator_info.pub_key.type)
echo "height $(height); validator key type: $KEYTYPE"
[ "$KEYTYPE" = "cometbft/PubKeyMlDsa65" ]

# Sends a transaction and waits until it is in a block; prints the result.
tx() {
  local hash
  hash=$(K tx "$@" "${TXF[@]}" | jq -r .txhash)
  for _ in $(seq 30); do
    if res=$(K q tx "$hash" --home "$H" --output json 2>/dev/null); then
      echo "$res"
      return
    fi
    sleep 1
  done
  echo "transaction $hash not included" >&2
  exit 1
}
must_pass() { local r; r=$(tx "$@"); [ "$(jq -r .code <<<"$r")" = 0 ] || { jq -r .raw_log <<<"$r"; exit 1; }; echo "$r"; }
vk_of() { K keys show "$1" "${KR[@]}" --output json | jq -r '.pubkey|fromjson|.key' | base64 -d | hexof; }

if [ "${SKIP_DEMO:-0}" = 1 ]; then
  step "registering the identity of node0 with a test receive key"
  EK=$(jq -r '.vectors[0].ek' "$ROOT/spec/test-vectors/kemloop/envelope-v1.json")
  must_pass identity register "$(vk_of node0)" "4b4c504b010001$EK" --from node0 > /dev/null
  ADDR=$(K keys show node0 -a "${KR[@]}")
  K q identity identity "$ADDR" --home "$H" --output json | jq -c '.identity | {address, registered_height, receive_keys: (.receive_keys|length)}'
  step "writing the summary for the network explorer (scan.py)"
  "$ROOT/chain/scripts/scan.py" "$WORK/scan-data.json"
  jq -e '.total == 1 and .kinds.identity == 1 and .validators == 4 and .failures == []' "$WORK/scan-data.json"
  echo "OK: identity registered"
  exit 0
fi

step "sending a file from Alice to Bob through mailbox nodes (scripts/local-demo.sh)"
(cd "$ROOT" && OUT_DIR="$WORK/demo" scripts/local-demo.sh ${DEMO_FILE:+"$DEMO_FILE"})

step "importing Bob's Kemloop identity into the chain keyring"
# identity.klik is "KLIK" ‖ 0x01 ‖ 0x0101 ‖ 32-byte seed. The SDK's ml_dsa_65
# key type derives the same key from the same seed.
SEED=$(tail -c 32 "$WORK/demo/bob/identity.klik" | hexof)
K keys import-hex bob "$SEED" --key-type ml_dsa_65 "${KR[@]}"
BOB=$(K keys show bob -a "${KR[@]}")
TARGET=$(cd "$ROOT" && cargo metadata --format-version 1 --no-deps | jq -r .target_directory)
SIGNER=$("$TARGET/${PROFILE:-release}/kemloop" verify "$WORK/demo/collected.klat" | awk '/signer:/ {print $2}')
echo "chain address of Bob: $BOB; signer in his attestation: $SIGNER"
[ "$BOB" = "$SIGNER" ]

step "funding Bob and registering his identity"
must_pass bank send node0 "$BOB" "1000000$DENOM" > /dev/null
must_pass identity register "$(vk_of bob)" "$WORK/demo/bob-receive.pk" --from bob > /dev/null
K q identity identity "$BOB" --home "$H" --output json | jq -c '.identity | {address, registered_height, receive_keys: (.receive_keys|length)}'

step "putting Bob's collected attestation on chain (relayed by node0)"
must_pass attestations submit "$WORK/demo/collected.klat" --from node0 \
  | jq -c '[.events[] | select(.type == "kemloop.attestations.recorded") | .attributes | map({(.key): .value}) | add][0]'

step "a second copy is refused"
r=$(tx attestations submit "$WORK/demo/collected.klat" --from node0)
[ "$(jq -r .code <<<"$r")" != 0 ] && jq -r .raw_log <<<"$r"

echo
echo "OK: blocks signed with ML-DSA-65, identity registered, attestation verified and stored on chain"
