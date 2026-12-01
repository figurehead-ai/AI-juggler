#!/usr/bin/env bash
# AJ-E3835 R7 (ADR-0041 §11) — the AI broker on the real Apple model on
# the reference Mac (Apple Intelligence on): Bot asks ten questions while
# the feed writes lines for a burst of 50 turn ends and the digest picks
# its lines, all through the one broker; the feed's 50 posts ask at once
# and wait 6 s each as the app's do, a line written after its wait landing
# later (ADR-0041 §6, amended)
# (`features::ai::broker::real_model_tests`; made-up turns in a temporary
# data folder, nothing of the user's is read). The waits per lane (p50,
# p95, max), the generations, the one start and the CPU two minutes after
# go to docs/qa/evidence/AJ-E3829/broker-real-<version>.txt with the feed
# lines shown inside the wait, landed after it and when, whose last line is
# PASS or FAIL. Pass: a lane-1 question waits at most 3 s at p95, and no
# feed line is lost (each shown or refused).
#
#   scripts/qa/ai_broker_real.sh <version>
set -euo pipefail
cd "$(dirname "$0")/../.."

version="${1:?a version, e.g. 0.5.4}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "not a version: $version" >&2; exit 2; }
L="$(scripts/ensure_swift_runtime.sh)"
export RUSTFLAGS="${L#RUSTFLAGS=}" CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
scripts/build_apple_ai_helper.sh debug >/dev/null
helper="$CARGO_TARGET_DIR/debug/juggler-apple-ai"
[[ -x "$helper" ]] || { echo "the helper didn't build: $helper" >&2; exit 1; }

report="docs/qa/evidence/AJ-E3829/broker-real-$version.txt"
mkdir -p "$(dirname "$report")"
log="$(mktemp -t ai-broker-real-log)"
trap 'rm -f "$log"' EXIT
set +e
AIJ_APPLE_AI_HELPER="$helper" scripts/heavy.sh cargo test --offline --locked -p juggler-app --lib -- \
  --ignored --nocapture --test-threads=1 --exact \
  features::ai::broker::real_model_tests::questions_stay_quick_while_the_feed_and_the_digest_run >"$log" 2>&1
status=$?
set -e
{
  echo "ai-broker-real $version"
  echo "commit $(git rev-parse HEAD)"
  echo "date $(date -u +%Y-%m-%dT%H:%MZ)"
  echo "mac $(sw_vers -productVersion) $(uname -m)"
  grep -oE 'BROKER-REPORT .*' "$log" | sed 's/^BROKER-REPORT //' || true
  if [[ $status -eq 0 ]] && grep -q 'test result: ok. 1 passed' "$log"; then
    echo "PASS a question waited at most 3 s at p95 while the feed and the digest ran; no feed line lost; one start of the model; the helper let go after the burst"
  else
    echo "FAIL $(grep -m1 -E 'panicked|assertion' -A3 "$log" | tr '\n' ' ' | cut -c1-400)"
  fi
} >"$report"
tail -1 "$report"
[[ "$(tail -1 "$report")" == PASS* ]]
