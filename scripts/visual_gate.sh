#!/usr/bin/env bash
# AJ-E803: runs the visual regression gate in the pinned Playwright
# container — the same image CI uses — so baselines and comparisons
# share one renderer. `--update` re-renders the baselines (each change
# needs a per-screen note in the PR: scripts/check_baseline_notes.py;
# every baseline is re-rendered, so a change under the comparison
# threshold still lands in the baseline);
# `--selftest` seeds a 2 px button shift that must fail.
# Anything else goes to Playwright as is, to run a part of the gate:
# `--update tests/visual/regression.spec.ts -g "rail with pins"`.
# `--full-sweep [--base REF] …` is the other mode (D-21): the whole
# gallery, base against head, no baselines — scripts/visual_sweep.sh.
set -euo pipefail
if [ "${1:-}" = --full-sweep ]; then shift; exec "$(dirname "$0")/visual_sweep.sh" "$@"; fi
cd "$(dirname "$0")/../ui"
# Pinned by digest: a tag can be re-published (2026-11-01: with a Node
# that had no corepack, and CI broke while this Mac's cached image
# worked). 0.5.9: 1.65.1, pulled once with the maintainer's yes (AJ-E824);
# its Node 26 has no corepack at all, so pnpm comes from
# scripts/ci/container_pnpm.sh. 2026-12-20: 1.66.0 with @playwright/test
# 1.66.0 (Dependabot #295; the image carries that version's browser).
IMAGE="mcr.microsoft.com/playwright:v1.66.0-noble@sha256:34fd38488e4367bb217f88795119f8f07eb2822ee8684d7f24d3430945319bbe"
# Playwright's arguments reach the container as positional parameters,
# byte for byte: re-quoting them into the `bash -lc` string once garbled a
# filter with "—" in it, which then matched nothing (0.5.8).
ARGS=()
ENV_SELFTEST=0
for arg in "$@"; do
  case "$arg" in
    --update) ARGS+=(--update-snapshots=all) ;;
    --selftest) ENV_SELFTEST=1 ;;
    *) ARGS+=("$arg") ;;
  esac
done
# Free disk first (2026-11-21: parallel sessions drove it to 180 MB).
python3 ../scripts/disk_guard.py "the visual gate" || exit 1
# 0.5.4 H28: a whole run (no filter) checks the baselines it compared
# against the gate's record, `__baselines__/compared.txt`; a whole
# `--update` retakes the record (scripts/visual_specs_check.py fails on a
# baseline it doesn't list). A part of the gate leaves the record alone.
RECORD=""
case "$*" in
  "") RECORD=check ;;
  --update) RECORD=write ;;
esac
# pnpm itself is kept in the aij-visual-corepack volume: fetched once (the
# maintainer's yes, 2026-11-20), then every run is offline (read-only); `--offline` makes
# a missing package fail loudly rather than download it (no downloads
# without the maintainer's yes).
# 0.5.8: a run that compared nothing fails and says so ("the filter
# matched nothing"): a gate that ran no test must never read as a pass
# (scripts/visual_gate_matched.py, its selftest in verify-static).
START=$(date +%s)
LOG=$(mktemp "${TMPDIR:-/tmp}/aij-visual-gate.XXXXXX")
# One of our containers at a time; this one is removed when the script
# ends or is stopped (2026-12-15: see scripts/docker_quiet.sh). At most 4
# of Docker's VM CPUs, so its daemon always has headroom (2026-12-16).
../scripts/docker_quiet.sh
NAME="aij-visual-gate-$$"
bounded() { if command -v timeout >/dev/null 2>&1; then timeout 30 "$@"; else "$@"; fi; }
trap 'rm -f "$LOG"; bounded docker rm -f "$NAME" >/dev/null 2>&1 || true' EXIT
trap 'exit 143' TERM INT HUP
set +e
docker run --rm --name "$NAME" --label aij.step=visual-gate --cpus 4 --pull never --ipc=host --platform linux/amd64 \
  -v "$PWD":/work -w /work \
  -v aij-visual-node-modules-amd64:/work/node_modules \
  -v aij-visual-corepack-amd64:/corepack:ro -v "$(cd .. && pwd)/scripts/ci":/gate-ci:ro \
  -e CI=1 -e AIJ_VISUAL_SELFTEST="$ENV_SELFTEST" -e AIJ_GATE_LOCAL=1 \
  "$IMAGE" bash -lc '/gate-ci/container_pnpm.sh /work/package.json && pnpm install --frozen-lockfile --offline >/dev/null && pnpm exec playwright test -c playwright.regression.config.ts "$@"' gate ${ARGS[@]+"${ARGS[@]}"} 2>&1 | tee "$LOG"
RC=${PIPESTATUS[0]}
set -e
# AIJ_GATE_LOCAL=1 above (ui/tests/visual/gate-time.ts): emulated on a
# shared Mac, every time limit is 3x and a failed test is tried once more
# (0.5.10: a busy hour timed scans out at random). Any that passed only on
# that retry are named here; failing twice still fails. CI runs Playwright
# itself, without the flag: its limits and no-retry rule stay.
case " $* " in
  *" --list "*) ;;
  *) python3 ../scripts/gate_flaky.py "visual gate" "$LOG" ;;
esac
case " $* " in
  *" --list "*) ;;
  *) python3 ../scripts/visual_gate_matched.py --log "$LOG" --report test-results/visual-gate.json --since "$((START - 5))" --what="$*" || exit 1 ;;
esac
[ "$RC" -eq 0 ] || exit "$RC"
case "$RECORD" in
  check) python3 ../scripts/visual_specs_check.py --report test-results/visual-gate.json ;;
  write) python3 ../scripts/visual_specs_check.py --report test-results/visual-gate.json --write ;;
esac
