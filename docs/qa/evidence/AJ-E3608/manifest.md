# Evidence manifest — AJ-E3608

Task: AJ-E3608 (Usage, calm, E36, D-117). Status: **DONE**: R1–R4, R6
and R7 pass; R5 (the Sonnet persona glance and walk by hand, verified by
Opus) is **PENDING** for the release walk batch (D-137).

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) (audit, calm pass,
budget, contrast and axe, persona walk, critique, captures).

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements on Usage (dashboard tiles, runway cards, cost review, wasted spend) against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` (`calm-captures.spec.ts`, `AIJ_CALM_CAPTURE=before`) | every loud element listed | 23 elements: 13 over, 1 left to its owning task (the runway meter, AJ-E3607), 3 kept by design, 6 calm; committed before the first code change | PASS | 1aa1914b4 | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass: chart series keep their categorical colours; tiles and cards without borders; only wasted spend on a crashed or stuck session or a cap hit takes a level colour; filters filled; every collapsible kept | vitest `ui/src/components/warning-chip.test.tsx` ("a figure's change is the neutral chip, whichever way is good news"), `budget-caps.test.tsx` ("a cap near or over is L2 once on its row, under is calm; rows, never a card in a card"), `usage/cost-review.test.tsx` (the sheet's level on its mark, ✕ for a crash, the hollow ring for probably stuck), with `src/components/charts`, `src/components/usage`, `src/screens/usage-layout.test.tsx` (57 + 13); `DESIGN-SYSTEM.md` PAT-COLOR-2 says a figure's change is the neutral chip | as the requirement | all pass; the charts' colours untouched; the cost cards are their own area ("Cost and caps"); no fold exists on Usage to keep (audit) | PASS | beb1068fa, b4200625a, 9fc7115ef | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the Usage fixtures, with chart marks excluded by role | `attention-budget.spec.ts` (xii) on the usage world and three caps (`fixtures/calm-screens.ts`): a busy week at 1280 and 1024, the crashed-or-stuck sheet, a quiet 24 h and last week's review; both themes; `measure(…, skipCharts)` skips `[role='img']` and `[data-chart]` (legends, the donut's list, share bars, the runway's legend), never a colour; (i)–(iii), (iv), (v), (viii), the caps' levels `[2, 2, 0]`, no loud words among the figures and charts, every sheet state carrying its level's mark | all hold | 8 passed; a mutation run (an under-cap percent in red, a figure's change green, the sheet's mark hidden) failed the busy-week, review and sheet tests on the intended assertions, then the code was restored | PASS | bf0c9f96d | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe, both themes | the same tests' axe on `[data-testid='usage-screen']` and the sheet (WCAG 2.0–2.2 A/AA) at 1280 and 1024; no new token pairs (warning on surface-2, ink-2 on surface-2, the strong amber step as a bar: tokens already gated) | 0 critical or serious | 0 in every state | PASS | bf0c9f96d | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on Usage: "What needs a look? What did last week cost?" | scores recorded | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (≥ 4 on every line) | below, "Design critique (R6)" | ≥ 4 on every line | lowest 4 | PASS | 9fc7115ef | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | `captures/*-{before,after}.jpg`, gallery fixture only, both themes, 1280 and 1024 (busy and quiet as the whole page); each opened by eye | a note per capture pair | 5 scenes × themes = 10 pairs, each described | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

**Performance** (no regression on the first paint): the pass changes
classes, adds `data-chart` marks and wraps the cost cards in a section;
it adds no read and no render. Not timed.

## Design critique (R6)

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Fit | 4 | Value and the change for existing users in the usability answers; the noticeable change is the figures' change no longer green or amber, said in answer (6). |
| 2 | Prominence | 4 | The range and the figures lead; the charts are the colourful part; the caps that need a look carry the page's only amber. |
| 3 | Default | 4 | A range kept per screen; nothing to assemble. |
| 4 | Folding | 4 | Prices and details and last week's review behind their buttons; Top sessions behind "See all". |
| 5 | Once | 4 | Each cap's need once on its row. "vs the 7 days before" repeats on three tiles (existing, kept: each figure's comparison reads alone). |
| 6 | Areas | 4 | Four areas told apart by headings and space: the figures and charts, "Runway and limit history", the activity and top lists under the charts, and now "Cost and caps" set apart (before, the cost cards ran on as more cards of the same grid). |
| 7 | Colour | 5 | Ink values, ink-2 lines, muted labels; status hues only on the two caps and the sheet's marks; the identity colours on the charts as data; axe clean both themes. |
| 8 | Heading, label, value | 4 | Card titles 15 px ink with their icons, figures 28 px ink, labels muted. |
| 9 | One primary | 4 | No filled button on Usage with Accounts in (a reading page); "Find my apps" is the one fill with none. |
| 10 | Pickers and lists | 4 | The range and splits are segmented controls; Top sessions pages in its sheet. |
| 11 | Doors | 4 | Account, project and session names open their pages; "see them" opens the sheet. |
| 12 | Words | 4 | "81%", "122% · over", "Probably stuck", "Cost and caps": plain. |
| 13 | States | 4 | Reading, no usage and no Account each said once (unchanged). |
| 14 | Hand check | 4 | Driven at 1280 and 1024 in both themes on the usage world, ranges switched, the sheet and the review opened, every capture described; the persona walk by hand is R5's. |

**Critique notes.** Usage was already the calmest screen (0.5.1's B3
critique took its outlines); this pass takes the last judgement colours
off plain facts (the green "▼ 32%" on cost), puts the cap levels on the
L2 grammar (red "over" was louder than a crash, though nothing stops),
and gives cost its own area. Left, with reasons: the runway rings (a
violet ring when healthy, a dim red ring at 0 % with no live session)
are the shared runway meter, AJ-E3607's requirement 2, so Accounts, the
Account page and Usage change together; the burn-down's amber projection
is a chart mark that says "runs out first", kept.

## Captures (R7): what changed in each

Gallery fixture only (the usage world plus three caps); `*-before.jpg`
at 1aa1914b4's tree, `*-after.jpg` after 9fc7115ef.

- **usage-busy-1280-{dark,light}** (the whole page, 7 days): the
  estimated cost's "▼ 32%" is the neutral chip, no longer green; the
  runway cards' App chips lost their outlines; Top sessions and Cost by
  account lost their row rules; the cost tiles, Cost by account and
  Monthly caps now sit under their own heading, "Cost and caps", set
  apart from Top sessions; each cap is a row on the caps card, not a
  card in it; Acme (81 %) and Side project (122 %, now "122% · over")
  carry the amber dot and percent with a strong-amber bar (Side project
  was a red bar); Work (27 %) has a neutral bar (was violet). The charts,
  legends and donuts are unchanged.
- **usage-busy-1024-{dark,light}**: the same at the narrow window.
- **usage-quiet-1280-{dark,light}** (24 h): the same changes on a quiet
  day; the estimated cost's "▼ 8%" is the neutral chip, no longer green
  ("▼ 5%" and "▼ 9%" were neutral already).
- **usage-wasted-1280-{dark,light}**: "Probably stuck" is ink-2 words
  after the hollow amber ring (the L2 "probably" mark) on one line, where
  the whole word was amber; a crash would show the red ✕.
- **usage-review-1280-{dark,light}**: last week's review lost the rules
  between Cost by account's rows; its figures' changes ("Same", "▼ 3%")
  were neutral before and stay so.

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at c20745269. Fixture: the usage world
(`ui/tests/visual/fixtures/usage-world.ts`: seven Apps on four Accounts,
120 days of usage, every runway state) plus three monthly caps (one
near, one over, one under; the budget seam). Captures:
`captures/*-before.jpg` (Usage over a busy week at 1280 and 1024, a
quiet 24 h, the crashed-or-stuck sheet, last week's review; both themes;
the busy and quiet weeks as the whole page).

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| U1 | A figure's change (`Delta` in `StatTile`) | the change is good or bad news for the figure | green tint (good) or amber words (bad) | over: a plain fact judged in status hues (COL-4); on every StatTile (Usage, a project's Usage, an App's page, the cost review) | the figure | one neutral chip, ▲/▼ and its words; up or down is the reader's to judge |
| U2 | A monthly cap (`BudgetCaps`) | each cap | a `Card` inside the caps card | over: box in a box (CRD-2) | — | rows on the caps card, apart by spacing |
| U3 | A cap's bar, under its amount | under 80 % | accent fill | over: the accent never marks a status (COL-6) | its percent | a neutral bar |
| U4 | A cap's bar, near or over | ≥ 80 % (Needs you warns at 80 % and 100 %) | amber bar (near), red bar (over) | over: red is L3 and nothing is stopped at a cap; the mapping's `cap` is L2 | the cap's Needs you row (another area) | L2 once per cap: the amber dot and its percent in amber, the bar `warning-strong`; `data-level=2` on the row |
| U5 | The crashed-or-stuck sheet's state (`WastedSheet`) | every row | amber words, "Crashed" too | over: a whole word loud on every row, and a crash (L3) drawn as L2 | the tile's line | the level's mark beside ink-2 words: ✕ (L3) for crashed, the hollow ring (L2, "probably") for probably stuck |
| U6 | "Show as table" and "See all" | always | outlined buttons | over (PAT-SURF-6) | — | the filled secondary control |
| U7 | A runway card's App chips | each App | outlined tags | over (PAT-SURF-6: tags are their fill) | — | the fill only |
| U8 | Cost by account, Top sessions, the review's costliest, Your Mac's rows | each row | a rule between rows | over (round 2: no row dividers) | — | spacing; the header rule stays (a rule inside an area) |
| U9 | The review's empty note | no usage that week | outlined box | over | — | one plain line |
| U10 | Runway gauges (`Gauge`, `WindowGauge`) | each window | violet ring when healthy; a dim red ring at 0 % | over (COL-6) | the window's words | **left to AJ-E3607**: the shared runway meter (Accounts, the Account page, here); its requirement 2 is this rule, so the three screens change together |
| U11 | The burn-down's projection (`BurnDown`) | it runs out before the reset | an amber dashed line | kept: a chart mark that says "runs out first" (PAT-COLOR amber, running low); excluded from the budget by role |
| K1 | Chart series, legends, donuts, the heatmap, sparklines | always | categorical colours | kept: data, not status (COL-10, proposal §b); marked `data-chart` for the budget |
| K2 | "On 1 session: 1 probably stuck — see them" | wasted spend | accent-hi link | kept: a door (PAT-DOOR), not a status |
| C1–C6 | Cards (`border-frame`, transparent); the range, split and measure segmented controls; the header's Last week's review and Prices and details (secondary); card titles with their icons (one heading per card); the cost table's head rule; the empty and reading words | always | calm | compliant | — |

Count: 23 elements (C1–C6 six): 13 over the budget (U1–U9 count as nine;
U4 two looks, U8 four lists), 1 left to its owning task (U10), 3 kept
by design, 6 already calm.

**Collapsibles on this tree** (D-117 point 3): none fold on Usage today.
"Show as table" swaps a chart for its table; "See all" opens a sheet;
the cost review is a dialog of rows. The requirement names per-Account
and per-project sections and the review's rows: none is a fold on this
tree, so there is nothing to keep; nothing is added.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic Accounts and projects), no home paths
- [x] No transcript content
