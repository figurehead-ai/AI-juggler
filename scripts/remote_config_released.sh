#!/usr/bin/env bash
# ADR-0035 §8 (AJ-E2021 R6): the section schemas the last N released app
# versions shipped (config/remote/schema.json at each release tag vX.Y.Z,
# newest first), written to OUT as <version>.json for
# `remote-config-publish dry-run --released OUT`. A tag from before the
# remote configuration (no schema there) is skipped: that app reads no
# file. --fetch first fetches the newest release tags from origin, one
# commit each (CI checks out without tags).
# Usage: remote_config_released.sh [--fetch] OUT [N]
set -euo pipefail
fetch=0
if [ "${1:-}" = --fetch ]; then
  fetch=1
  shift
fi
out="${1:?usage: remote_config_released.sh [--fetch] OUT [N]}"
want="${2:-3}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
cd "$(dirname "$0")/.."
release_tag='^v[0-9]+\.[0-9]+\.[0-9]+$'
if [ "$fetch" = 1 ]; then
  # Twice as many as wanted, for tags from before the schema.
  for tag in $(git ls-remote --tags --refs origin 'refs/tags/v*' | sed 's#.*refs/tags/##' \
    | grep -E "$release_tag" | sort -rV | head -n $((want * 2))); do
    git fetch -q --no-tags --depth=1 origin "+refs/tags/$tag:refs/tags/$tag"
  done
fi
found=0
for tag in $(git tag -l 'v*' --sort=-v:refname); do
  [[ $tag =~ $release_tag ]] || continue
  [ "$found" -lt "$want" ] || break
  if git show "$tag:config/remote/schema.json" >"$out/${tag#v}.json" 2>/dev/null; then
    found=$((found + 1))
  else
    rm -f "$out/${tag#v}.json"
  fi
done
[ "$found" -gt 0 ] || { echo "remote-config: no release tag carries a schema" >&2; exit 1; }
echo "remote-config: $found released schema(s) in $out"
