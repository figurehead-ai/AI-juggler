# Evidence manifest — AJ-E3606

Task: AJ-E3606 (Tasks, calm, E36, D-117). Status: **IN-PROGRESS**: R1 (the audit) written before any change.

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
