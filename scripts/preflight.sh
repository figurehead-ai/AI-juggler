#!/usr/bin/env bash
# The local check of the commit about to be pushed (ADR-0025). GitHub
# runs every gate on every pull request, split across its free runners;
# this catches what would fail there, quickly and with little load on a
# Mac other projects share.
#
# - It checks a snapshot of HEAD (a detached worktree under the system
#   temp folder, removed afterwards): edit the tree while it runs, and the
#   result still belongs to the commit. Uncommitted changes aren't in it.
# - One at a time (a lock), at low priority (`nice`), with a small fixed
#   number of build jobs and test threads (AIJ_PREFLIGHT_JOBS, default 4).
# - Its build folder: AIJ_PREFLIGHT_TARGET, else the CARGO_TARGET_DIR it
#   inherits (the shared target), and only when neither is set a folder of
#   its own, target/preflight-build in the main checkout. Every mode builds
#   in the shared target when one is set (2026-11-11: the own folder grew
#   to 65 GB; 2026-11-14: 59 GB with the disk at 11 GB free). It still
#   builds the snapshot: the
#   snapshot's crates sit beside the checkout's under their own path
#   hashes and the third-party ones are shared; only the top-level
#   binaries in that folder are the snapshot's afterwards (same commit).
# - Fast mode (the default):
#   1. the release notes this branch changed, as the nightly checks them;
#   2. the static checks (`just verify-static`: lints, fmt, clippy ×3,
#      rustdoc, cargo-deny). A failure here stops the run;
#   3. the tests of the packages the change can affect
#      (scripts/affected_crates.py against the base: all of them when the
#      build as a whole changed), the dev-bridge tests when the app is one,
#      and no fixture left running;
#   4. vitest and the UI build.
#   Every step of 3–4 runs, failed or not. No visual or a11y container
#   runs here: CI runs them.
# - `--light` (2026-11-11: CI is the heavy gate, and builds the release
#   candidate, rc-dev-app): the static checks (`just verify-static`), the
#   tests of only the packages the change touches itself
#   (`cargo nextest run -p ...`, no dependents, no doctests; none when the
#   build as a whole changed), vitest only for the UI files it changed
#   (`vitest related`), then the UI's lint, tsc and the debt baseline. No
#   UI build. Its base, unless --base names one, is the branch's upstream
#   (what the push adds), else origin/main.
# - `--full`: the old whole-of-CI run on this Mac: `just verify` (every
#   test), vitest, the UI build, the world model's exact budgets
#   (`just gyrus-budgets`, ADR-0038 §3: CI gates them at a runner factor),
#   and the visual and a11y gates when ui/ changed against the base.
# - `--linux` (any mode) adds CI's three clippy variants on Linux, in a
#   container (scripts/linux_clippy.sh, also `just linux-clippy`). Off by
#   default: Linux checks are advisory until Linux's first release (D-52;
#   every release so far is Mac-only), and the macOS clippy in the static
#   checks still gates.
# - `--static` (2026-12-14, the maintainer: a push to a branch saves work;
#   the gate is the merge to main): the release notes, the static checks
#   (`just verify-static`), the UI's lint, tsc and the dead- and
#   copied-code check, and (every mode) actionlint and zizmor when .github/ changed and
#   the remote configuration's dry run when config/remote/ changed. No
#   build of the tests, no tests: minutes. scripts/hooks/pre-push
#   runs it itself on a commit pushed to any branch but main that no
#   preflight passed yet.
# - `--commit SHA` checks that commit instead of HEAD (the hook's push).
# - The log folder (target/preflight/<sha>/) gets one log per step and
#   summary.txt. On success the commit is stamped with its mode
#   ($(git rev-parse --git-common-dir)/aij-preflight/<sha>, `mode=…`):
#   scripts/hooks/pre-push lets a commit through to main only with
#   `mode=full`, and to any other branch with any mode;
#   scripts/merge_pr.sh (`just merge`) merges a pull request whose head
#   has any mode's stamp (every mode runs the static checks) and passed
#   GitHub's CI (D-199: the full preflight is opt-in).
#
# Usage: scripts/preflight.sh [--base REF] [--commit SHA] [--static | --light | --full] [--linux]   (default base: origin/main)
set -uo pipefail
# It runs from a private copy of itself: bash reads a script as it goes,
# and another session's commit to this file mid-run (2026-11-11) made a
# 20-minute run die on a syntax error at its UI steps.
if [ -z "${AIJ_PREFLIGHT_ROOT:-}" ]; then
  self="$(mktemp "${TMPDIR:-/tmp}/aij-preflight-sh.XXXXXX")" || exit 2
  cp "$0" "$self" || exit 2
  AIJ_PREFLIGHT_ROOT="$(cd "$(dirname "$0")/.." && pwd)" exec bash "$self" "$@"
fi
case "$0" in */aij-preflight-sh.*) rm -f -- "$0" ;; esac # the open copy reads on
ROOT="$AIJ_PREFLIGHT_ROOT"
unset AIJ_PREFLIGHT_ROOT
cd "$ROOT" || exit 2
# Free disk first: warn under 40 GB, refuse under 20 (scripts/disk_guard.py,
# the one rule every heavy entry point runs).
python3 "$ROOT/scripts/disk_guard.py" "preflight" || exit 2
BASE=""
MODE=fast
COMMIT=HEAD
LINUX=false
while [ $# -gt 0 ]; do
  case "$1" in
    --base) BASE="$2"; shift 2 ;;
    --commit) COMMIT="$2"; shift 2 ;;
    --full) MODE=full; shift ;;
    --light) MODE=light; shift ;;
    --static) MODE=static; shift ;;
    --linux) LINUX=true; shift ;;
    *) echo "preflight: unknown argument $1" >&2; exit 2 ;;
  esac
done
if [ -z "$BASE" ]; then
  BASE=origin/main
  # Light: what the push adds, against the branch's upstream.
  if [ "$MODE" = light ] && upstream="$(git rev-parse -q --abbrev-ref --symbolic-full-name '@{upstream}' 2>/dev/null)"; then
    BASE="$upstream"
  fi
fi

SHA=$(git rev-parse --verify -q "$COMMIT^{commit}") || { echo "preflight: $COMMIT is no commit" >&2; exit 2; }
COMMON="$(cd "$(git rev-parse --git-common-dir)" && pwd)"
MAIN_CHECKOUT="$(dirname "$COMMON")"
STAMPS="$COMMON/aij-preflight"
LOGS="$ROOT/target/preflight/${SHA:0:12}"
mkdir -p "$STAMPS" "$LOGS"
rm -f "$LOGS"/*.log "$LOGS/summary.txt"
SUMMARY="$LOGS/summary.txt"
JOBS="${AIJ_PREFLIGHT_JOBS:-4}"
NICE=(nice -n "${AIJ_PREFLIGHT_NICE:-10}")

# Free disk first: one rule for every heavy entry point (scripts/disk_guard.py,
# 0.4.9): a warning under 40 GB, no build under 20 GB, with what to run.
python3 "$ROOT/scripts/disk_guard.py" "preflight" || exit 2

# One preflight at a time on this repository: two at once fail each
# other's timing tests (6a0b1d5, 2026-11-01).
LOCK="$STAMPS/lock"
if ! mkdir "$LOCK" 2>/dev/null; then
  other="$(cat "$LOCK/pid" 2>/dev/null || true)"
  if [ -n "$other" ] && kill -0 "$other" 2>/dev/null; then
    echo "preflight: another preflight (pid $other) is running; one at a time." >&2
    exit 2
  fi
  rm -rf "$LOCK"
  mkdir "$LOCK" || { echo "preflight: can't take $LOCK" >&2; exit 2; }
fi
echo $$ > "$LOCK/pid"

TMP="${TMPDIR:-/tmp}"
SNAP="${TMP%/}/aij-preflight-$(printf '%s' "$COMMON" | shasum | cut -c1-10)"
remove_snapshot() {
  git -C "$ROOT" worktree remove --force "$SNAP" >/dev/null 2>&1 || rm -rf "$SNAP"
  git -C "$ROOT" worktree prune
}
# shellcheck disable=SC2329 # the EXIT trap calls it
cleanup() { remove_snapshot; rm -rf "$LOCK"; }
trap cleanup EXIT
trap 'exit 130' INT TERM
[ -e "$SNAP" ] && remove_snapshot
git fetch -q origin 2>/dev/null || true
if ! git worktree add -q --detach "$SNAP" "$SHA"; then
  echo "preflight: couldn't make the snapshot at $SNAP" >&2
  exit 2
fi
export CARGO_TARGET_DIR="${AIJ_PREFLIGHT_TARGET:-${CARGO_TARGET_DIR:-$MAIN_CHECKOUT/target/preflight-build}}"
export CARGO_BUILD_JOBS="$JOBS" NEXTEST_TEST_THREADS="$JOBS"
cd "$SNAP" || exit 2

echo "preflight ($MODE): $(git -C "$ROOT" branch --show-current) at ${SHA:0:12}, against $BASE; logs in $LOGS"
if [ -n "$(git -C "$ROOT" status --porcelain)" ]; then
  echo "  (uncommitted changes in your checkout are not part of it: it checks ${SHA:0:12})"
fi
printf 'preflight %s of %s against %s, %s\n' "$MODE" "$SHA" "$BASE" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$SUMMARY"

started=$SECONDS
failed=()
step() {
  local name="$1"; shift
  local log
  log="$LOGS/$(printf '%s' "$name" | tr -c 'A-Za-z0-9.-' '_').log"
  local t0=$SECONDS
  printf '  %-44s' "$name"
  if "${NICE[@]}" "$@" >"$log" 2>&1; then
    printf 'ok    (%ss)\n' $((SECONDS - t0))
    printf '%-44s ok    %5ss\n' "$name" $((SECONDS - t0)) >> "$SUMMARY"
    return 0
  fi
  printf 'FAIL  (%ss)  %s\n' $((SECONDS - t0)) "$log"
  printf '%-44s FAIL  %5ss  %s\n' "$name" $((SECONDS - t0)) "$log" >> "$SUMMARY"
  failed+=("$name")
  return 1
}
skip() {
  printf '  %-44s%s\n' "$1" "skipped: $2"
  printf '%-44s skip         %s\n' "$1" "$2" >> "$SUMMARY"
}
finish() {
  local total=$((SECONDS - started))
  if [ ${#failed[@]} -gt 0 ]; then
    printf 'result: %s failed (%s) in %ss\n' "${#failed[@]}" "${failed[*]}" "$total" >> "$SUMMARY"
    echo "preflight: ${#failed[@]} failed in ${total}s: ${failed[*]} (summary: $SUMMARY)"
    exit 1
  fi
  printf 'result: passed in %ss\n' "$total" >> "$SUMMARY"
  printf '%s %s mode=%s tests=%s ui=%s base=%s\n' "$SHA" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$MODE" "$TESTS" "$UI" "$BASE" > "$STAMPS/$SHA"
  if [ "$MODE" = full ]; then
    echo "preflight: all passed in ${total}s; ${SHA:0:12} may be pushed and merged (\`just merge PR\` once its pull request's CI passed)."
  else
    echo "preflight: all passed in ${total}s ($MODE); ${SHA:0:12} may be pushed to any branch but main, and merged once its pull request's CI passed (\`just merge PR\`)."
  fi
  exit 0
}

# CI's rule for the visual and a11y jobs (--full only). No `| grep -q`:
# under pipefail grep's early exit cut git off mid-write.
UI=false
if ! git rev-parse -q --verify "$BASE" >/dev/null \
  || [ -n "$(git diff --name-only "$BASE" HEAD -- ui scripts/a11y_gate.sh scripts/axe_summary.py .github/workflows/ci.yml)" ]; then
  UI=true
fi

step "release notes (as the nightly checks)" ./scripts/release_notes_changed.sh "$BASE"
# When the change touches the roadmap or the tasks, say what of the next
# version's roadmap scope is still open (report only; the promotions fail
# on it, D-99, D-155). The next version is the one the next Nightly cuts
# from main (D-199).
if [ -n "$(git diff --name-only "$BASE" HEAD -- docs/plan/ROADMAP.md docs/tasks 2>/dev/null)" ]; then
  NEXT="$(git tag -l 'v*' | python3 scripts/release_version.py next 2>/dev/null || true)"
  [ -n "$NEXT" ] && python3 scripts/release_scope.py report "$NEXT" | head -1 | sed 's/^/  /'
fi
# verify-static fails where ui/node_modules is missing (this snapshot)
# unless told the UI typecheck and the dead- and copied-code check run
# later: every mode runs both below, after its UI install (`pnpm build`
# or `ui: tsc`, and "ui: dead and copied code"), and a failed install
# fails the run.
if ! step "static (just verify-static)" env AIJ_UI_CHECKS_LATER=1 just verify-static; then
  TESTS=none
  echo "  the static checks failed: stopping before the tests (fix them first; the log names each)."
  finish
fi
# What a push to a branch can't leave to CI any more (2026-12-14: no
# workflow runs on a pull request): the workflows and the remote
# configuration, checked here when they changed against the base.
changed_here() { ! git rev-parse -q --verify "$BASE" >/dev/null || [ -n "$(git diff --name-only "$BASE" HEAD -- "$@")" ]; }
if changed_here .github; then
  # The $/ self-repository uses are deliberate (541fe423e); actionlint
  # doesn't know them.
  if command -v actionlint >/dev/null; then
    step "workflows: actionlint" actionlint -ignore 'ref is missing' -ignore 'is not following the format'
  else
    skip "workflows: actionlint" "not installed on this Mac"
  fi
  if command -v zizmor >/dev/null; then
    step "workflows: zizmor" zizmor --offline .github/
  else
    skip "workflows: zizmor" "not installed on this Mac; supply-chain.yml runs it on main"
  fi
fi
if changed_here config/remote crates/juggler-remote-config scripts/remote_config_released.sh scripts/remote_config_dry_run.sh .github/workflows/remote-config-check.yml; then
  step "remote configuration: dry run (last 3 releases)" ./scripts/remote_config_dry_run.sh
fi
if [ "$MODE" = static ]; then
  # verify-static skips the copied-code check where ui/node_modules is
  # missing, as in this snapshot: it runs here, after the install.
  TESTS=none
  if step "ui: install" bash -c 'cd ui && pnpm install --frozen-lockfile --prefer-offline'; then
    step "ui: lint" bash -c "cd ui && pnpm lint"
    step "ui: tsc" bash -c "cd ui && pnpm exec tsc -b --noEmit"
    step "ui: dead and copied code" python3 scripts/debt_baseline.py
  fi
  skip "tests, UI build, visual, a11y" "GitHub's CI on the pull request runs them before the merge (D-199); --full runs them here"
  finish
fi

# Anything a test starts and leaves running from here on is a leak
# (scripts/leaked_fixtures.sh: an AI Juggler a test launched included).
AIJ_TESTS_STARTED=$(date +%s)
export AIJ_TESTS_STARTED
if [ "$MODE" = full ]; then
  TESTS=all
  step "tests (just verify-tests)" just verify-tests
elif [ "$MODE" = light ]; then
  touched="$(python3 scripts/affected_crates.py --direct "$BASE" HEAD)" || touched=ALL
  if [ "$touched" = ALL ]; then
    TESTS=none
    skip "Rust tests" "the build as a whole changed against $BASE: CI runs every test"
  elif [ -z "$touched" ]; then
    TESTS=none
    skip "Rust tests" "no package changed against $BASE"
  else
    # shellcheck disable=SC2086 # one package per word
    set -- $touched
    TESTS="$(echo "$touched" | tr '\n' ',' | sed 's/,$//')"
    packages=()
    for name in "$@"; do packages+=(-p "$name"); done
    # juggler-app's tests run juggler-adapters' fake harnesses (binaries),
    # which cargo builds only when that package is tested itself: with
    # juggler-app alone changed, 190 of its tests found no fake-harness.
    case " $* " in
      *" juggler-app "*) step "test helpers (the fake harnesses)" cargo build -q -p juggler-adapters --bins ;;
    esac
    step "tests (the $# changed packages)" cargo nextest run --no-fail-fast "${packages[@]}"
    step "no fixture or app left running" ./scripts/leaked_fixtures.sh
  fi
else
  affected="$(python3 scripts/affected_crates.py "$BASE" HEAD)" || affected=ALL
  if [ "$affected" = ALL ]; then
    TESTS=all
    step "tests (all: the build changed)" just verify-tests
  elif [ -z "$affected" ]; then
    TESTS=none
    skip "Rust tests" "no package's tests can change against $BASE"
  else
    # shellcheck disable=SC2086 # one package per word
    set -- $affected
    TESTS="$(echo "$affected" | tr '\n' ',' | sed 's/,$//')"
    step "tests ($# of the packages)" just test-packages "$@"
    if printf '%s\n' "$affected" | grep -qx juggler-app; then
      step "dev-bridge tests" just dev-bridge-tests
      step "dev-bridge never ships (quick)" ./scripts/dev_bridge_check.sh --quick
      step "floor-harness never ships" ./scripts/floor_harness_check.sh
    fi
    step "no fixture or app left running" ./scripts/leaked_fixtures.sh
  fi
fi

if [ "$MODE" = light ]; then
  # The UI's sources and tests this change touched (still in the tree).
  changed_ui=()
  while IFS= read -r path; do
    [ -f "$path" ] && changed_ui+=("${path#ui/}")
  done < <(git diff --name-only "$(git merge-base "$BASE" HEAD 2>/dev/null || echo "$BASE")" HEAD -- 'ui/src/*.ts' 'ui/src/*.tsx')
  if step "ui: install" bash -c 'cd ui && pnpm install --frozen-lockfile --prefer-offline'; then
    if [ ${#changed_ui[@]} -gt 0 ]; then
      # shellcheck disable=SC2016 # expanded by the inner shell
      step "ui: vitest (${#changed_ui[@]} changed files)" bash -c 'cd ui && pnpm exec vitest related --run --passWithNoTests --maxWorkers="$0" "$@"' "$JOBS" "${changed_ui[@]}"
    else
      skip "ui: vitest" "no UI source changed against $BASE"
    fi
    step "ui: lint" bash -c "cd ui && pnpm lint"
    step "ui: tsc" bash -c "cd ui && pnpm exec tsc -b --noEmit"
    step "ui: dead and copied code" python3 scripts/debt_baseline.py
  fi
elif step "ui: install" bash -c 'cd ui && pnpm install --frozen-lockfile --prefer-offline'; then
  step "ui: vitest" bash -c "cd ui && pnpm exec vitest run --maxWorkers=$JOBS"
  step "ui: lint" bash -c "cd ui && pnpm lint"
  step "ui: dead and copied code" python3 scripts/debt_baseline.py
  step "ui: build" bash -c 'cd ui && pnpm build'
fi

if [ "$MODE" = full ]; then
  # ADR-0038 §3: the world model's exact budgets, here on the reference Mac
  # (CI gates them at a runner factor): every release checks them.
  step "the world model's budgets (just gyrus-budgets)" just gyrus-budgets
  if [ "$UI" = true ]; then
    step "visual gate (pinned container)" ./scripts/visual_gate.sh --reporter=line
    # In the pinned container, as CI runs it (2026-12-16: the Mac lacked
    # Playwright 1.65.1's browser build and every test failed at launch).
    step "a11y gate (pinned container)" ./scripts/a11y_gate_container.sh --fully-parallel
  else
    skip "visual and a11y gates" "no UI change against $BASE (as CI decides)"
  fi
else
  skip "visual, a11y" "CI runs them on GitHub (--full runs them here)"
  [ "$MODE" = light ] && skip "UI build, dependents' tests, doctests, release app" "CI runs them (rc-dev-app builds the release candidate)"
fi
if [ "$LINUX" = true ]; then
  step "Linux clippy (3 variants)" ./scripts/linux_clippy.sh
else
  skip "Linux clippy" "advisory until Linux's first release (D-52): --linux or \`just linux-clippy\` runs it"
fi
finish
