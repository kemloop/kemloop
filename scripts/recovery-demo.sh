#!/usr/bin/env bash
# Local demo of account recovery (spec/09) with the `kemloop recovery` commands.
#
# Usage: scripts/recovery-demo.sh
#
# Builds `kemloop` (release, or debug with PROFILE=debug) and runs everything
# under a temporary directory; no network is needed.
#
# What it checks:
#   1. layer 1: a new phone receives the identity key from the old one, after
#      the fingerprint check; a wrong fingerprint or account is refused;
#   2. layer 2: a passphrase backup restores the same account on a new device,
#      and a wrong passphrase is refused;
#   3. layer 2: 3-of-5 shares restore the same account; two shares, a repeated
#      share and shares of two accounts are refused;
#   4. a linked device cannot make backups or shares (only the identity holder can).
set -euo pipefail

PROFILE="${PROFILE:-release}"
if [ "$PROFILE" = release ]; then
  cargo build --quiet --release -p kemloop-cli
else
  cargo build --quiet -p kemloop-cli
fi
BIN="$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/$PROFILE"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

k() { "$BIN/kemloop" --home "$WORK/$1" "${@:2}"; }
fail() { echo "RECOVERY DEMO: FAILED: $*" >&2; exit 1; }
refused() { if "$@" >/dev/null 2>&1; then fail "expected a refusal: ${*:2}"; fi; }

k phone identity new >/dev/null 2>&1
ADDR="$(k phone identity show | sed -n 's/^address: *//p')"
[ -n "$ADDR" ] || fail "no address"
echo "account: $ADDR"

echo "== layer 1: move the identity key to a new phone"
FP="$(k phone2 recovery receive --out "$WORK/phone2.pk" 2>/dev/null)"
refused k phone recovery send "$WORK/phone2.pk" --fingerprint "kemloop:transfer:$(printf '0%.0s' {1..64})" --out "$WORK/bad.sealed"
k phone recovery send "$WORK/phone2.pk" --fingerprint "$FP" --out "$WORK/id.sealed" 2>/dev/null
k other identity new >/dev/null 2>&1
OTHER="$(k other identity show | sed -n 's/^address: *//p')"
refused k phone2 recovery accept "$WORK/id.sealed" --account "$OTHER"
[ "$(k phone2 recovery accept "$WORK/id.sealed" --account "$ADDR" 2>/dev/null)" = "$ADDR" ] || fail "transfer gave another account"
[ ! -e "$WORK/phone2/transfer.klsk" ] || fail "the one-time key was not deleted"
echo "ok: the new phone holds $ADDR"

echo "== layer 2: passphrase backup"
printf 'correct horse battery staple\n' > "$WORK/pass"
printf 'wrong horse battery staple\n' > "$WORK/wrong"
printf 'short\n' > "$WORK/short"
refused k phone recovery backup --out "$WORK/weak.klbk" --passphrase-file "$WORK/short"
k phone recovery backup --out "$WORK/backup.klbk" --passphrase-file "$WORK/pass" 2>/dev/null
refused k fromwrong recovery restore-backup "$WORK/backup.klbk" --passphrase-file "$WORK/wrong"
[ ! -e "$WORK/fromwrong/identity.klik" ] || fail "a wrong passphrase left a key"
[ "$(k frombackup recovery restore-backup "$WORK/backup.klbk" --passphrase-file "$WORK/pass" 2>/dev/null)" = "$ADDR" ] || fail "backup gave another account"
echo "ok: restored $ADDR from the backup; a wrong passphrase was refused"

echo "== layer 2: 3-of-5 shares"
k phone recovery split --threshold 3 --shares 5 --out-dir "$WORK/shares" 2>/dev/null
k other recovery split --threshold 3 --shares 5 --out-dir "$WORK/other-shares" 2>/dev/null
S="$WORK/shares"
refused k two recovery combine "$S/share-1.klsh" "$S/share-4.klsh"
refused k dup recovery combine "$S/share-1.klsh" "$S/share-1.klsh" "$S/share-4.klsh"
refused k mixed recovery combine "$S/share-1.klsh" "$S/share-2.klsh" "$WORK/other-shares/share-3.klsh"
[ "$(k fromshares recovery combine "$S/share-2.klsh" "$S/share-5.klsh" "$S/share-3.klsh" 2>/dev/null)" = "$ADDR" ] || fail "shares gave another account"
echo "ok: restored $ADDR from shares 2, 3 and 5; too few, repeated and mixed shares were refused"

echo "== a linked device cannot make backups or shares"
FPL="$(k laptop device new --out "$WORK/laptop.klvk" 2>/dev/null)"
k phone device link "$WORK/laptop.klvk" --fingerprint "$FPL" --out "$WORK/laptop.kldc" 2>/dev/null
k laptop device install "$WORK/laptop.kldc" 2>/dev/null
refused k laptop recovery backup --out "$WORK/l.klbk" --passphrase-file "$WORK/pass"
refused k laptop recovery split --threshold 2 --shares 3 --out-dir "$WORK/l-shares"
echo "ok"

echo "RECOVERY DEMO: PASSED"
