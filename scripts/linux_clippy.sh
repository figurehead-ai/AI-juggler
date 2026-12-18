#!/usr/bin/env bash
# CI's three clippy variants on Linux, from a Mac, in a container (CI's
# build-linux and verify jobs are Linux; macOS-only code paths hide
# Linux warnings). Opt-in (`just linux-clippy`, `scripts/preflight.sh
# --linux`): Linux checks are advisory until Linux's first release (D-52). The source is mounted read-only and copied in (the
# Tauri build script writes into it); the target and the registry live
# in named volumes, so a second run is incremental. The container is
# removed when this script ends or is stopped (2026-12-15: a killed
# client left it running beside the next step's container, and Docker
# hung); scripts/docker_quiet.sh waits for any earlier one first.
#
# Memory is capped at 9 GiB, swap included (2026-12-15): Docker's VM has
# 12 GiB here, and a whole-workspace build on a loaded Mac could exhaust
# it until the VM stopped answering. Over the cap the container is
# killed and this step fails, saying it ran out of memory; the daemon
# keeps its room. One build job (2026-12-16): one check of juggler-app
# peaks at 5.3 GiB (5.65 GB resident, measured on the Mac with -j1), and
# with two jobs its lib and lib-test checks ran side by side, about
# 10.5 GiB, and were killed at the cap twice. And at
# most 4 of the VM's 8 CPUs (`--cpus 4`, 2026-12-16: rustc's and LLVM's
# own threads filled all 8 and dockerd starved), so the daemon always
# has headroom. Without `-q`, cargo names each crate it checks: a live
# step keeps writing its log, and a silent log means a stuck one.
#
# Usage: scripts/linux_clippy.sh
set -euo pipefail
cd "$(dirname "$0")/.."
IMAGE="rust:1.98.1-trixie" # rust-toolchain.toml's version is installed inside
./scripts/docker_quiet.sh
NAME="aij-linux-clippy-$$"
bounded() { if command -v timeout >/dev/null 2>&1; then timeout 30 "$@"; else "$@"; fi; }
pid=""
trap '[ -z "$pid" ] || kill "$pid" 2>/dev/null; bounded docker rm -f "$NAME" >/dev/null 2>&1 || true' EXIT
trap 'exit 143' TERM INT HUP
# In the background, so a stop reaches the trap at once (bash runs a trap
# only after a foreground child ends).
docker run --name "$NAME" --label aij.step=linux-clippy --memory 9g --memory-swap 9g --cpus 4 \
  -v "$PWD":/src:ro \
  -v aij-linux-target:/target \
  -v aij-cargo-registry:/usr/local/cargo/registry \
  "$IMAGE" bash -c '
set -u
apt-get update -qq >/dev/null
apt-get install -y -qq --no-install-recommends libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev protobuf-compiler >/dev/null 2>&1
export CARGO_TARGET_DIR=/target CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1
mkdir -p /work && tar -C /src --exclude=./ui/node_modules --exclude=./target -cf - . | tar -C /work -xf - && cd /work
rustup component add clippy >/dev/null 2>&1
rc=0
echo "== clippy";                cargo clippy --workspace --all-targets -- -D warnings || rc=1
echo "== clippy (no default)";   cargo clippy --workspace --all-targets --no-default-features -- -D warnings || rc=1
echo "== clippy (dev-bridge)";   cargo clippy -p juggler-app --all-targets --features dev-bridge -- -D warnings || rc=1
exit $rc
' &
pid=$!
rc=0
wait "$pid" || rc=$?
pid=""
if [ "$rc" -ne 0 ]; then
  oom=$(bounded docker inspect -f '{{.State.OOMKilled}}' "$NAME" 2>/dev/null || echo unknown)
  if [ "$oom" = true ]; then
    echo "linux_clippy: the container ran out of memory (9 GiB cap) and was killed" >&2
  elif [ "$rc" -eq 137 ]; then
    echo "linux_clippy: the container was killed (exit 137; out of memory: $oom)" >&2
  fi
  exit "$rc"
fi
