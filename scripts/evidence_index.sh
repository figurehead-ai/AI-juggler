#!/usr/bin/env bash
# The evidence index, docs/qa/evidence/_index.md, is generated from the
# manifests and from nothing else (AJ-E801 Req.5). This script is its only
# writer: never edit the file by hand or from another script (it was
# truncated twice in 0.5.4 by builders writing it; the coordinating
# session's ruling, 2026-11-30, made it fully generated).
#
#   scripts/evidence_index.sh           regenerate it (written to a temp file,
#                                       then moved over, so it is never half-written)
#   scripts/evidence_index.sh --check   exit 1 when the file differs from a
#                                       fresh generation (verify-static, CI)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
out=docs/qa/evidence/_index.md

generate() {
  echo "# Evidence index (generated — do not edit; run scripts/evidence_index.sh)"
  echo
  echo "| Task | Verdicts | Last date | Manifest |"
  echo "|---|---|---|---|"
  for d in docs/qa/evidence/*/; do
    id="$(basename "$d")"
    [ "$id" = _template ] && continue
    [ "$id" = _gallery ] && continue
    m="$d/manifest.md"
    if [ -f "$m" ]; then
      verdicts=$( { grep -oE '\| (PASS|FAIL|UNPROVEN) ' "$m" || true; } | sort | uniq -c | tr -d '|' | awk '{printf "%s%s ", $2, $1}' | sed 's/ *$//')
      [ -z "$verdicts" ] && verdicts="(no claims yet)"
      # The latest date the manifest names (not the last one written).
      last=$( { grep -oE '[0-9]{4}-[0-9]{2}-[0-9]{2}' "$m" || true; } | sort | tail -1)
      echo "| $id | $verdicts | ${last:-—} | [manifest](${d#docs/qa/evidence/}manifest.md) |"
    else
      echo "| $id | (directory without manifest — add one) | — | — |"
    fi
  done
}

tmp="$(mktemp "${TMPDIR:-/tmp}/evidence-index.XXXXXX")"
trap 'rm -f "$tmp"' EXIT
generate > "$tmp"

if [ "${1:-}" = "--check" ]; then
  if ! cmp -s "$tmp" "$out"; then
    echo "evidence-index: $out differs from a fresh generation; run scripts/evidence_index.sh (never edit it by hand):"
    diff "$out" "$tmp" | head -20 || true
    exit 1
  fi
  echo "evidence-index: OK"
  exit 0
fi

mv "$tmp" "$out"
trap - EXIT
echo "generated $out"
