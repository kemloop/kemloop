#!/usr/bin/env bash
# Runs govulncheck on the chain and fails if the code calls a vulnerable
# function, except for the IDs listed (with a reason) in govulncheck-ignore.txt.
#
# Needs govulncheck on PATH:
#   go install golang.org/x/vuln/cmd/govulncheck@v1.11.0
set -euo pipefail
cd "$(dirname "$0")/.."

out=$(mktemp)
trap 'rm -f "$out"' EXIT
govulncheck -format json ./... > "$out"

# Findings whose trace reaches a function are the ones the code calls.
called=$(jq -r 'select(.finding != null) | .finding | select(.trace[0].function != null) | .osv' "$out" | sort -u)
ignored=$(sed -e 's/#.*//' -e 's/[[:space:]]//g' govulncheck-ignore.txt | grep -v '^$' | sort -u || true)

fail=0
for id in $called; do
  if grep -qx "$id" <<<"$ignored"; then
    echo "ignored (see govulncheck-ignore.txt): $id"
  else
    echo "VULNERABLE: $id  https://pkg.go.dev/vuln/$id"
    fail=1
  fi
done
if [ "$fail" = 1 ]; then
  echo "Details: govulncheck ./... (in chain/)"
  exit 1
fi
echo "govulncheck: no unhandled vulnerabilities in called code"
