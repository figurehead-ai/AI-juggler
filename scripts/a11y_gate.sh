#!/usr/bin/env bash
# AJ-E804: the accessibility gate, run per release candidate.
#   - axe-core (WCAG 2.0/2.1/2.2 A+AA) on every gallery state, against a
#     solid canvas so contrast is really evaluated;
#   - keyboard-only traversals of the six core flows;
#   - 200 % zoom and reduced-motion captures of rail, inspector, wizard;
#   - the rail's Apps with nothing open: Inactive apps, an App's last 3
#     under "Recent", then "All N sessions ›" (D-103.1/.2);
#   - no status glyph (✕ ⚠ ○ ● ◐ ✓) in any accessible name on Home and the
#     rail, read from Chromium's own tree (D-117);
#   - what the 0.4.6 RC walks found cut or scrolling sideways, measured
#     (fits-its-room), and the top bar's room words never cut mid-word
#     (header-room-words);
#   - every dialog's fixed header and footer, its body alone scrolling,
#     at 1024×680 and 1280×800 (dialog-fit, VALIDATION N1; writes
#     docs/qa/evidence/design-system/dialog-fit.json);
#   - what scrolls and what stays put (scroll-regions, VALIDATION N22);
#   - every tip in the gallery states whole and uncovered (tooltip-overflow,
#     AJ-E1556; writes docs/qa/evidence/AJ-E1556/tooltip-overflow.json);
#   - axe on every state of Settings › AI › Models (models-gallery; its
#     captures only when AIJ_MODELS_OUT names a folder), and of the
#     Watches view (watches-gallery; AIJ_WATCHES_OUT);
#   - the measured contrast table.
# Extra arguments go to Playwright (the release workflow passes
# `--shard=i/n`; each shard sets A11Y_SKIP_SUMMARY=1 and one final job
# summarises every shard's scans).
# Writes docs/qa/evidence/AJ-E804/ (axe/, axe-summary.md, keyboard/,
# zoom-motion/, contrast.md). Fails on any critical or serious axe
# violation, any moderate rule without an owning task, or a broken flow.
set -uo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
[ -n "${A11Y_SKIP_SUMMARY:-}" ] || rm -rf "$root/docs/qa/evidence/AJ-E804/axe"
cd "$root/ui" || exit 2
# Free disk first (2026-11-21: parallel sessions drove it to 180 MB).
# AIJ_GATE_NO_PYTHON=1: Playwright's image has had no python3 since 1.66,
# so in it the disk guard and the summary are the caller's (the container
# script runs both on the host; CI's shards run on fresh runners and skip
# the summary).
if [ -z "${AIJ_GATE_NO_PYTHON:-}" ]; then
  python3 "$root/scripts/disk_guard.py" "the accessibility gate" || exit 1
fi
AJ_AXE_GALLERY=1 AJ_A11Y_EVIDENCE=1 pnpm exec playwright test \
  tests/visual/capture.spec.ts \
  tests/visual/keyboard-flows.spec.ts \
  tests/visual/zoom-motion.spec.ts \
  tests/visual/contrast.spec.ts \
  tests/visual/scroll-regions.spec.ts \
  tests/visual/inactive-apps-gallery.spec.ts \
  tests/visual/a11y-glyph-names.spec.ts \
  tests/visual/attention-budget.spec.ts \
  tests/visual/a11y.spec.ts \
  tests/visual/accounts-out-filter.spec.ts \
  tests/visual/bot-gallery.spec.ts \
  tests/visual/bot-breakdown-gallery.spec.ts \
  tests/visual/bot-setup-gallery.spec.ts \
  tests/visual/usage-readings-gallery.spec.ts \
  tests/visual/side-panels-gallery.spec.ts \
  tests/visual/caret-mark.spec.ts \
  tests/visual/cursor.spec.ts \
  tests/visual/fits-its-room.spec.ts \
  tests/visual/dialog-fit.spec.ts \
  tests/visual/header-room-words.spec.ts \
  tests/visual/fleet-pairing.spec.ts \
  tests/visual/flows-cde.spec.ts \
  tests/visual/idle.spec.ts \
  tests/visual/layout-shift.spec.ts \
  tests/visual/menus-a11y.spec.ts \
  tests/visual/user-menu-theme.spec.ts \
  tests/visual/models-gallery.spec.ts \
  tests/visual/new-project.spec.ts \
  tests/visual/new-session-narrow.spec.ts \
  tests/visual/pool-layout.spec.ts \
  tests/visual/replica-journey.spec.ts \
  tests/visual/session-app-chip-narrow.spec.ts \
  tests/visual/settings-nav-selection.spec.ts \
  tests/visual/toast-narrow.spec.ts \
  tests/visual/tooltip-overflow.spec.ts \
  tests/visual/watches-gallery.spec.ts \
  tests/visual/app-reach-gallery.spec.ts \
  tests/visual/sign-in-a11y.spec.ts \
  tests/visual/zcode-gallery.spec.ts \
  "$@"
tests=$?
summary=0
if [ -z "${A11Y_SKIP_SUMMARY:-}" ] && [ -z "${AIJ_GATE_NO_PYTHON:-}" ]; then
  python3 "$root/scripts/axe_summary.py"
  summary=$?
fi
[ "$tests" -eq 0 ] && [ "$summary" -eq 0 ]
