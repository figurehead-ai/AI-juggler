# Evidence manifest — AJ-E3606

Task: AJ-E3606 (Tasks, calm, E36, D-117). Status: **DONE**: R1–R4, R6
and R7 pass; R5 (the Sonnet persona glance and walk by hand, verified by
Opus) is **PENDING** for the release walk batch (D-137), which takes
every screen pass's walk in one round.

The screen-pass template (E36's seven requirements, in order) that the
later screens follow:

1. **Audit** (R1): the screen's loud elements in the audit's table form,
   on gallery fixtures, from before-captures taken with
   `ui/tests/visual/calm-captures.spec.ts` (`AIJ_CALM_CAPTURE=before`),
   written and committed before any change.
2. **Calm pass** (R2): tokens, levels and round 2's look; every
   collapsible and chevron kept; vitest for each changed rule.
3. **Budget** (R3): the screen's fixture added to
   `ui/tests/visual/attention-budget.spec.ts` (i)–(viii), both themes.
4. **Contrast and axe** (R4): the budget spec's axe on the screen, both
   themes, and `contrast.spec.ts` for any token pair the pass adds.
5. **Persona glance and walk** (R5): Sonnet, checked by Opus, in the
   release walk batch (D-137).
6. **Critique** (R6): PRINCIPLES' reviewer checklist, ≥ 4 on every line.
7. **Captures** (R7): `AIJ_CALM_CAPTURE=after`, each opened by eye,
   a note per capture saying what changed.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements on the Tasks screen (board, cards, filters, a task's detail) against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` from `AIJ_CALM_CAPTURE=before AIJ_PW_PORT=<free port> pnpm --dir ui exec playwright test calm-captures` | every loud element listed in the audit's table form | 29 elements: 19 over the budget, 1 layout fault, 2 kept loud by design, 6 already calm, 1 restyled; committed before the first code change | PASS | 1aa1914b4 | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass: a held change awaiting you L2 once; in review and blocked L1; done L0; cards without borders; status chips muted; filters as filled controls; every collapsible kept, chevrons as D-117 point 3 | vitest `ui/src/screens/tasks/tasks-calm.test.tsx` (7: the need is the card's one loud mark, L2, ask and launch; in review and blocked L1, nothing else amber, red or accent; no filled button on a card; the open task's one fill is the held change's, else Approve; a status is one neutral tag with its quiet mark; `taskLevel` is `attentionLevel()`'s), the rest of `src/screens/tasks` and `src/pages/tasks` (57 in 9 files); the level from the one source (`attentionLevel`, `blocked` added to its notes); the plan's folds untouched, their keys checked in R3 | as the requirement | 57 of 57 pass; the board's cards carry `data-level`, the open task's held change and session request `data-level=2` | PASS | 132de619f, b4200625a | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the Tasks fixtures | `ui/tests/visual/attention-budget.spec.ts` (xi), fixture `fixtures/tasks-calm.ts` via `fixtures/calm-screens.ts`: the board at 1280 and 1024, a task with a held change open, a task in review with none, the plan; both themes: (i)–(iii) per area, (iv) filled buttons, (v) loops, (vi) every card's level = `taskLevel()` from the fixture's needs, (vii) every plan fold's chevron at rest and focused, ← folds and → unfolds, (viii) selection never a loud fill | all hold | 10 passed; a mutation run (a card's Approve back to primary, a red-tinted status tag) failed the board, open-task and plan tests on the intended assertions, then the code was restored | PASS | bf0c9f96d | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe, both themes | the same tests' axe on `[data-testid='tasks-screen']` (WCAG 2.0–2.2 A/AA, colour contrast among them) in every state above; no new token pairs (the pass uses ink-2, muted, warning and success on the existing surfaces, already in `contrast.spec.ts`) | 0 critical or serious | 0 in all 10 states | PASS | bf0c9f96d | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on the Tasks board: "Which task needs you? Which first? Is anything broken?" | scores recorded; low ones to the maintainer | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (PRINCIPLES' reviewer checklist, ≥ 4 on every line) | below, "Design critique (R6)" | ≥ 4 on every line | lowest 4 (lines 1, 3, 4, 5, 6, 9–14) | PASS | b4200625a | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | `captures/*-{before,after}.jpg`, gallery fixture only, both themes, 1280 and 1024; each opened by eye; notes below | a note per capture pair | 5 scenes × themes = 10 pairs, each described | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

**Performance** (the task's budget: the board with 500 tasks paints in
≤ 200 ms): a one-off probe (500 tasks, five statuses, two needs; the
preview at 1280, dark) timed the click on Tasks to 100 cards drawn: 21,
20, 20 and 34 ms on reopening; the first open 329 ms, which includes
loading the screen's lazy chunk and its first reads on a cold preview.
The pass adds one read (`useTaskNeeds`, the needs list the rail and Home
already keep) and changes classes only; no before figure was taken.

## Design critique (R6)

PRINCIPLES' reviewer checklist, on the after captures (1280 and 1024,
both themes) and the round-2 mock's grammar.

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Fit | 4 | Value, flow and the change for existing users are in the usability answers; the one change people will notice is In review no longer amber, said in answer (6). |
| 2 | Prominence | 5 | The two needs are the only colour on the board; the common path (open a card) is unchanged and the cards are the brightest surface. |
| 3 | Default | 4 | Board, the last view kept; no choice to make. |
| 4 | Folding | 4 | To do, Done and Cancelled are one click away under Show:, each with its count; the plan folds per epic and story. |
| 5 | Once | 4 | Each need is loud once per area (its card on the board; its held-change card in the open task). "✓ To review" repeats the In review column's name, kept because it labels the card's two answers. |
| 6 | Areas | 4 | Filters, the board, the open task: three areas, told apart by tone (cards on the canvas, the open task on its surface), no box in a box. |
| 7 | Colour | 5 | Ink for titles, ink-2 for card lines and words, muted for labels and places, faint nowhere needed; amber only on the needs; axe contrast clean both themes. |
| 8 | Heading, label, value | 5 | The page title in ink; column names now labels (12 px capitals, the section-label tone); card titles medium ink, the brightest in each card. |
| 9 | One primary | 4 | One fill with a task open (the held change's first answer, else Approve). The board alone has none: it is a monitoring view with no single likely action; the budget allows at most one. |
| 10 | Pickers and lists | 4 | Project and Pool pickers open on Recent and groups, then All (unchanged); columns page 20 at a time. |
| 11 | Doors | 4 | A card's project and what it waits on are links; the holder's App is words (unchanged). |
| 12 | Words | 4 | "Asks you about a change", "Asks you for a session", "To review", "↑ High": plain. |
| 13 | States | 4 | Each empty column says so in one quiet line; skeletons only while reading (unchanged). |
| 14 | Hand check | 4 | Driven at 1280 and 1024 in both themes on the fixture (open, fold, keys) and every capture described; the persona walk by hand is R5's. |

**Critique notes.** The board reads as work, not alarm: before, seven
things competed (two filled Approves, accent "Waits on your review",
red "Waits on", amber "High", five tinted status pills in the plan); now
two amber "Asks you" lines carry the board. Left as they are, with
reasons: a task's history doesn't fold (short, and the requirement's
"keep" asks for no new folds); the plan's pool headings stay 15 px ink
(they are names, doors to the pool, not group labels); the open task
keeps its header rule (a rule inside an area, PAT-SURF-1).

## Captures (R7): what changed in each

Gallery fixture only (`fixtures/tasks-calm.ts`); `*-before.jpg` at
1aa1914b4's tree, `*-after.jpg` after b4200625a. The rail differs
between the pairs because another task's rail change (Needs you's flood
grouping) landed in between; it isn't this pass's.

- **tasks-board-1280-{dark,light}**: the two filled Approve buttons are
  now quiet (Approve a filled neutral control, Send back… a ghost) on a
  line under "✓ To review", which replaces the accent "Waits on your
  review"; "Waits on: Refresh…" is muted, not red; "High" is "↑ High" in
  ink-2, not amber; the two cards with a need of yours ("Split the read
  model", "Checkout copy pass") show the amber dot and "Asks you for a
  session" / "Asks you about a change", the board's only colour; cards
  lost their outlines; column heads are small-capital labels; the empty
  dashed boxes are gone; the search field is filled and sits on the
  filters' line, with Show: To do · Done · Cancelled as filled toggles on
  the next line (the search wrapped alone before).
- **tasks-board-1024-{dark,light}**: the same at the narrow window (two
  columns); the search now fits on the filters' line.
- **tasks-open-review-1280-{dark,light}**: the open task has one filled
  button, the held change's "Allow once" (before: Allow once, the
  task's Approve and the card's Approve were all filled); its status tag
  is "✓ In review" on the neutral tone, not amber; the holder box and
  the panel lost their outlines; the open card wears the selected fill.
- **tasks-open-blocked-1280-{dark,light}**: "Blocked" is a neutral tag
  with a muted clock, not a red pill; "Set ready, but it waits on …" is
  muted, not red; the section labels ("What it asks", "History") take
  the round-2 label tone.
- **tasks-plan-1280-{dark,light}**: every status tag is the neutral tone
  with its quiet mark (In progress a static teal dot, In review a ✓,
  Ready and Done none) instead of five tints; every fold keeps its
  chevron, the pointer resting on the first (it shows its hover fill).

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at c20745269. Fixture: `ui/tests/visual/fixtures/tasks-calm.ts`
(thirteen tasks on three projects' pools: three ready, one of them high;
two in progress; two in review; one blocked; two done; an epic with two
stories; one held change and one session request waiting on you).
Captures: `captures/*-before.jpg` (the board at 1280 and 1024, a task in
review open beside it, a blocked task open, the plan; both themes).

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| T1 | A card's Approve (`TaskCard`) | every card in review | filled accent button | over: 2 on the board, 3 with a task open (with the held change's Allow once) — rule (iv) | the open task's own Approve | `secondary` on the card; Send back… a ghost |
| T2 | "Waits on your review" (`TaskCard`) | in review | accent-hi words | over: the accent marks a status (COL-6); in review is L1 | the column's name | ✓ in the done hue + "To review" in muted (L1) |
| T3 | "Waits on:" and its link (`TaskCard`) | blocked | red words | over: L3's colour on an L1 fact | the column's name | muted words, the link ink-2 |
| T4 | "High" / "Urgent" (`TaskCard`, `TaskRow`) | priority high or urgent | amber semibold words | over: a plain fact in amber (COL-4) | — | "↑ High" in ink-2, medium |
| T5 | Card outline (`TaskCard`) | every card | hairline border | over (PAT-SURF-1) | — | none: the surface on the canvas; hover a fill step |
| T6 | The open card (`SELECTED_CARD`) | selected | border + inner ring | fine, but drew on the outline T5 removes | — | `SELECTED_FILL` |
| T7 | A column's empty note | empty column | dashed box | over (no dashed borders, proposal §b) | — | one muted line, no box |
| T8 | Column heads | always | 15 px semibold ink ×4–7 | over: seven ink headings in one area (COL-3) | — | `.section-label` (12 px capitals, `--color-section-label`), the count muted |
| T9 | Search field | always | outlined input | over (PAT-SURF-6) | — | a filled control (`bg-control`), the ring on focus |
| T10 | The filter bar | 1280 and 1024 | layout | fault: the search wrapped alone onto a second line | — | the search before "Show:", so the column toggles take the second line, under the filters |
| T11 | The open task's panel | a task open | hairline outline | over (PAT-SURF-1) | — | none |
| T12 | Status pills (`TaskStatus`: plan, a task, its items, its links) | every row | five tints: Ready accent, In progress teal, In review amber words, Blocked red, Done green | over: hues on L0 states; Blocked drawn L3, In review L2 | the column / the row's place | one neutral tag; a static teal dot for In progress (the rail's Working mark), ✓ in the done hue for In review (L1), a muted clock for Blocked (L1), no mark for the rest |
| T13 | "Waits on …" (`TaskRow`) | blocked | red words | over (as T3) | — | muted |
| T14 | Priority pill (`TaskView`) | not normal | amber chip | over (COL-4) | — | neutral tag with ↑ |
| T15 | "Set ready, but it waits on …" (`TaskView`) | stored status ≠ status | red words | over (L1 fact) | the status tag | muted |
| T16 | The open task's Approve (`TaskView`) | in review with a held change waiting | filled accent beside the held change's filled Allow once | over: 2 fills in one view (iv) | — | Approve `secondary` while a held change waits; the held change (L2) keeps the one fill |
| T17 | "An agent asked you for a new session…" (`TaskView`) | a session request | the whole sentence amber | over: a whole line loud | the rail's Needs you row (another area) | the L2 dot and "Asks you" in amber, the sentence in ink-2; `data-level=2` |
| T18 | Holder boxes, Send back form (`TaskView`) | a holder; sending back | hairline outline on an inset | over (PAT-SURF-1) | — | the inset fill only |
| T19 | Cancel confirm (`TaskView`) | cancelling | red-tinted box, red outline | over: a tint is L3's (COL-5) | the Cancel task button | inset fill; the danger button carries the red |
| T20 | Issue state (`TaskView`) | an issue | accent / green tag | over: a fact in status hues | — | neutral tag |
| T21 | A task's section labels (`TaskView` "What it asks", "History") | always | muted bold capitals | fine, but not round 2's label colour | — | `.section-label` |
| K1 | The held change's card (`AskCard` in `TaskView`) | a held change on the open task | amber kind line, L2 mark, first answer filled | kept: the need's one loud copy in the open task's area | the rail's Needs you row (another area) | — |
| K2 | The open task's Approve | in review, no held change | the view's one fill | kept (rule iv) | — | — |
| C1–C6 | Board/Plan segmented (`SELECTED_STRONG`); Project, Pool and Holder pickers (filled controls); "Show:" toggles (`SELECTED` when on); the plan's folds (chevron muted at rest, visible on hover and focus, ← → from the keyboard); the subtitle; the task's history lines | always | calm | compliant | — | — |

Count: 29 elements (C1–C6 six): 19 over the budget, 1 layout fault (T10),
2 kept loud by design, 6 already calm, 1 fine but restyled (T6).

**Collapsibles on this tree** (D-117 point 3): the plan's folds (every
epic and story, `tree-fold`, with ← and → from `moveInPlan`) and the
board's "Show:" column toggles. The requirement's list names columns,
pool groups and a task's events: none of them folds today (columns are
always shown, a pool group is a heading, a task's history is a short
list), so there is nothing there to keep; D-117 point 3 forbids losing a
fold, it doesn't ask for new ones.

**A need on the board** (new, the requirement's "a held change awaiting
you L2 once"): before, a card with a held change or a session request
said nothing about it on the board (only the rail and the open task
did). After, its card carries the L2 dot and "Asks you" once, with
`data-level=2`; in review and blocked cards carry `data-level=1`, the
rest `0`.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic projects and agents), no home paths
- [x] No transcript content
