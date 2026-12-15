#!/usr/bin/env bash
# The merge step of a release (docs/RELEASING.md): marks the release PR
# ready and merges it as a merge commit pinned to its head, only when
# `scripts/preflight.sh --full` passed that exact head on this Mac (its
# stamp says `mode=full`). CI then runs on main after the merge.
#
# Usage: scripts/release_merge.sh <PR number> [--dry-run]
set -euo pipefail
pr="${1:?usage: scripts/release_merge.sh <PR number> [--dry-run]}"
dry="${2:-}"
STAMPS="$(git rev-parse --git-common-dir)/aij-preflight"
head="$(gh pr view "$pr" --json headRefOid --jq .headRefOid)"
[ -n "$head" ] || { echo "release-merge: couldn't read PR $pr's head" >&2; exit 1; }
mode=""
[ -f "$STAMPS/$head" ] && mode="$(sed -n 's/.* mode=\([a-z]*\).*/\1/p' "$STAMPS/$head" | head -1)"
if [ "$mode" != full ]; then
  echo "release-merge: PR $pr's head ${head:0:12} passed ${mode:-no} preflight; the merge needs \`just preflight-full\` on that commit (a still tree)." >&2
  exit 1
fi
echo "release-merge: PR $pr's head ${head:0:12} passed the full preflight."
if [ "$dry" = --dry-run ]; then
  echo "release-merge: dry run: would run gh pr ready $pr, then gh pr merge $pr --merge --match-head-commit $head"
  exit 0
fi
gh pr ready "$pr" || true # already ready is fine
gh pr merge "$pr" --merge --match-head-commit "$head"
