#!/usr/bin/env bash
# The merge into main (docs/RELEASING.md, D-199): each feature or fix is
# its own branch and merges as soon as it's done. Merges pull request PR
# into main with a merge commit pinned to its head, only when
#   1. GitHub's CI passed that head (`verify`, and Happo's job when it ran:
#      scripts/ci_green.py --pr), and Happo's own review status, when it
#      posted one, is a success (a visual change approved); and
#   2. a local preflight passed that head on this Mac: `--static` at least
#      (the pre-push hook runs it on every push; any mode's stamp counts,
#      every mode runs the static checks). The full preflight
#      (`just preflight-full`, hours) is opt-in, never asked for.
# Nothing waits or polls: a check still running says so and stops.
# `--rerun-failed` re-runs only the failed jobs of the head's failed runs
# (`gh run rerun --failed`), never the whole run, then stops; run it again
# once they pass. Main runs a full CI run after the merge, and Nightly
# cuts a version only from a commit that passed it (nightly.yml).
#
# Usage: scripts/merge_pr.sh <PR number> [--dry-run] [--rerun-failed]
set -euo pipefail
usage="usage: scripts/merge_pr.sh <PR number> [--dry-run] [--rerun-failed]"
pr="${1:?$usage}"; shift
dry=false rerun=false
for arg in "$@"; do
  case "$arg" in
    --dry-run) dry=true ;;
    --rerun-failed) rerun=true ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
done
cd "$(git rev-parse --show-toplevel)"
STAMPS="$(git rev-parse --git-common-dir)/aij-preflight"
head="" base=""
read -r head base < <(gh pr view "$pr" --json headRefOid,baseRefName --jq '"\(.headRefOid) \(.baseRefName)"') || true
[ -n "${head:-}" ] || { echo "merge: couldn't read PR $pr's head" >&2; exit 1; }
[ "$base" = main ] || { echo "merge: PR $pr goes into $base; only pull requests into main merge here." >&2; exit 1; }
repo="$(gh repo view --json nameWithOwner --jq .nameWithOwner)"
fail=0

# 1. GitHub's CI on the head.
runs="$(gh api --paginate "repos/$repo/commits/$head/check-runs?per_page=100" \
  --jq '.check_runs[] | {id, name, status, conclusion}')"
if why="$(printf '%s\n' "$runs" | python3 scripts/ci_green.py verdict --pr)"; then
  echo "merge: $why."
else
  echo "merge: PR $pr's head ${head:0:12}: $why." >&2
  failed="$(printf '%s\n' "$runs" | python3 -c '
import json, sys
names = sorted({r["name"] for r in map(json.loads, filter(str.strip, sys.stdin))
                if r.get("conclusion") in ("failure", "timed_out", "cancelled")})
print(", ".join(names))')"
  [ -n "$failed" ] && echo "merge: failed: $failed" >&2
  if [ "$rerun" = true ] && [ -n "$failed" ]; then
    ids="$(gh run list --commit "$head" --json databaseId,conclusion --jq '.[] | select(.conclusion == "failure" or .conclusion == "timed_out" or .conclusion == "cancelled") | .databaseId')"
    for id in $ids; do
      if [ "$dry" = true ]; then echo "merge: dry run: would run gh run rerun $id --failed"
      else gh run rerun "$id" --failed && echo "merge: re-running run $id's failed jobs only."; fi
    done
  elif [ -n "$failed" ]; then
    echo "merge: \`just merge $pr --rerun-failed\` re-runs only the failed jobs." >&2
  fi
  fail=1
fi
happo="$(gh api "repos/$repo/commits/$head/status" \
  --jq '[.statuses[] | select(.context | startswith("Happo"))][0].state // ""')"
case "$happo" in
  ""|success) ;;
  *) echo "merge: Happo's review of ${head:0:12} is $happo (a visual change waits for approval on Happo)." >&2; fail=1 ;;
esac

# 2. The local static checks on the head.
mode=""
[ -f "$STAMPS/$head" ] && mode="$(sed -n 's/.* mode=\([a-z]*\).*/\1/p' "$STAMPS/$head" | head -1)"
if [ -z "$mode" ]; then
  echo "merge: no preflight passed ${head:0:12} on this Mac; run \`just preflight-static\` on it (the pre-push hook does on a push)." >&2
  fail=1
else
  echo "merge: the $mode preflight passed ${head:0:12} here."
fi

[ "$fail" = 0 ] || exit 1
if [ "$dry" = true ]; then
  echo "merge: dry run: would run gh pr ready $pr, then gh pr merge $pr --merge --match-head-commit $head"
  exit 0
fi
gh pr ready "$pr" >/dev/null 2>&1 || true # already ready is fine
gh pr merge "$pr" --merge --match-head-commit "$head"
