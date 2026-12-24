#!/usr/bin/env bash
# 0.5.11: every Bot gate fixture's seeded data (features::bot::personas::
# dump: each fixture's store, every table's rows sorted, and its files'
# SHA-256), written to <out.json>; prints each fixture's seeded and built
# SHA-256 (scripts/qa/bot_gate.py datalines). No model runs. scripts/qa/bot_gate.sh runs it before the
# bank and writes the lines into its report; `scripts/qa/bot_gate.py
# compare <report> <report>` refuses two runs whose data differ, and
# `scripts/qa/bot_gate.py datadiff <a.json> <b.json>` names what differs.
#
#   scripts/qa/fixture_dump.sh <out.json>
set -euo pipefail
cd "$(dirname "$0")/../.."
out="${1:?where to write the dump, e.g. /tmp/fixture-data.json}"
case "$out" in /*) ;; *) out="$PWD/$out" ;; esac
mkdir -p "$(dirname "$out")"
L="$(scripts/ensure_swift_runtime.sh)"
export RUSTFLAGS="${L#RUSTFLAGS=}" CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
log="$(mktemp -t fixture-dump-log)"
trap 'rm -f "$log"' EXIT
if ! AIJ_FIXTURE_DUMP="$out" scripts/heavy.sh cargo test --offline --locked -p juggler-app --lib -- \
  --ignored --nocapture --test-threads=1 --exact \
  features::bot::personas::dump::the_fixtures_seeded_data >"$log" 2>&1; then
  grep -m1 -A8 -E 'panicked|^error' "$log" >&2 || tail -20 "$log" >&2
  exit 1
fi
# Each fixture's seeded and built SHA-256, as scripts/qa/bot_gate.py
# splits the dump (its rule: what the code under test builds from the
# seeded events, decided row by row).
python3 scripts/qa/bot_gate.py datalines "$out"
