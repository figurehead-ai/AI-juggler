# Evidence manifest — AJ-E3608

Task: AJ-E3608 (Usage, calm, E36, D-117). Status: **IN-PROGRESS**: R1 (the audit) written before any change.

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) (audit, calm pass,
budget, contrast and axe, persona walk, critique, captures).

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
