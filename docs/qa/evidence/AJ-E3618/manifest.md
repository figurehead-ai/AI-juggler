# Evidence manifest: AJ-E3618

**Task.** AJ-E3618, making and editing screens, rich: the audit's worst list and the shared kit (E36, D-126, rescoped by D-142).

**Status: IN-PROGRESS.**
- R1 and R2 pass.
- R3 is **PENDING**. The mock-ups for ranks 4–25 and the kit page must go to the maintainer before AJ-E3619 builds on them (D-126 point 3).
- The design-quality critique on the release candidate is **PENDING** for the release walk batch (D-137).
- The token-level fixes GAPS A5–A7 are open for a planned baseline round.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 every screen audited and classed as monitoring (calm) or making and editing (rich), and the worst 25 listed with a reason each, in `docs/research/screen-audit.md` | `docs/research/screen-audit.md`. §1: every screen and dialog, with its class. §2: the worst 25, re-ranked on 2026-11-30 from the current baselines (`ui/tests/visual/__baselines__/linux/gallery/`, retaken 24–30 Nov) and the current code. Each row gives the screen and its code, the capture, what fails against D-126 by rule id, and the fix in kit pieces. Ranks 1–3 are Notifications, Add a fresh app and the Add an account chooser, as mocked. Opus opened ranks 1–4 and 14 by eye. A Sonnet pass opened the rest, and its verdicts were checked against the code. | every screen classed; 25 ranked, each with a reason and a fix | 63 screens and dialogs: 20 calm, 39 rich, 4 mixed. 25 ranked. 5 are not opened (no capture of their own) and are marked so. 8 screens now meet the kit and are named off the list. 4 misleading capture folders are named. | PASS | b7ca4543b | 2026-11-30 | Claude Opus (self); Sonnet reading for the rows marked S |
| R2 recurring problems fixed once at the token and component level, reusing the 0.4.6 kit (FlowSteps, choice cards with previews, tinted surfaces, a live summary), before any screen is touched | The kit pieces, listed in the audit's §0. Promoted, so nothing is duplicated: `FactPanel` and `Fact` (to `components/FactPanel.tsx`), `StepMarks` (to `components/StepMarks.tsx`), `FlowHead` (from the pool wizard's StepHead, which draws through it). New: `CarryList`, `FlowPreview` with `PreviewLine` and `FlowPreviewStrip`, `RecommendedTag`. Also `data-kit` marks for VALIDATION N6. Tests: vitest `src/components/kit-shared.test.tsx` (11 role-query tests), plus the 70 test files that import the switch, the pool wizard or the kit controls (all pass). The visual gate: `scripts/visual_gate.sh tests/visual/kit-gallery.spec.ts -g "the kit"` on a clean checkout of HEAD, four states (1440×900 and 1024×680, both themes). Each asserts 9 pieces, every N6 mark, one filled primary and axe 0 critical or serious. | pieces built and reused; tests pass; axe 0; captures opened | All pieces built. The switch's three "Recommended" now use `RecommendedTag`. The pool StepHead draws through `FlowHead` with the same classes. No look change on any existing screen. Gate: every assertion passed in all four states; the only failures are "no baseline yet" for the new 99-kit family. The captures are `kit/kit-*.png`, each opened by eye (below). | PASS (component level); the token-level fixes GAPS A5–A7 OPEN (below) | 072874c43, b7ca4543b, b7791c05c, 9103c3648 | 2026-11-30 | Claude Opus (self) |
| R3 mock-ups in both themes go to the maintainer before building (D-126 point 3) | Kit, ranks 1–3 and the pool wizard: the D-126 mock-ups in both themes, outside the repo (vendor logos). `AIJuggler-design-refs/d126-rich-ui/`, files `kit-*`, `notif-*`, `addapp-*`, `addacct-*`, from the 0.4.6 build brief. The new kit pieces are built to `kit-*` and `addapp-*`. The kit page captures (`kit/kit-*.png`) show them in both themes. | the maintainer has seen the mock-ups for every screen before it is built | Mock-ups exist for the kit and ranks 1–3. None exist yet for ranks 4–25. | PASS (2026-11-30): the maintainer said yes, through the coordinating session, to the kit and to ranks 1–3 (Settings › Notifications, Add a fresh app, Add an account) as mocked; AJ-E3619 builds them to those mock-ups inside the current app chrome (the notif and addacct mocks show an older shell: only each screen's own content follows the mock). Ranks 4–25: the maintainer delegated their approval to the coordinating session, which checks each batch of mock-ups before it is built; only a departure from the kit's style goes back to the maintainer | the coordinating session (relaying the maintainer) | 2026-11-30 | — |
| Q1 the design-quality critique (quality gate), on the release candidate | VALIDATION §5 on the RC's kit page and the first rebuilt screens | ≥ 4 on every line | The kit page's critique on the gate captures is below (lowest 4). The RC critique is not run. | PENDING: the release walk batch (D-137) | — | 2026-11-30 | — |

## What the kit changes in the visual baselines

- **A new gallery family, `99-kit`** (`ui/tests/visual/kit-gallery.spec.ts`, listed in `GALLERY_SPECS`). It has four states: `gallery/99-kit/kit-{1440x900,1024x680}-{dark,light}.png`. No baseline is taken here; the coordinator's baseline round takes them. Until then, a whole gate run fails on these four as "no baseline".
- **No existing baseline should move.** The changes on existing screens draw the same classes:
  - the switch's `RecommendedTag` is `<Pill tone="accent">` as before;
  - `FlowHead` copies StepHead's classes;
  - the moved `FactPanel` and `StepMarks` are unchanged;
  - `data-kit` attributes don't paint.
- **Families to watch in the round:** 28-switch, 99-carry-choice, 96-switch-setup, 50-cross-switch (switch); pool-setup-gallery (pool StepHead). If any of these differs, it's a bug in this task.

## Open

- **GAPS A5, A6 and A7** (the type mapping in `Button` and `Picker`, one `Tag` for `Chip` and `Pill`, a calm `Area` and a rich `Card`). These are token-level fixes, and each moves most baselines. They belong in one planned baseline round, and are not done here.
- **Duplicates to retire when their screens are rebuilt (AJ-E3619):**
  - FirstRun's own `StepMarks`;
  - the hand-drawn "Recommended" in `PackSecretsCard.tsx` and `FirstRunMore.tsx`;
  - `NewPoolPreview`'s frame, which can draw through `FlowPreview`.

## The kit page's captures (opened by eye)

Gallery fixtures only, from the visual gate in the pinned container. Each line says what the capture shows and what was judged.

- `kit/kit-1440x900-dark.png`: the nine pieces in three columns, built to `kit-dark.png`. Judged:
  - Type: eyebrow, 22 px title and 14 px ink-2 line, then a Section with one ToggleRow.
  - Buttons: one filled primary, a filled secondary and a ghost Cancel.
  - Segmented at its own width.
  - Tags: the fixed state pills and the accent "Recommended".
  - ToolLogo at 40: desktop, CLI with its terminal badge, and the neutral letter squircle.
  - Rows: icon chips, a switch for at once and a tick for applied later.
  - RadioCards: the chosen card's accent ring and ✓, the tag under its line, and a faded card that can't be chosen.
  - Fields: a date at 280 px and two time fields.
  - The three Alert levels: neutral info, amber edge for needs you, red for broken.
  - Step marks and the "What happens" panel on the inset tone: muted labels, ink values, no ring.
  - CarryList: ✓ in the accent's ink, ✕ muted.
  - The preview card: the app's line on an inset tile, the edited line lit with the accent edge, and the Next foot with a chevron. Its folded strip sits below.
- `kit/kit-1440x900-light.png`: the same page in light. The chosen card's accent ring holds on the lighter raised surface, and the lit preview line is the accent's soft step. The broken Alert's red tint and the needs-you amber edge read without amber behind words (PAT-COLOR-2). The Segmented's chosen segment is the strong neutral (0.5.1 F53), as on every screen.
- `kit/kit-1024x680-dark.png`: one column at the narrowest window (the page is 2793 px tall, captured whole). Every piece keeps its own width: the date field and the Segmented no longer run across the card, which the first gate run showed and 9103c3648 fixed. The tags fit one line, and the RadioCards stack one to a row.
- `kit/kit-1024x680-light.png`: the same in light. Nothing clips or wraps badly. The folded strip's 24 px logo now has no CLI badge, which had covered most of it at that size.

## Design critique of the kit page (VALIDATION §5, against `kit-*.png`)

Opus, on the four captures above, held beside `kit-dark.png` and `kit-light.png` at full size. Lines 1–3, 10, 11, 16 and 17 are about a screen's job and don't apply to a reference page (n/a). They're scored per screen under AJ-E3619.

| # | Line | Score | Why |
|---|---|---|---|
| 4 | Mode | 5 | Rich dials throughout: logos on choices, icon chips, the accent only on the chosen card, the current step, the lit preview line, the accent tag and the one primary. |
| 5 | Matches the mock-up | 4 | Every mocked piece is there, plus the new ones (FactPanel, CarryList, FlowPreview). Two deviations, both kept on purpose. First, Alert actions are secondary buttons where the mock has text links: that's `Alert`'s existing look, and the switch uses it too. Second, the Segmented's chosen segment is the strong neutral of 0.5.1 F53, not the mock's raised chip. |
| 6 | Areas and spacing | 4 | One card per piece, inner areas a tone step down, no box in a box apart from the preview card inside its piece (the piece is only the page's frame). At 1440 the Live preview is alone on the last row; acceptable for a reference page. |
| 7 | Colour | 5 | Status hues only in the state pills and the Alert levels. The amber is an edge and words, never a fill behind words. Done is green, broken red, each with its glyph. |
| 8 | Type and hierarchy | 4 | Three sizes on the scale (22, 15, 14/13), labels muted, values ink, nothing under 12 px. The page's capitals labels are section labels, as the mock has them. |
| 9 | Actions | 5 | One filled primary (asserted), secondary beside it, ghost Cancel. |
| 12 | Words | 4 | Fixture words only, sentence case, short labels. "No icon here" stands in for "No icon on this computer" to keep the label short. |
| 13 | States and speed | 4 | A choice that can't be made now is faded, but its reason ("Sign in to Kimi Code first…") shows only as a tooltip and to screen readers, not inline as RC-6 asks. Recorded in the audit's §0 for AJ-E3619: the RadioCard's reason goes inline when a screen first needs it, with that screen's captures. |
| 14 | Consistency | 5 | Every piece is the shared component itself, so the page can't drift from the screens. |
| 15 | Accessibility by hand | 4 | axe 0 critical or serious in all four states. Each piece has its role and name (`kit-shared.test.tsx`). Keyboard: the RadioCards' arrows and the rows' Enter are covered by `kit-controls.test.tsx`. 200% zoom not run. |
| 18 | Usability reasoning | 4 | The six answers hold on the page: accent only for choice, progress and preview; the preview takes the form's values (the props); one Recommended per group. |
| 19 | Rich-mode colour | 5 | Every choice has a logo or an icon chip; the chosen card, the current step and the lit line carry the accent; the page doesn't read monochrome in either theme. |

Lowest: 4.
