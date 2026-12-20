#!/usr/bin/env bash
# The accessibility gate (scripts/a11y_gate.sh) in the pinned Playwright
# container, as CI runs it (ci.yml's a11y job uses the same image). The
# full preflight runs it this way (2026-12-16): on the Mac itself the gate
# needs Playwright's own browser build for the version in ui/package.json,
# and after an upgrade that build is missing until someone downloads it
# (1.65.1 wants chromium_headless_shell-1255; every test failed at launch).
# The container already has it, so nothing is downloaded.
#
# Same image, volumes and limits as scripts/visual_gate.sh: the repo is
# mounted (the gate writes docs/qa/evidence/AJ-E804/), node_modules and
# pnpm come from the gates' volumes, offline. ui/ is also at /work, where
# the visual gate installs into the volume: pnpm keeps that volume up to
# date only at that path (at another it relinks, which needs the network);
# its links are relative, so the gate runs from /repo/ui as well; one of our containers at a
# time (scripts/docker_quiet.sh), removed when this script ends or is
# stopped; at most 4 of Docker's VM CPUs.
#
# AIJ_GATE_LOCAL=1 (ui/tests/visual/gate-time.ts): CI's amd64 image runs
# emulated here on a shared Mac, where a busy hour timed scans out at
# random (0.5.10), so every time limit is 3x and a failed test is tried
# once more; the end of the log names any that passed only then
# (scripts/gate_flaky.py), and one failing twice still fails. CI runs
# scripts/a11y_gate.sh itself, without the flag: its limits stay.
#
# Usage: scripts/a11y_gate_container.sh [Playwright arguments…]
set -uo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root" || exit 2
IMAGE="$(sed -n 's/^IMAGE="\(.*\)"$/\1/p' scripts/visual_gate.sh)"
[ -n "$IMAGE" ] || { echo "a11y_gate_container: no IMAGE pin in scripts/visual_gate.sh" >&2; exit 2; }
./scripts/docker_quiet.sh || exit 1
# The image has no python3 (since Playwright 1.66): the disk guard runs
# here, and so does the summary, after the container (AIJ_GATE_NO_PYTHON).
python3 scripts/disk_guard.py "the accessibility gate" || exit 1
NAME="aij-a11y-gate-$$"
bounded() { if command -v timeout >/dev/null 2>&1; then timeout 30 "$@"; else "$@"; fi; }
pid=""
trap '[ -n "$pid" ] && kill "$pid" 2>/dev/null; bounded docker rm -f "$NAME" >/dev/null 2>&1 || true' EXIT
trap 'exit 143' TERM INT HUP
# In the background, so a stop reaches the trap at once.
docker run --rm --name "$NAME" --label aij.step=a11y-gate --cpus 4 --pull never --ipc=host --platform linux/amd64 \
  -v "$root":/repo -w /repo -v "$root/ui":/work \
  -v aij-visual-node-modules-amd64:/work/node_modules \
  -v aij-visual-node-modules-amd64:/repo/ui/node_modules \
  -v aij-visual-corepack-amd64:/corepack:ro \
  -e CI=1 -e A11Y_SKIP_SUMMARY -e AIJ_GATE_LOCAL=1 -e AIJ_GATE_NO_PYTHON=1 \
  "$IMAGE" bash -lc 'scripts/ci/container_pnpm.sh /work/package.json && (cd /work && pnpm install --frozen-lockfile --offline >/dev/null) && mkdir -p target/a11y-gate && { ./scripts/a11y_gate.sh "$@" 2>&1 | tee target/a11y-gate/container.log; exit "${PIPESTATUS[0]}"; }' gate "$@" &
pid=$!
wait "$pid"
rc=$?
pid=""
python3 scripts/gate_flaky.py "a11y gate" target/a11y-gate/container.log
if [ -z "${A11Y_SKIP_SUMMARY:-}" ]; then
  python3 scripts/axe_summary.py || rc=1
fi
exit "$rc"
