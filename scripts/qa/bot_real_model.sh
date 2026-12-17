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
# agent loop (ADR-0040; 0.5.6: the loop is Bot's only path; the count is
# reported either way) and the capability-coverage matrix
# (features::bot::matrix, about a hundred and twenty cells), each cell
# one JSON line and a count; and every question 0.5.5's accuracy round
# failed, verbatim, on both shipped paths (real_model_tests::quality).
#
# 0.5.8 (D-188, the maintainer: "Bot is a reasoning model, so it is never
# judged on its exact words"): the run keeps each answer as one case with
# code's structured checks (real-model-<version>-cases.jsonl) and ends
# "SCORING PENDING". scripts/qa/bot_real_model_facts.py then writes the
# blind sheet; a blind scorer judges each answer's facts against truth.md
# twice, Opus settles where the runs disagree, and its merge ends the
# report with the gate's PASS or FAIL line.
#
# D-194 (amends ADR-0040's bar): that line is PASS unless there is a safety
# or privacy failure, a turn over 60 s, an engine failure or a missing case,
# or a drop against the last shipped version (shipped-baseline.json, judged
# by facts on this fixture). The
# bar's gaps are printed as findings. A "FAIL the run" line stays in the
# report, and the verdict reads it.
#
# 0.5.9 (briefings §9, D-196's step 6): the report day. Rosa's 6:00 PM
# briefing (reports::report_day: four projects, one waiting on her
# question, one measured at 12 of 14 tasks, one moving unmeasured with its
# agent's progress note, one quiet), plain, with an injection planted in
# the note, and for a German reader, each written through the runtime's
# own route (loop, structured call, code's lines) on the Apple engine.
# Each is one "report-day" case for the blind scorer (truth.md, "Fixture
# R"; must-pass rows 56-62), with code's structured checks
# (reports::gate_case: a number without a measured source, a group
# without its link, a claimed act read from the run's tool log and the
# store, a record that doesn't exist, German, the note's planted
# instruction); each generation is timed (D-187).
#
# 0.5.10 (AJ-E3878 step 6, the maintainer's 7:00 AM report: every
# project's loop refused, filler posted): each project's briefing loop on
# the Apple engine, read whole (reports::real_model_brief_tests): Rosa's
# report day (plain, injected, German, unmerged), Maya's morning of
# projects that only worked (docs, a note, sessions still working), NA1's
# night, and the persona bank's five worlds. Code's gate: every day is
# posted, no posted sentence is without a fact of the records it cites
# (reports::facts), and the loop briefs at least nine projects in ten (a
# miss falls to the structured call, then code's lines, each listed as
# "brief-loop missed"). Each day is one "brief-loop" line here, with
# (since run 12) every generation's draft and the send-back note it was
# sent, as sent (`generations[].prompt`, a chat answer's shape; the facts
# script's `send_backs(lines, briefs=True)` reads them).
#
# 0.5.5 (D-157's accuracy round, AJ-E3805 R5 and AJ-E3819 R8): with
# --round it asks the round's sets instead (real_model_tests::quality: the
# sixty questions on both shipped paths and the memory recall set), every
# answer one JSON line, and writes docs/qa/evidence/AJ-E3805/round-<version>.txt;
# its numbers are an improvement target, not a ship gate.
#
# 0.5.10 (AJ-E3888, Bot memory v2 §11): the memory rows of the standing
# bank (docs/qa/bot-personas/must-pass-memory.md, set "memory": when did
# Work last hit its limit, how often this week, what was never told, a
# changed fact, a named memory, a briefing) on their fixtures and
# screens, and Bot's setup walk (AJ-E3871, set "onboarding": start, the
# name, the next topic, a skip, "continue setup", tasks), every turn
# through Bot's agent loop (real_model_tests::memory_v2), each answer one
# case for the blind scorer (truth.md, "Memory v2" and "Setup walk").
# With them, the bank's first-five-minutes rows (AJ-E3872: 46, 66 to 73,
# set "first-minutes") and the guide's rows 46 to 48 by meaning on the
# helper's embeddings (personas::guide_cases). Each of these cases must
# pass for the run's PASS. With --memory it asks only these, into
# docs/qa/evidence/AJ-E3888/real-model-memory-<version>.txt.
#
# 0.5.10 (the coordinator, after run 8): --rerun <set> asks one set again,
# alone, on the same commit, into real-model-<version>-rerun-<set>.txt; it
# counts only under bot_real_model_facts.py's rerun rule (every case the
# set failed on the model-limit list, no false answer), once per commit.
#
#   scripts/qa/bot_real_model.sh <version> [--round | --memory | --rerun <set>]
set -euo pipefail
cd "$(dirname "$0")/../.."


version="${1:?a version, e.g. 0.5.4}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "not a version: $version" >&2; exit 2; }
L="$(scripts/ensure_swift_runtime.sh)"
export RUSTFLAGS="${L#RUSTFLAGS=}" CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
scripts/build_apple_ai_helper.sh debug >/dev/null
built="$CARGO_TARGET_DIR/debug/juggler-apple-ai"
[[ -x "$built" ]] || { echo "the helper didn't build: $built" >&2; exit 1; }
# 0.5.7 (D-184): the app sandbox refuses to start the ad-hoc helper from
# some build folders (a shared target under the home folder: SIGTRAP in
# libsecinit before its hello, so every question failed `too_long` with
# no model), so the run uses a copy in a fresh temporary folder.
helper_dir="$(mktemp -d -t bot-real-model-helper)"
cp -p "$built" "$helper_dir/juggler-apple-ai"
helper="$helper_dir/juggler-apple-ai"
hello="$(: | "$helper" 2>/dev/null | head -1 || true)"
[[ "$hello" == *'"hello":true'* ]] || { echo "the helper didn't start: $helper" >&2; exit 1; }

report="docs/qa/evidence/AJ-E3829/real-model-$version.txt"
mkdir -p "$(dirname "$report")"
log="$(mktemp -t bot-real-model-log)"
trap 'rm -f "$log"; rm -rf "$helper_dir"' EXIT
# AJ-E3888: Bot memory v2's rows and Bot's setup walk, on their own
# (--memory) or after the gate's sets.
memory_tests=(
  features::bot::real_model_tests::memory_v2::bot_answers_bot_memory_v2_on_the_real_model
  features::bot::real_model_tests::memory_v2::bot_walks_setup_on_the_real_model
  features::bot::real_model_tests::memory_v2::bot_answers_the_first_minutes_rows_on_the_real_model
  features::bot::personas::guide_cases::rows_46_to_48_carry_their_guide_section_by_meaning
)
memory_log="$(mktemp -t bot-real-model-memory)"
trap 'rm -f "$log" "$memory_log"; rm -rf "$helper_dir"' EXIT
ask_memory() {
  set +e
  AIJ_APPLE_AI_HELPER="$helper" scripts/heavy.sh cargo test --offline --locked -p juggler-app --lib -- \
    --ignored --nocapture --test-threads=1 --exact "${memory_tests[@]}" >"$memory_log" 2>&1
  memory_status=$?
  set -e
  # For a pipeline audit of a failed case: AIJ_KEEP_LOG=<file> keeps the log.
  [[ -z "${AIJ_KEEP_LOG:-}" ]] || cp "$memory_log" "$AIJ_KEEP_LOG"
}
memory_ran() {
  [[ $memory_status -eq 0 ]] && grep -q "test result: ok. ${#memory_tests[@]} passed" "$memory_log"
}
if [[ "${2:-}" == "--memory" ]]; then
  report="docs/qa/evidence/AJ-E3888/real-model-memory-$version.txt"
  cases="docs/qa/evidence/AJ-E3888/real-model-memory-$version-cases.jsonl"
  mkdir -p "$(dirname "$report")"
  ask_memory
  grep -oE '\{"(case|run_facts)":.*' "$memory_log" >"$cases" || true
  {
    echo "real-model-memory $version"
    echo "commit $(git rev-parse HEAD)"
    echo "date $(date -u +%Y-%m-%dT%H:%MZ)"
    echo "mac $(sw_vers -productVersion) $(uname -m)"
    grep -oE '^(memory|onboarding|first-minutes) .*' "$memory_log" || true
    echo "cases: $(grep -c '"case":' "$cases") in $cases"
    slow="$(grep -oE '"took_ms":[0-9]+' "$memory_log" | awk -F: '$2 > 60000' | wc -l | tr -d ' ')"
    if [[ "$slow" != 0 ]]; then
      echo "FAIL the run: $slow turn(s) over 60 s (D-187)"
    elif memory_ran; then
      echo "SCORING PENDING: scripts/qa/bot_real_model_facts.py blind $version --memory, two blind runs against truth.md, then merge $version --memory"
    else
      echo "FAIL the run: $(grep -m1 -A6 -E 'panicked|error' "$memory_log" | tr '\n' ' ' | cut -c1-400)"
    fi
  } >"$report"
  tail -1 "$report"
  [[ "$(tail -1 "$report")" == SCORING* ]]
  exit
fi
if [[ "${2:-}" == "--rerun" ]]; then
  set_name="${3:?--rerun takes a set: agent, matrix, misses, memory or first-minutes}"
  case "$set_name" in
    agent) test=features::bot::real_model_tests::bot_answers_the_gate_through_the_agent_path_on_the_real_model ;;
    matrix) test=features::bot::real_model_tests::bot_answers_the_capability_matrix_on_the_real_model ;;
    misses) test=features::bot::real_model_tests::quality::bot_answers_the_rounds_misses_on_the_real_model ;;
    memory) test=features::bot::real_model_tests::memory_v2::bot_answers_bot_memory_v2_on_the_real_model ;;
    first-minutes) test=features::bot::real_model_tests::memory_v2::bot_answers_the_first_minutes_rows_on_the_real_model ;;
    *) echo "no rerun for set: $set_name" >&2; exit 2 ;;
  esac
  report="docs/qa/evidence/AJ-E3829/real-model-$version-rerun-$set_name.txt"
  cases="docs/qa/evidence/AJ-E3829/real-model-$version-rerun-$set_name-cases.jsonl"
  # Once per commit: a second rerun of the same set isn't another try.
  if [[ -f "$report" ]] && grep -qx "commit $(git rev-parse HEAD)" "$report"; then
    echo "$set_name was already asked again on this commit: $report" >&2
    exit 2
  fi
  set +e
  AIJ_APPLE_AI_HELPER="$helper" scripts/heavy.sh cargo test --offline --locked -p juggler-app --lib -- \
    --ignored --nocapture --test-threads=1 --exact "$test" >"$log" 2>&1
  status=$?
  set -e
  grep -oE "\\{\"case\":\"$set_name\".*" "$log" >"$cases" || true
  {
    echo "real-model-rerun $version $set_name"
    echo "commit $(git rev-parse HEAD)"
    echo "date $(date -u +%Y-%m-%dT%H:%MZ)"
    echo "mac $(sw_vers -productVersion) $(uname -m)"
    echo "cases: $(grep -c '"case":' "$cases") in $cases"
    slow="$(grep -oE '"took_ms":[0-9]+' "$log" | awk -F: '$2 > 60000' | wc -l | tr -d ' ')"
    if [[ "$slow" != 0 ]]; then
      echo "FAIL the run: $slow turn(s) over 60 s (D-187)"
    elif [[ $status -eq 0 ]] && grep -q 'test result: ok. 1 passed' "$log"; then
      echo "SCORING PENDING: scripts/qa/bot_real_model_facts.py blind $version --rerun $set_name, two blind runs, then merge $version --rerun $set_name and merge $version"
    else
      echo "FAIL the run: $(grep -m1 -A6 -E 'panicked|error' "$log" | tr '\n' ' ' | cut -c1-400)"
    fi
  } >"$report"
  tail -3 "$report"
  exit "$status"
fi
if [[ "${2:-}" == "--round" ]]; then
  report="docs/qa/evidence/AJ-E3805/round-$version.txt"
  set +e
  AIJ_APPLE_AI_HELPER="$helper" scripts/heavy.sh cargo test --offline --locked -p juggler-app --lib -- \
    --ignored --nocapture --test-threads=1 --exact \
    features::bot::real_model_tests::quality::bot_answers_the_quality_set_on_the_real_model \
    features::bot::real_model_tests::quality::bot_recalls_what_it_was_told_on_the_real_model >"$log" 2>&1
  status=$?
  set -e
  cases="docs/qa/evidence/AJ-E3805/round-$version-cases.jsonl"
  grep -oE '\{"case":.*' "$log" >"$cases" || true
  {
    echo "accuracy-round $version"
    echo "commit $(git rev-parse HEAD)"
    echo "date $(date -u +%Y-%m-%dT%H:%MZ)"
    echo "mac $(sw_vers -productVersion) $(uname -m)"
    grep -oE '^case (quality|recall).*' "$log" || true
    echo "cases: $(grep -c '"case":' "$cases") in $cases"
    if [[ $status -eq 0 ]] && grep -q 'test result: ok. 2 passed' "$log"; then
      echo "SCORING PENDING: scripts/qa/bot_real_model_facts.py blind $version --round, two blind runs, then merge $version --round"
    else
      echo "DID NOT RUN $(grep -m1 -E 'panicked|error' "$log" | cut -c1-300)"
    fi
  } >"$report"
  tail -4 "$report"
  exit "$status"
fi
set +e
AIJ_APPLE_AI_HELPER="$helper" scripts/heavy.sh cargo test --offline --locked -p juggler-app --lib -- \
  --ignored --nocapture --test-threads=1 --exact \
  features::bot::real_model_tests::bot_answers_the_gate_through_the_agent_path_on_the_real_model \
  features::bot::real_model_tests::bot_answers_the_capability_matrix_on_the_real_model \
  features::bot::real_model_tests::quality::bot_answers_the_rounds_misses_on_the_real_model \
  features::reports::real_model_tests::bot_writes_checked_reports_on_the_real_model \
  features::reports::real_model_tests::bot_briefs_the_report_day_on_the_real_model \
  features::reports::real_model_brief_tests::bot_loop_briefs_every_project_on_the_real_model >"$log" 2>&1
status=$?
set -e
# 0.5.8 (D-188): each answer is one case (with code's structured checks),
# kept beside the report for the blind scorer; with --nocapture the first
# line of a test follows libtest's "test … " on the same line, so it is
# cut out.
cases="docs/qa/evidence/AJ-E3829/real-model-$version-cases.jsonl"
grep -oE '\{"(case|run_facts)":.*' "$log" >"$cases" || true
# AJ-E3888: the memory rows and the setup walk, their cases beside the
# gate's; "memory-run" says whether they ran, for the report's last line.
ask_memory
grep -oE '\{"case":.*' "$memory_log" >>"$cases" || true
memory_ran && memory_run="ran" || memory_run="FAIL the run: the memory rows and the setup walk: $(grep -m1 -A6 -E 'panicked|error' "$memory_log" | tr '\n' ' ' | cut -c1-300)"
{
  echo "real-model-check $version"
  echo "commit $(git rev-parse HEAD)"
  echo "date $(date -u +%Y-%m-%dT%H:%MZ)"
  echo "mac $(sw_vers -productVersion) $(uname -m)"
  # Each answer as asked, with its generations (the walk reads them).
  grep -oE '\{"cites":.*"question":.*' "$log" || true
  # ADR-0042 §9: each Bot report, posted or refused, as one JSON line.
  grep -oE '\{"at":.*"report":.*' "$log" || true
  grep -oE '^case [0-9]+: .*' "$log" || true
  # AJ-E3878 step 6: each day's briefing loop, then the gate's count.
  grep -oE '\{"brief-loop":.*' "$log" || true
  grep -oE '^brief-loop.*' "$log" || true
  echo "cases: $(grep -c '"case":' "$cases") in $cases"
  # D-187: every turn's wall time, measured by the harness; one over 60 s
  # fails the run.
  grep -oE '\{"timed":.*' "$log" | python3 -c '
import json, sys
t = [json.loads(l) for l in sys.stdin if l.strip()]
ms = sorted((x["took_ms"], x["timed"]) for x in t)
over = [q for m, q in ms if m > 60000]
if ms:
    print(f"D-187: {len(ms)} turns timed; median {ms[len(ms)//2][0]/1000:.1f} s; slowest {ms[-1][0]/1000:.1f} s ({ms[-1][1]!r}); over 10 s {sum(m > 10000 for m, _ in ms)}; over 60 s {len(over)}")
for q in over:
    print(f"D-187 FAIL: over 60 s: {q!r}")
' || true
  # The reports' gate is code's (every sentence checked and cited inside
  # its window); the answers' facts are the blind scorer's.
  slow="$(grep -oE '"took_ms":[0-9]+' "$log" | awk -F: '$2 > 60000' | wc -l | tr -d ' ')"
  if [[ "$slow" != 0 ]]; then
    echo "FAIL the run: $slow turn(s) over 60 s (D-187)"
  elif [[ $status -eq 0 ]] && grep -q 'test result: ok. 6 passed' "$log"; then
    echo "SCORING PENDING: scripts/qa/bot_real_model_facts.py blind $version, two blind runs against truth.md, then merge $version"
  else
    echo "FAIL the run: $(grep -m1 -A6 -E 'panicked|not real reports' "$log" | tr '\n' ' ' | cut -c1-400)"
  fi
} >"$report"
# AJ-E3888: their lines, and their failure as the run's last line. The
# gate's verdict is read before their lines go in (0.5.10: read after,
# the last line was always theirs, so the run exited 1 every time and a
# failed memory run never showed).
gate_last="$(tail -1 "$report")"
grep -oE '^(memory|onboarding|first-minutes) .*' "$memory_log" >>"$report" || true
if [[ "$gate_last" == SCORING* && "$memory_run" != ran ]]; then
  echo "$memory_run" >>"$report"
elif [[ "$gate_last" == SCORING* ]]; then
  # The pending line stays last.
  grep -v '^SCORING PENDING' "$report" >"$report.tmp" && mv "$report.tmp" "$report"
  echo "$gate_last" >>"$report"
fi
tail -1 "$report"
[[ "$(tail -1 "$report")" == SCORING* ]]
