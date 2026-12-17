#!/usr/bin/env bash
# Run before each of our container steps (Linux clippy, the visual gate):
# wait until Docker answers and none of our earlier step containers is
# still running, so two of them never run at once.
#
# Why (2026-12-15): Docker hung twice during the full preflight with the
# Linux clippy and visual containers running together on a loaded Mac.
# The steps already ran one after the other; the overlap came from a
# stopped step: killing a `docker run` client leaves its container
# running, and the next step started beside it. Each step's container
# now carries the `aij.step` label and removes itself when its script
# ends or is stopped; this check waits for any that remains.
#
# Fails (never skips) when Docker stays silent or a container stays up
# past the wait, saying which.
#
# Usage: scripts/docker_quiet.sh [seconds]   (default 600)
set -euo pipefail
LIMIT="${1:-600}"
bounded() { if command -v timeout >/dev/null 2>&1; then timeout 15 "$@"; else "$@"; fi; }
start=$(date +%s)
said=""
while :; do
  if ! bounded docker version --format '{{.Server.Version}}' >/dev/null 2>&1; then
    why="Docker does not answer"
  else
    running=$(bounded docker ps -q --filter label=aij.step 2>/dev/null || echo "?")
    [ -z "$running" ] && exit 0
    why="an earlier step's container is still running ($(echo "$running" | tr '\n' ' '))"
  fi
  if [ $(( $(date +%s) - start )) -ge "$LIMIT" ]; then
    echo "docker_quiet: after ${LIMIT}s, $why; not starting another container" >&2
    exit 1
  fi
  [ "$why" = "$said" ] || { echo "docker_quiet: waiting: $why" >&2; said="$why"; }
  sleep 10
done
