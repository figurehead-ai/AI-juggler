#!/usr/bin/env bash
# Bot v3's gate (D-200, docs/design/bot-v3.md §3.8): asks every must-pass
# row (docs/qa/bot-personas/must-pass.md) on its fixtures and screens and
# on the long-running fixture, and Bot memory v2's V1 to V7, through the
# persona harness (features::bot::personas::harness) on this computer's
# Apple engine, with fixture data in temporary folders (nothing of the
# user's is read). 0.5.11: each fixture runs on its persona's own pinned
# clock and zone, with ids in write order and no wait that gives up on a
# loaded machine (juggler_core::clock), so two runs of one build send the
# model the same requests. Each answer is one case with code's checks
# (docs/qa/evidence/bot-gate/bank-<version>-cases.jsonl); the report,
# bank-<version>.txt, ends "SCORING PENDING", or "FAIL the run" when the
# run didn't finish. scripts/qa/bot_gate.py scores it, and only its
# merge writes the verdict; scripts/release_scope.py checks that verdict
# is the machine's. 0.5.11: every turn's Bot debug log goes to the run's
# own folder (bank-<version>/debug-log.jsonl, no size cap; each case names
# its turns), and scripts/qa/bot_debug_page.py lays a turn out for the
# reviewers, who judge each reply with its page: no reply counts as
# evaluated without its log turn. BOT_GATE_DEBUG_DIR=<folder> writes the
# log there instead (outside the repository); the report keeps its turn
# count, size and SHA-256 only. 0.5.11: before the bank, every fixture's
# seeded data is dumped (scripts/qa/fixture_dump.sh, to the same folder as
# fixture-data.json) and the report keeps each fixture's SHA-256, so
# `scripts/qa/bot_gate.py compare <report> <report>` shows two runs asked
# on the same data, or refuses.
#
#   scripts/qa/bot_gate.sh <version> [--items 1,42,66] [--fixture longrun]
set -euo pipefail
cd "$(dirname "$0")/../.."

version="${1:?a version, e.g. 0.5.11}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "not a version: $version" >&2; exit 2; }
shift
items="" fixture=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --items) items="${2:?}"; shift 2 ;;
    --fixture) fixture="${2:?}"; shift 2 ;;
    *) echo "unknown option: $1" >&2; exit 2 ;;
  esac
done
L="$(scripts/ensure_swift_runtime.sh)"
export RUSTFLAGS="${L#RUSTFLAGS=}" CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
scripts/build_apple_ai_helper.sh debug >/dev/null
built="$CARGO_TARGET_DIR/debug/juggler-apple-ai"
[[ -x "$built" ]] || { echo "the helper didn't build: $built" >&2; exit 1; }
# D-184: the sandbox refuses the ad-hoc helper from some build folders, so
# the run uses a copy in a fresh temporary folder.
helper_dir="$(mktemp -d -t bot-gate-helper)"
cp -p "$built" "$helper_dir/juggler-apple-ai"
helper="$helper_dir/juggler-apple-ai"
hello="$(: | "$helper" 2>/dev/null | head -1 || true)"
[[ "$hello" == *'"hello":true'* ]] || { echo "the helper didn't start: $helper" >&2; exit 1; }

dir="docs/qa/evidence/bot-gate"
mkdir -p "$dir"
report="$dir/bank-$version.txt"
cases="$dir/bank-$version-cases.jsonl"
# The full log stays on this Mac and is never committed (git-ignored; the
# repository is public): BOT_GATE_DEBUG_DIR puts it outside the repository.
debug_dir="${BOT_GATE_DEBUG_DIR:-$PWD/$dir/bank-$version}"
debug_log="$debug_dir/debug-log.jsonl"
mkdir -p "$debug_dir"
# The seeded data the run asks on, dumped from this build before it.
fixture_data="$debug_dir/fixture-data.json"
data_lines="$(CARGO_TARGET_DIR="$CARGO_TARGET_DIR" scripts/qa/fixture_dump.sh "$fixture_data")" \
  || { echo "the fixture data dump failed" >&2; exit 1; }
log="$(mktemp -t bot-gate-log)"
review="$(mktemp -t bot-gate-review)"
trap 'rm -f "$log" "$review"; rm -rf "$helper_dir"' EXIT
set +e
AIJ_APPLE_AI_HELPER="$helper" AIJ_BANK_SET=must,memory AIJ_BANK_ITEMS="$items" AIJ_BANK_PERSONA="$fixture" \
  AIJ_BANK_CASES="$PWD/$cases" AIJ_BANK_OUT="$review" AIJ_BANK_DEBUG_LOG="$debug_log" \
  scripts/heavy.sh cargo test --offline --locked -p juggler-app --lib -- \
  --ignored --nocapture --test-threads=1 --exact \
  features::bot::personas::harness::the_persona_bank_on_the_real_engine >"$log" 2>&1
status=$?
set -e
{
  echo "bot-gate $version"
  echo "commit $(git rev-parse HEAD)"
  echo "date $(date -u +%Y-%m-%dT%H:%MZ)"
  echo "mac $(sw_vers -productVersion) $(uname -m)"
  echo "asked: items ${items:-all} · fixtures ${fixture:-all}"
  echo "cases: $(grep -c '"bank":' "$cases" 2>/dev/null || echo 0) in $cases"
  # Its size and SHA-256 tie every committed verdict to the log it was
  # read from; its path stays out (it may be a home folder).
  if [[ -f "$debug_log" ]]; then
    echo "debug log: $(grep -c '"kind":"turn"' "$debug_log" || true) turns, $(wc -c <"$debug_log" | tr -d ' ') bytes, sha256 $(shasum -a 256 "$debug_log" | cut -d' ' -f1) (kept on this Mac, never committed)"
  else
    echo "debug log: none written"
  fi
  # Each fixture's seeded data, by its SHA-256 (the dump stays on this Mac).
  echo "$data_lines"
  if [[ $status -eq 0 ]] && grep -q 'test result: ok. 1 passed' "$log"; then
    echo "SCORING PENDING: scripts/qa/bot_gate.py blind $version, two blind runs, then merge $version"
  else
    echo "FAIL the run: $(grep -m1 -A6 -E 'panicked|error' "$log" | tr '\n' ' ' | cut -c1-400)"
  fi
} >"$report"
tail -2 "$report"
exit "$status"
