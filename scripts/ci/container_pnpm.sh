#!/usr/bin/env bash
# 0.5.9 (AJ-E824): the Playwright 1.65 image ships Node 26, which has no
# corepack, so the gate containers can't start pnpm with `corepack
# prepare` any more. This puts the release's own pnpm (the version and
# sha512 in ui/package.json's packageManager) on PATH as `pnpm`:
# - already on PATH at that version: nothing to do;
# - kept in the local gates' volume (/corepack, fetched once with the
#   maintainer's yes, 2026-11-20): a shim runs it, offline;
# - on GitHub Actions: its tarball is fetched from the npm registry and
#   checked against packageManager's sha512 before it's installed (the
#   same file `corepack prepare` fetched on every run before);
# - anywhere else it fails and says why: nothing is downloaded on the
#   Mac without the maintainer's yes.
# Usage: container_pnpm.sh [path/to/package.json]   (default: ui/'s)
set -euo pipefail
pkg="${1:-$(cd "$(dirname "$0")/../.." && pwd)/ui/package.json}"
spec="$(node -p 'require(process.argv[1]).packageManager' "$pkg")"
case "$spec" in
  pnpm@*+sha512.*) ;;
  *) echo "container_pnpm: $pkg names no pinned pnpm (packageManager is '$spec')" >&2; exit 1 ;;
esac
version="${spec#pnpm@}"; version="${version%%+*}"
sha512="${spec##*+sha512.}"

if [ "$(pnpm --version 2>/dev/null || true)" = "$version" ]; then exit 0; fi

bin=/usr/local/bin
kept="/corepack/v1/pnpm/$version/bin/pnpm.cjs"
if [ -f "$kept" ]; then
  printf '#!/bin/sh\nexec node %s "$@"\n' "$kept" > "$bin/pnpm"
  chmod +x "$bin/pnpm"
elif [ "${GITHUB_ACTIONS:-}" = true ]; then
  dir="$(mktemp -d)"
  file="$(cd "$dir" && npm pack --silent "pnpm@$version")"
  got="$(sha512sum "$dir/$file" | cut -d' ' -f1)"
  if [ "$got" != "$sha512" ]; then
    echo "container_pnpm: pnpm $version's tarball doesn't match packageManager's sha512" >&2
    exit 1
  fi
  npm install --global --ignore-scripts --no-audit --no-fund "$dir/$file" >/dev/null
  rm -rf "${dir:?}"
else
  echo "container_pnpm: pnpm $version isn't in the gates' volume (/corepack); fetching it needs the maintainer's yes" >&2
  exit 1
fi

[ "$(pnpm --version)" = "$version" ] || { echo "container_pnpm: pnpm on PATH isn't $version" >&2; exit 1; }
