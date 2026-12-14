#!/usr/bin/env bash
# Checks the formal models and fails if any property does not hold.
#   nix develop -c formal/check.sh
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C.UTF-8   # tamarin prints Unicode

echo "== Tamarin: send and collect"
out=$(tamarin-prover --prove tamarin/send_collect.spthy +RTS -N4 -RTS 2>&1)
summary=$(sed -n '/summary of summaries/,$p' <<<"$out")
echo "$summary"
lemmas=$(grep -cE '\((all-traces|exists-trace)\)' <<<"$summary" || true)
verified=$(grep -cE '\((all-traces|exists-trace)\): verified' <<<"$summary" || true)
if [ "$lemmas" = 0 ] || [ "$lemmas" != "$verified" ]; then
  echo "FAIL: $verified of $lemmas lemmas verified"
  exit 1
fi

echo "== Quint: mailbox life cycle"
quint test quint/mailbox.qnt
quint run --max-samples="${QUINT_SAMPLES:-10000}" --max-steps=40 --invariant=safety --seed=1 quint/mailbox.qnt | grep -E '^\[(ok|violation)\]'
# The simulator must reach the interesting states, or the invariant says nothing.
for witness in 'PACKETS.forall(p => not(meta.get(p).collected))' \
               'PACKETS.forall(p => not(meta.get(p).collected and NODES.exists(x => held.get((x, p)) > 0)))' \
               'up.size() >= 4'; do
  if quint run --max-samples=2000 --max-steps=40 --invariant="$witness" --seed=1 quint/mailbox.qnt > /dev/null 2>&1; then
    echo "FAIL: the simulator never reached a state where this is false: $witness"
    exit 1
  fi
done
echo "OK: all lemmas verified; no invariant violation; witnesses reached"
