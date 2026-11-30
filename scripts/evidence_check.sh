#!/usr/bin/env bash
# AJ-E801 evidence-store gate: link resolution, secret scan, index freshness.
# Exits non-zero on any finding. Run via `just evidence` (part of CI verify).
set -uo pipefail
cd "$(git rev-parse --show-toplevel)"
fail=0

# --- 1) every gate doc's evidence links resolve inside the store ----------
for doc in docs/qa/gate-*.md docs/qa/beta-exit.md docs/qa/evidence/*/manifest.md; do
  [ -f "$doc" ] || continue
  while IFS= read -r link; do
    target="${link#./}"
    if [[ "$target" == docs/qa/evidence/* ]] && [ ! -e "$target" ]; then
      echo "BROKEN EVIDENCE LINK: $doc -> $link"; fail=1
    fi
  done < <(grep -oE '\((docs/qa/evidence/[^)#]+)\)' "$doc" | tr -d '()')
done

# --- 1b) gate files (history since D-109): every relative link resolves
#         relative to the file ----------------------------------------
for doc in docs/qa/gate-*.md; do
  [ -f "$doc" ] || continue
  while IFS= read -r link; do
    case "$link" in *://*|'#'*) continue ;; esac
    [ -e "$(dirname "$doc")/${link%%#*}" ] || { echo "BROKEN LINK: $doc -> $link"; fail=1; }
  done < <(grep -oE '\]\([^)[:space:]]+\)' "$doc" | sed -E 's/^\]\(//; s/\)$//')
done

# --- 2) secret scan over the evidence store -------------------------------
patterns='(sk-[A-Za-z0-9]{16,}|AKIA[0-9A-Z]{16}|-----BEGIN [A-Z ]*PRIVATE KEY-----|ghp_[A-Za-z0-9]{30,}|eyJhbGciOi[A-Za-z0-9._-]{40,})'
while IFS= read -r hit; do
  echo "SECRET PATTERN: $hit"; fail=1
done < <(grep -rInE "$patterns" docs/qa/evidence/ 2>/dev/null || true)

# --- 3) _index.md: exactly a fresh generation from the manifests ---------
# (the generator is its only writer; a hand edit or a truncation fails here)
./scripts/evidence_index.sh --check || fail=1

# --- 4) walk captures: each redacted and checked by eye (sidecar hash) ---
python3 scripts/qa/check_captures.py || fail=1

[ "$fail" -eq 0 ] && echo "evidence-check: OK"
exit $fail
