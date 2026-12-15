#!/usr/bin/env bash
# ADR-0035 §8, locally: each channel's file in config/remote/, dry-run as
# the last three released app versions read it, the same check
# remote-config-check.yml runs on main and publish-config.yml runs before
# it publishes. scripts/preflight.sh runs it when config/remote/, the
# crate that reads it, or this check changed. Release tags from the local
# clone (no fetch).
# Usage: scripts/remote_config_dry_run.sh
set -euo pipefail
cd "$(dirname "$0")/.."
released="$(mktemp -d "${TMPDIR:-/tmp}/aij-remote-config.XXXXXX")"
trap 'rm -rf "$released"' EXIT
scripts/remote_config_released.sh "$released" 3
cargo build -q --locked -p juggler-remote-config --bin remote-config-publish
tool="${CARGO_TARGET_DIR:-target}/debug/remote-config-publish"
for channel in nightly beta stable; do
  echo "== $channel"
  "$tool" dry-run --released "$released" --source "config/remote/$channel.json" --channel "$channel"
done
