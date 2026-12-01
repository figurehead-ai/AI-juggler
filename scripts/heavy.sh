#!/usr/bin/env bash
# One heavy run at a time on a shared Mac (the coordinating session's rule,
# 2026-11-23: our Rust builds disturbed another project's timings).
#
#   scripts/heavy.sh just keep-going verify-static
#   scripts/heavy.sh cargo test --offline -p juggler-app
#   scripts/heavy.sh scripts/visual_gate.sh --project=gallery --workers=1
#
# Waits for the lock beside the build output ($CARGO_TARGET_DIR, so every
# worktree sharing one target shares one lock), then runs the command at
# low priority (nice 10) with cargo's parallelism capped (CARGO_BUILD_JOBS,
# default 6). The lock is released when the command ends, however it ends.
# macOS has no flock(1); Python's fcntl.flock is the same kernel lock.
set -euo pipefail

if [[ $# -eq 0 ]]; then
  sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'
  exit 2
fi

# 2026-11-30: a heavy run's own children never wait for it. A script run
# through heavy.sh that calls heavy.sh again (bot_real_model.sh does)
# deadlocked: the outer run held the lock the inner one waited for. The
# outer run marks its children with AIJ_HEAVY_HELD=1; a call that finds the
# mark runs straight through (it already holds the lock, through its parent).
if [[ "${AIJ_HEAVY_HELD:-}" = "1" && "${1:-}" != "--selftest" ]]; then
  exec "$@"
fi

# `scripts/heavy.sh --selftest`: a nested call finishes (no deadlock), in a
# scratch folder outside git with its own target, so it never touches the
# real locks.
if [[ "${1:-}" = "--selftest" ]]; then
  self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
  scratch="$(mktemp -d "${TMPDIR:-/tmp}/heavy-selftest.XXXXXX")"
  trap 'rm -rf "$scratch"' EXIT
  ( cd "$scratch" && env -u AIJ_HEAVY_HELD CARGO_TARGET_DIR="$scratch/target" \
      python3 -I -c 'import subprocess, sys; sys.exit(subprocess.call(sys.argv[1:], timeout=30))' \
      bash "$self" bash "$self" bash -c '[ "$AIJ_HEAVY_HELD" = 1 ]' ) \
    || { echo "heavy.sh selftest: FAIL (a nested call deadlocked, or the mark was not set)"; exit 1; }
  echo "heavy.sh selftest: OK"
  exit 0
fi

target="${CARGO_TARGET_DIR:-$(pwd)/target}"
mkdir -p "$target"
lock="$target/.heavy.lock"
# 2026-11-24: one lock for the whole repository too (git's common folder,
# shared by every worktree), so a run started without CARGO_TARGET_DIR (its
# own target, its own lock) still waits its turn. Both are taken, the
# common one first, so runs holding only the target's lock stay serialized.
common="$(git rev-parse --git-common-dir 2>/dev/null || true)"
common_lock="${common:+$common/heavy.lock}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}"

exec python3 -I -c '
import fcntl, subprocess, sys, time
locks = [path for path in sys.argv[1:3] if path]
cmd = sys.argv[3:]
held = []
for lock in locks:
    handle = open(lock, "a")
    held.append(handle)
    try:
        fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        print(f"heavy.sh: waiting for the other heavy run ({lock})", file=sys.stderr, flush=True)
        started = time.monotonic()
        fcntl.flock(handle, fcntl.LOCK_EX)
        print(f"heavy.sh: got the lock after {time.monotonic() - started:.0f} s", file=sys.stderr, flush=True)
import os
env = dict(os.environ, AIJ_HEAVY_HELD="1")  # our children run straight through
sys.exit(subprocess.call(["nice", "-n", "10", *cmd], env=env))
' "$common_lock" "$lock" "$@"
