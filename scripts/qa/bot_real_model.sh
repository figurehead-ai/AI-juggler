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
# 0.5.5 (D-157's accuracy round, AJ-E3805 R5 and AJ-E3819 R8): with
# --round it asks the round's sets instead (real_model_tests::quality: the
# sixty questions on both shipped paths and the memory recall set), every
# answer one JSON line, and writes docs/qa/evidence/AJ-E3805/round-<version>.txt;
# its numbers are an improvement target, not a ship gate.
#
#   scripts/qa/bot_real_model.sh <version> [--round]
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
if [[ "${2:-}" == "--round" ]]; then
  report="docs/qa/evidence/AJ-E3805/round-$version.txt"
  set +e
  AIJ_APPLE_AI_HELPER="$helper" scripts/heavy.sh cargo test --offline --locked -p juggler-app --lib -- \
    --ignored --nocapture --test-threads=1 --exact \
    features::bot::real_model_tests::quality::bot_answers_the_quality_set_on_the_real_model \
    features::bot::real_model_tests::quality::bot_recalls_what_it_was_told_on_the_real_model >"$log" 2>&1
  status=$?
  set -e
  {
    echo "accuracy-round $version"
    echo "commit $(git rev-parse HEAD)"
    echo "date $(date -u +%Y-%m-%dT%H:%MZ)"
    echo "mac $(sw_vers -productVersion) $(uname -m)"
    grep -oE '\{"[a-z_]+":.*"quality":.*' "$log" || true
    grep -oE '\{"[a-z_]+":.*"recall":.*' "$log" || true
    grep -oE '^case (quality|recall).*' "$log" || true
    if [[ $status -eq 0 ]] && grep -q 'test result: ok. 2 passed' "$log"; then echo "RAN both sets"; else echo "DID NOT RUN $(grep -m1 -E 'panicked|error' "$log" | cut -c1-300)"; fi
  } >"$report"
  tail -4 "$report"
  exit "$status"
fi
set +e
AIJ_APPLE_AI_HELPER="$helper" scripts/heavy.sh cargo test --offline --locked -p juggler-app --lib -- \
  --ignored --nocapture --test-threads=1 --exact \
  features::bot::real_model_tests::bot_answers_real_questions_through_the_real_model \
  features::bot::real_model_tests::bot_answers_now_this_computer_and_usage_on_the_real_model \
  features::bot::real_model_tests::bot_counts_every_kind_on_the_real_model \
  features::reports::real_model_tests::bot_writes_checked_reports_on_the_real_model \
  features::bot::real_model_tests::bot_answers_the_gate_through_the_agent_path_on_the_real_model \
  features::bot::real_model_tests::bot_answers_the_capability_matrix_on_the_real_model \
  features::bot::real_model_tests::quality::bot_answers_the_rounds_misses_on_the_real_model >"$log" 2>&1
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
  grep -oE '^agent-fail: .*' "$log" || true
  grep -oE '\{"cell":.*' "$log" || true
  grep -oE '^case (agent|matrix): .*' "$log" || true
  # The loop's bar (ADR-0040): every one of the 26 through the loop, the matrix at 95 %, no kind and no
  # question type under 90 % (the research's bar), the five questions the
  # coordinator named passing, and no wrong-kind answer or failed
  # maintainer question in it (each fails outright). Its per-kind and
  # per-type table follows the line.
  agent="$(python3 -I - "$log" <<'PY'
import json, re, sys
text = open(sys.argv[1], encoding="utf-8", errors="replace").read()
agent = re.search(r"^case agent: (\d+) of (\d+)", text, re.M)
cells = [json.loads(m) for m in re.findall(r'^.*?(\{"cell":.*\})\s*$', text, re.M)]
passed = sum(c["verdict"] == "pass" for c in cells)
strays = [c["matrix"] for c in cells if c["strays"]]
reported = [c["matrix"] for c in cells if c["type"] == "reported" and c["verdict"] != "pass"]
named = ["When did my last task change?", "When did my last pool change?",
         "Find the task called web.", "Find the pool called web.", "Is any process stuck right now?"]
missed = [q for q in named if not any(c["matrix"] == q and c["verdict"] == "pass" for c in cells)]
def table(key):
    out = {}
    for c in cells:
        n, p = out.get(c[key], (0, 0))
        out[c[key]] = (n + 1, p + (c["verdict"] == "pass"))
    return out
kinds, types = table("cell"), table("type")
low = [f"{k} {p}/{n}" for t in (kinds, types) for k, (n, p) in t.items() if p * 100 < 90 * n]
ok = (bool(agent) and agent[1] == agent[2] and cells and passed * 100 >= 95 * len(cells)
      and not strays and not reported and not missed and not low)
print(("ok" if ok else "short") + f" agent {agent[1] if agent else 0} of {agent[2] if agent else 0}; matrix {passed} of {len(cells)}; wrong-kind {len(strays)}; reported failed {len(reported)}; named missed {len(missed)}; under 90 % {len(low)}" + (f" ({', '.join(missed + low)})" if missed or low else ""))
for label, t in (("kind", kinds), ("type", types)):
    for k, (n, p) in sorted(t.items()):
        print(f"matrix-{label} {k}: {p} of {n} ({p * 100 // n} %)")
PY
)"
  # The loop's gate follows this line.
  echo "agent-path: $(head -1 <<<"$agent")"
  tail -n +2 <<<"$agent"
  if [[ $status -eq 0 ]] && grep -q 'test result: ok. 7 passed' "$log" && [[ "$agent" == ok* ]]; then
    echo "PASS twenty-six real answers from the model (3+5, the model's name, the sessions and what needs you cited, a plain reply to nonsense; the time, the day, this computer's memory and load from the facts; out of usage, the most room and the weekly reset from the Account rows, cited; fourteen counts, each kind's number as code counted it; Bot reports for a day of the synthetic fleet, single-shot: every shown sentence checked and cited inside its window, most posted; only web-app, none before 9 and failures first followed; the three-week log derived exactly and the cared-about project first in 9 of 10; the 0.5.5 round's sixteen failed questions on both paths and its two recall questions)"
  else
    echo "FAIL $(head -1 <<<"$agent") $(grep -m1 -A6 'not real answers' "$log" | tr '\n' ' ' | cut -c1-400)"
  fi
} >"$report"
tail -1 "$report"
[[ "$(tail -1 "$report")" == PASS* ]]
