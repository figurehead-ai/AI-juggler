# Evidence manifest — AJ-E3604

Task: AJ-E3604 (Projects, calm: the Projects screen and a project's page;
E36, D-117). Status: **IN-PROGRESS**: the audit (R1) and the before
captures are written; the calm pass, its budget and the rest follow.

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) (audit, calm pass,
budget, contrast and axe, persona walk, critique, captures).

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements on the Projects screen and the project page against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` (`AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3604 AIJ_PW_PORT=<free port> pnpm --dir ui exec playwright test calm-captures`) | every loud element listed | 38 elements: 24 to fix, 8 kept by design, 6 calm | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at b9e5fcb86. Fixtures: `PROJECTS_TYPICAL` and
`PROJECTS_BUSY` (`ui/tests/visual/fixtures/projects-calm.ts`: twelve
projects; typical: billing-api with a stuck session, ai-juggler working
with one finished, sacrificial's desktop app working; busy: the gallery's
every-status sessions (ai-juggler stuck, stopped with an error and
working; storefront asking and at its limit; sacrificial's desktop app
crashed) beside nine quiet projects, old-prototype's folder moved;
ai-juggler's checkout 15 files not committed, 2 ahead, a rules file that
differs). Captures: `captures/*-before.jpg`. Written from the before
captures and the code before the calm pass.

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| P1 | A row's needs (`ProjectRow`, `needChips` → `Pill`) | a project with needs | one tinted pill per kind: amber fill for asks and stuck, red fill for failed **and for a limit** | over: fills for L2 (budget rule 2), two or three loud pills on one row, and "at its limit" red where the one rule says L2 (a limit with somewhere to continue; the rail draws it amber) | the rail's Needs you rows | one line (`NeedsLine`): the most pressing need at its level once (the amber dot and words, or the red ✕ and words), the rest in muted words; levels from `noticeLevel` |
| P2 | "1 to review" | work done to review | an accent pill | over: L1 in the accent (the accent is for actions) | the rail's review row | a note: a quiet ✓ and muted words |
| P3 | The working dot in Sessions | something works there | a teal dot, `animate-pulse` (infinite) | over: nothing loops (rule v) | the rail's working rows | still |
| P4 | "· folder missing" | a project whose folder moved | red words in the folder line | over: red (L3) for a fact nothing waits on; the page's banner is its loud copy and the rail says "moved" in muted words | the page's banner | a note, ink-2 words |
| P5 | The column heads (`ProjectRowsHead`) | wide | a hairline rule under them | over (round 2: no rules) | — | space |
| P6 | The rows (`projects-list`) | always | `divide-y` rules | over (no row dividers) | — | space |
| P7 | The empty line | no projects, or none match | a dashed box | over (no dashed borders) | — | the line without a box |
| P8 | The page head's needs (`ProjectChips`) | a project with needs | the same tinted pills as P1 | over (as P1: "1 failed" red fill, "1 stuck" amber fill side by side) | the rail, its row | `NeedsLine`, once |
| P9 | "2 working" in the head | something works | a teal (`live`) pill | over: L0 in a status fill | Open sessions tile | neutral words with the still teal dot |
| P10 | "· 15 files not committed" in the facts line | uncommitted files | amber words | over: uncommitted is a note (L1, `attentionLevel`'s NOTES) | the checkout's note | ink-2 words |
| P11 | "1 rules file differs" in the facts line | rules differ | an amber dotted link | over: a note (nothing waits; one tool works from other rules) | the checkout's note | ink-2 link |
| P12 | The checkout's notes (`CheckoutCallout` `Item`) | uncommitted, shared checkout, rules differ | an amber glyph tile and the L2 amber dot by the title | over: an L1 note drawn as L2 | the facts line | a neutral tile with its quiet glyph, the title semibold ink, no mark |
| P13 | "Everything is committed", "Not a git checkout", "Rules in sync" | as it should be | a green (`success-soft`) tile with a green glyph | over: an L0 fact in a hue fill | — | the neutral tile, the title medium ink |
| P14 | Between the checkout's items | always | hairline rules | over | — | space |
| P15 | Open in editor, Copy its path, Compare… | a note's action | a hand-made outlined button | over (PAT-SURF-6: the kit's filled secondary) | — | `Button` `secondary` |
| P16 | The Apps card's launch rows | launch settings | outlined rows with an accent edge on hover | over (no box in a box) | — | the row's tone, `surface-3` on hover |
| P17 | "Usual" | the App usually used here | an accent (violet) tag | over: a fact in the accent | — | a neutral tag |
| P18 | "N% left" on a launch row | a room reading | amber at 25 % or less whatever runs there ("0% left" amber while Personal's sessions are live, where the room rule says L3) | wrong level: low room nothing live depends on is a note; out under live work is L3 | the Accounts card | the room's level in its words (AJ-E1550, `roomTone`): muted at L0–L1, amber at L2, red and "Out" at L3 |
| P19 | The Agents card's doors | always | outlined rows | over (box in a box) | — | the row's tone |
| P20 | The Checkouts card's rows | several checkouts | `divide-y` rules | over | — | space |
| P21 | How this work travelled, empty | no work in 30 days | a dashed box | over | — | the line without a box |
| P22 | The Apps tab's list | always | a hairline edge round it | over (round 2: no card borders) | — | the surface's tone |
| P23 | The Usage tab, empty | no usage | a dashed box | over | — | the line without a box |
| P24 | The Pools tab's Waits on you | agents' needs | rules between rows | over | — | space |
| K1 | New project | always | the filled primary | kept: the view's one fill | — | — |
| K2 | The search box | always | a hairline edge, the accent focus edge | kept: every search field's look (History kept it too; a change for every search box at once is the kit's) | — | — |
| K3 | The project's mark | always | its colour tile with letters or its icon | kept: identity (D-25), one per row | — | — |
| K4 | "All sessions ›", "Clear filters" | always / a filter on | accent-hi links | kept: doors, not states | — | — |
| K5 | Activity, Who did the work, How this work travelled | data | the charts' series colours | kept: data, not status (AJ-E3608's rule) | — | — |
| K6 | Open sessions and the Sessions tab (`PagedSessions`, the shared row) | a need there | its row's mark and words ("Probably stuck" amber with its ring) | kept: calmed by AJ-E3609, loud once in its own area | the head's needs line (another area) | — |
| K7 | The missing-folder banner (`MissingBanner`) | the folder moved | the L3 ✕ with ink words on the tone, Relocate… | kept: 0.5.1 F84's calm need card, the folder's one loud copy | — | — |
| K8 | "Open the pool ›"'s spinner | until the pool is read | a spin | kept: only while reading (it ends), not a loop at rest | — | — |
| C1–C6 | Names (ink), folders and times (muted), "Nothing waiting" (muted), the counts (ink, muted at none), tokens (ink), the tiles' figures and their neutral change chip | always | calm | compliant | — | — |

Count: 38 elements: 24 to fix (P1–P24: 22 over the budget, P1's limit
and P18 at the wrong level), 8 kept by design (K1–K8), 6 calm (C1–C6).

**The colour ring** (requirement 2: "the project's colour ring replaced by
a neutral count"): none on this tree. It was the rail's project lens
header (the audit's R28), and AJ-E3603 replaced it with the head's
needs count; neither the Projects screen nor a project's page draws one
(the head's mark is the project's own identity tile, K3). Nothing to
replace here.

**Collapsibles on this tree** (D-117 point 3): the Projects screen has no
fold (a flat list; the "project groups" the requirement names are the
rail's project lens, AJ-E3603's); a project's Sessions list heads its
sections (Needs you, Working, Last 7 days) without folding them, and its
rows unfold no subagents (a session's Subagents is a tab on its page);
the Overview keeps "Every move, with resume and export" (its chevron);
the Pools tab's member rows keep theirs. Nothing is removed; (xviii) runs
the chevron check over each area, so a fold any of them gains keeps its
chevron.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic projects and profiles), no home paths
- [x] No transcript content
