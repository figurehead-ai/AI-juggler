#!/usr/bin/env bash
# AJ-E3829 — Bot's real-model check on the reference Mac (Apple
# Intelligence on): builds AI Juggler's Apple helper, asks Bot's fixed
# questions through its real routing on this Mac's Apple engine
# (`features::bot::real_model_tests`, fixture sessions and Accounts in a
# temporary data folder; nothing of the user's is read): the five first
# ones, and D-160's seven (the time, the day, this computer's memory and
# load, the Accounts out of usage, with the most room, and the weekly
# reset), and 0.5.5 J16/J21's counting questions (the maintainer's "How
# many accounts are there in total?" and "How many pools are there?",
# verbatim, then one per kind the kind registry counts:
# real_model_tests::COUNT_QUESTIONS), and keeps the answers for the
# walk to read (R2) in docs/qa/evidence/AJ-E3829/real-model-<version>.txt,
# whose last line is PASS or FAIL. scripts/release_scope.py requires a
# passing report for a release that changes Bot or the AI features (R3).
#
# Standing rule (the coordinator, 2026-12-03): every question the
# maintainer reports about Bot joins this gate verbatim, with its expected
# answer from the fixture, from now on.
#
# 0.5.5 (AJ-E3836, J22): the gate's three sets asked again through the
# agent loop (bot_agent turns on by default only when they all pass;
# the count is reported either way) and the capability-coverage matrix
# (features::bot::matrix, about a hundred and twenty cells), each cell
# one JSON line and a count.
#
#   scripts/qa/bot_real_model.sh <version>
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

report="docs/qa/evidence/AJ-E3829/real-model-$version.txt"
mkdir -p "$(dirname "$report")"
log="$(mktemp -t bot-real-model-log)"
trap 'rm -f "$log"' EXIT
set +e
AIJ_APPLE_AI_HELPER="$helper" scripts/heavy.sh cargo test --offline --locked -p juggler-app --lib -- \
  --ignored --nocapture --test-threads=1 --exact \
  features::bot::real_model_tests::bot_answers_real_questions_through_the_real_model \
  features::bot::real_model_tests::bot_answers_now_this_computer_and_usage_on_the_real_model \
  features::bot::real_model_tests::bot_counts_every_kind_on_the_real_model \
  features::reports::real_model_tests::bot_writes_checked_reports_on_the_real_model \
  features::bot::real_model_tests::bot_answers_the_gate_through_the_loop_on_the_real_model \
  features::bot::real_model_tests::bot_answers_the_capability_matrix_on_the_real_model >"$log" 2>&1
status=$?
set -e
{
  echo "real-model-check $version"
  echo "commit $(git rev-parse HEAD)"
  echo "date $(date -u +%Y-%m-%dT%H:%MZ)"
  echo "mac $(sw_vers -productVersion) $(uname -m)"
  # Each answer is one JSON line; with --nocapture the first of a test
  # follows libtest's "test … " on the same line, so it is cut out.
  grep -oE '\{"cites":.*"question":.*' "$log" || true
  # ADR-0042 §9: each Bot report, posted or refused, as one JSON line.
  grep -oE '\{"at":.*"report":.*' "$log" || true
  grep -oE '^case [0-9]+: .*' "$log" || true
  # ADR-0040 §11: the same sets through the agent loop (counted, the
  # loop's default decided on it), and 0.5.5 J22's capability matrix.
  grep -oE '^loop-fail: .*' "$log" || true
  grep -oE '\{"cell":.*' "$log" || true
  grep -oE '^case (loop|matrix): .*' "$log" || true
  if [[ $status -eq 0 ]] && grep -q 'test result: ok. 6 passed' "$log"; then
    echo "PASS twenty-six real answers from the model (3+5, the model's name, the sessions and what needs you cited, a plain reply to nonsense; the time, the day, this computer's memory and load from the facts; out of usage, the most room and the weekly reset from the Account rows, cited; fourteen counts, each kind's number as code counted it; Bot reports for a day of the synthetic fleet, single-shot: every shown sentence checked and cited inside its window, most posted; only web-app, none before 9 and failures first followed; the three-week log derived exactly and the cared-about project first in 9 of 10)"
  else
    echo "FAIL $(grep -m1 -A6 'not real answers' "$log" | tr '\n' ' ' | cut -c1-400)"
  fi
} >"$report"
tail -1 "$report"
[[ "$(tail -1 "$report")" == PASS* ]]
