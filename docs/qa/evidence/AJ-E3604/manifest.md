# Evidence manifest — AJ-E3604

Task: AJ-E3604 (Projects, calm: the Projects screen and a project's page;
E36, D-117). Status: **IN-PROGRESS**: R1–R4, R6 and R7 pass; R5 (the
Sonnet persona glance and walk by hand, verified by Opus) is **PENDING**
for the release walk batch (D-137).

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) (audit, calm pass,
budget, contrast and axe, persona walk, critique, captures).

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements on the Projects screen and the project page (its header chips, tabs and lists) against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` (`AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3604 AIJ_PW_PORT=<free port> pnpm --dir ui exec playwright test calm-captures`) | every loud element listed | 38 elements: 24 to fix (22 over the budget, 2 at the wrong level), 8 kept by design, 6 calm; written from the before captures and the code before the calm pass | PASS | f9c70a62f | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass: state glyphs muted at L0–L1, amber or red only at L2–L3; the colour ring replaced by a neutral count; related lists without borders or dividers; one filled primary per view; every collapsible kept | the budget (xviii) below asserts each part on the built screen; `lib/project-summary.ts` (each need's level from `noticeLevel`, ordered by level), `pages/project/ProjectChips.tsx` (`NeedsLine`, `WorkingWords`), `screens/projects/ProjectRow.tsx` and `ProjectsScreen.tsx`, `pages/ProjectPage.tsx` (the facts line, the Apps card, `RoomWords`), `pages/project/Callouts.tsx`, `AgentsCard.tsx`, `Overview.tsx`, `ProjectApps.tsx`, `ProjectPool.tsx`, `pages/ProjectUsage.tsx`; vitest `src/screens/projects` (the new `projects-calm.test.tsx`, 10 tests), `src/pages/project` (`checkout.test.tsx` updated to the notes), `src/screens/nav-screens.test.tsx`, `src/components/inspector-shell.test.tsx`: 80 pass, also on a clean worktree of HEAD plus only these files | as the requirement | a row's needs one line, loud once at its highest level (L3 red ✕ and words, L2 amber dot and words), the rest muted, to review a quiet ✓; working a still teal dot; the head the same line with "N working" in neutral words; the checkout's facts and the facts line notes (L1); no rule, divider, dashed box or outlined row on either screen; New project the Projects screen's one fill, no fill on a project's page (Start first session the one on an empty project). No colour ring on this tree (the audit): nothing to replace. No fold removed (the audit's list) | PASS | 9f5c1242f | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the Projects fixtures | `ui/tests/visual/attention-budget.spec.ts` (xviii) on `PROJECTS_TYPICAL` and `PROJECTS_BUSY` (`fixtures/projects-calm.ts`): Projects typical at 1280 and 1024 and busy at 1280; ai-juggler's Overview (busy) at 1280 and 1024, billing-api's (typical) at 1280; ai-juggler's Sessions and Apps; both themes. (i)–(v), (viii); each row's `data-level` the one rule's highest over its project's needs (vi), its level's mark, one loud word per L2/L3 row, no rule (top or bottom) between rows or under the heads, no tinted tag; the head's needs said once at that level; the checkout's notes; an App's room loud only at L2/L3; Usual never the accent; no outlined row; folds' chevrons | all hold | 14 passed (one first run's start timed out waiting for the rail under load and passed alone, then all 14 in one run); mutation runs: the list's rules put back failed all six Projects tests on "a rule between rows", the working dot's pulse put back failed all six on (v); the code restored | PASS | 8dfe963c9 | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe, both themes | the same tests' axe (WCAG 2.0–2.2 A/AA) on `[data-testid='projects-screen']`, the page's head, its Overview, its Sessions panel and its Apps list; no new token pairs (`warning` and `danger` words on `surface` and `canvas`, `muted` and `ink-2` words, `muted` glyphs on `surface-2`, `ink-2` on `surface-3` for Usual: all already gated by `contrast.spec.ts`) | 0 critical or serious | 0 in every state | PASS | 8dfe963c9 | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on Projects: "Which project has a stuck session? Open it: what's not committed there?" | scores recorded; low ones to the maintainer | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (≥ 4 on every line) | below, "Design critique (R6)" | ≥ 4 on every line | lowest 4 | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | `captures/*-{before,after}.jpg`, gallery fixtures only, both themes, 1280 and 1024; each opened by eye (Opus opened 10 of the 32, a Sonnet pass opened all 32 and described each pair; its findings checked and answered below) | a note per capture pair | 8 scenes, 16 pairs, each described | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

**Performance** (no regression on the Projects screen's first paint):
the pass changes classes and words; the needs' levels are read from the
rows `useBackendNeeds` already holds (one `noticeLevel` per row, in the
same `needsByProject` pass); no read, poll or render added. Not timed.

**Shared on purpose.** `NeedsLine` is the Projects row's and the page
head's one way to say a project's needs (one look, one rule). The
`CheckoutCallout` notes and the Apps card are the Overview's alone. The
visual gate's baselines for Projects and project pages move with it; the
coordinator retakes them in the Docker gate.

## Design critique (R6)

PRINCIPLES' reviewer checklist, on the after captures (1280 and 1024,
both themes).

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Fit | 4 | Value and the change for existing users in the usability answers; the noticeable changes (pills gone, amber notes quiet) said in answer (6). |
| 2 | Prominence | 5 | On twelve projects the eye lands on the one or three loud rows: the stuck project on a typical day is the only colour in the list besides the project marks and New project. |
| 3 | Default | 4 | Most recently worked first, search on top; the page opens on its Overview. Unchanged. |
| 4 | Folding | 4 | Nothing folds on Projects (a flat list); the Overview keeps Every move's fold; the checkout's actions only beside the note that needs them. |
| 5 | Once | 4 | A project's needs loud once per row and once in the head; the most pressing need carries the level, the rest are quiet words. "15 files not committed" still shows in the facts line and in the checkout (both quiet now; one is the header's summary, one the card with its action). |
| 6 | Areas | 4 | The head, the column heads and the list told apart by space and type, no rules; on the page, the cards on their tone with nothing boxed inside them. |
| 7 | Colour | 4 | Amber and red only on needs at L2/L3 and an App out under live work; the marks' identity colours and the charts' data colours stay; axe clean both themes. The project marks are still the most colourful thing on a quiet page (identity, kept). |
| 8 | Heading, label, value | 4 | Page title 22 px, quiet column heads (meta, muted), names 14 px semibold ink, facts in body ink or muted. |
| 9 | One primary | 5 | New project the one fill on Projects; none on a project's page (Open in Finder and New session here secondary), Start first session the one on an empty project. |
| 10 | Pickers and lists | 4 | The list pages (40 at a time); the search narrows by name or folder; the Sessions tab's filters offer only what narrows. |
| 11 | Doors | 4 | A row opens its project; the head's facts open the rules sheet; each note has its action; Open sessions › All sessions. |
| 12 | Words | 4 | "1 stuck", "1 asks you", "1 failed", "Nothing waiting", "Out": plain. |
| 13 | States | 4 | Loading rows, empty, no match, a project with no sessions, a moved folder (row note, page banner): each said once, the empty lines without a box. |
| 14 | Hand check | 4 | Driven at 1280 and 1024 in both themes on both days, each page and tab captured and described; the persona walk by hand is R5's. |

**Critique notes.** The Projects screen's noise was a pill per kind of
need (two or three tinted pills on a busy row, a limit with room in red
while the rail drew it amber), a pulsing dot and rules on every row; the
page added amber notes in its facts line and its checkout, a teal pill
for working, green tiles for what is fine, and outlined rows inside
cards. After the pass a busy row says "✕ 1 failed · 1 stuck" with one
loud word, a quiet day is grey but for the stuck project, and the
checkout reads as three facts with their buttons.

The Sonnet pass's findings, answered: (1) storefront's "1 at its limit"
is muted on its row while the rail shows "Limit reached" amber: by
design, the row's loud word is its most pressing need ("1 asks you"),
the budget's rule 4 (a count takes the colour of its highest level);
the rail and Home are each need's loud copy. (2) "1 stuck" muted beside
"✕ 1 failed" in ai-juggler's head and row, amber on the Open sessions
row: the same rule; the Open sessions list is its own area (K6). (3) A
failure said in the head and on its Sessions row: two areas, once each.
(4) "1 session · 1 wo…" and the Apps card's launch names truncate at
1024 as before the pass (not this pass's; their titles carry the whole
words).

Left, with reasons: the search box keeps its edge (every search field's
look, as History left it); the shared session rows' words ("Probably
stuck" on the rail and Open sessions, "1 stuck" on a row) differ as
before, since a notice carries no "probably" for the row to read (a
backend fact, not this pass's); the files-not-committed fact said in two
places, each quiet.

## Captures (R7): what changed in each

Gallery fixtures only (`PROJECTS_TYPICAL`, `PROJECTS_BUSY`);
`*-before.jpg` on the tree before the calm pass, `*-after.jpg` after it.

- **projects-typical-{1280,1024}-{dark,light}** (the whole page): the
  rule under the column heads and the rules between the rows are gone
  (the list a little shorter); billing-api's amber "1 stuck" pill is an
  amber dot and amber "1 stuck" words, the one colour in the Needs you
  column; ai-juggler's and sacrificial's working dots no longer pulse
  (a still teal dot); everything else unchanged (sacrificial's "1
  session · 1 wo…" truncates at 1024 as before).
- **projects-busy-1280-{dark,light}**: ai-juggler's red "1 failed" and
  amber "1 stuck" pills are the red ✕ and red "1 failed" then muted "·
  1 stuck"; sacrificial's red pill the red ✕ and words; storefront's
  amber "1 asks you" and red "1 at its limit" pills an amber dot and
  amber "1 asks you" then muted "· 1 at its limit" (a limit with room
  is L2, no longer red); old-prototype's "folder missing" no longer red
  (ink-2, truncated as before); no rules.
- **project-busy-{1280,1024}-{dark,light}** (ai-juggler's Overview,
  the whole page): the head's three pills are "✕ 1 failed" (red), "· 1
  stuck" (muted) and a still teal dot with "2 working" (muted); "15
  files not committed" and "1 rules file differs" in the facts line in
  ink-2 (the rules link keeps its dotted underline); the checkout's two
  notes lose their amber dots and amber glyph tiles (neutral tiles,
  muted glyphs), the rule between them is gone, Open in editor and
  Compare… are the kit's secondary buttons (a little smaller), the
  rules note's line now fits on one line; the Apps card's launch rows
  lose their outline, Usual is a grey tag (was violet), Personal's "0%
  left" in amber is "Out" in red (it is out with its sessions live);
  the Agents card's three doors lose their outline; the page is a
  little shorter. Activity, Who did the work, Open sessions and How this
  work travelled unchanged (Every move's switch cards are SwitchGraph's,
  not this pass's).
- **project-typical-1280-{dark,light}** (billing-api's Overview): the
  head's amber pill is the amber dot and "1 stuck"; "1 rules file
  differs" in ink-2; the checkout's "Not a git checkout" tile neutral
  (was green) and the rules note without its amber dot or the rule
  above it; Usual grey, launch rows and the Agents doors without an
  outline.
- **project-sessions-1280-{dark,light}**: the head as in project-busy;
  the Sessions list unchanged (the shared row, AJ-E3609's).
- **project-apps-1280-{dark,light}**: the head as in project-busy; the
  Apps list without its edge (the row on the surface's tone).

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
