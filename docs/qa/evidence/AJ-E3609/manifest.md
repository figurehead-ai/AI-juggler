# Evidence manifest — AJ-E3609

Task: AJ-E3609 (History, calm; E36, D-117). Status: **IN-PROGRESS**:
R1–R4, R6 and R7 pass; R5 (the Sonnet persona glance and walk by hand,
verified by Opus) is **PENDING** for the release walk batch (D-137).

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) (audit, calm pass,
budget, contrast and axe, persona walk, critique, captures).

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements on History against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` (`AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3609 AIJ_PW_PORT=<free port> pnpm --dir ui exec playwright test calm-captures`) | every loud element listed | 14 elements: 8 to fix (seven over the budget, H3 under it), 2 kept by design, 4 calm; written from the before captures and the code before the calm pass | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass: ended sessions L0; a crash or failed switch L3 glyph and word, no fills; rows without dividers; the corner dot only the App's (root cause 6); every collapsible kept | the attention budget (xv) below asserts each part on the built screen; `ui/src/components/row/SessionRow.tsx` (the list row: the App's dot at the icon's corner, the state's mark before its words), `RowParts.tsx` (the place line names the App without a second dot), `PagedList.tsx` (`calm`: no rule, no edge), `pages/SessionsList.tsx` (the day labels, the empty line), `screens/History.tsx` (the segmented Ended and Archived, the Archived tag a fill); vitest `src/screens/history*`, `src/components/related-list`, `src/components/SessionRow`, `src/components/rail-*`, `src/components/outside-conversations` (all pass) | as the requirement | a row that stopped with an error: the red ✕ mark and "Stopped with an error" in red, no tint; ended, stopped and handed over: "Ended" in muted words, no mark; no rule between rows; the day labels a section label without a band; the corner dot the App's colour (the place line no longer repeats it). No fold exists on History (audit): nothing to keep, nothing added. A failed switch has no state on a History row on this tree (it is a step in the session's Replay and a feed story): nothing to mark here | PASS | (the calm pass commit) | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the History fixtures | `ui/tests/visual/attention-budget.spec.ts` (xv) on `HISTORY_FIXTURE` (`fixtures/calm-screens.ts`: the gallery's every-status sessions plus four from earlier days, three that stopped with an error over three days, one archived): the Ended list at 1280 and 1024 and the Archived list, both themes; (i)–(v), (viii); each row's `data-level` is `attentionLevel()`'s for its session; exactly one red word per L3 row, each its state; the L3 mark before it; the App's dot on every row; no rule between rows; the day labels without a band or rule | all hold | 6 passed; a mutation run (the list's rules put back) failed all four Ended tests on "a rule between rows", then the code was restored | PASS | (the budget commit) | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe, both themes | the same tests' axe on `[data-testid='history']` (WCAG 2.0–2.2 A/AA) at 1280 and 1024 and on the Archived list; no new token pairs (`section-label` on `surface`, `danger` and `muted` words on `surface`, `muted` on `surface-2` for the tag: all already gated) | 0 critical or serious | 0 in every state | PASS | (the budget commit) | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on History: "Which of yesterday's sessions crashed? Find the one about the webhooks." | scores recorded; low ones to the maintainer | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (≥ 4 on every line) | below, "Design critique (R6)" | ≥ 4 on every line | lowest 4 | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | `captures/*-{before,after}.jpg`, gallery fixture only, both themes, 1280 and 1024 (the Ended list as the whole page); each opened by eye | a note per capture pair | 3 scenes, 8 pairs, each described | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

**Performance** (paged as today, no regression): the pass changes classes
and moves one mark; the list still reads a page at a time
(`PagedSessions`, `sessions_page`); no read and no render added. Not timed.

**Shared on purpose.** The list row (`SessionRow`'s `list` density) and
`PagedSessions` are every page's session list (a project's, an App's, an
Account's Sessions, This Mac's, History). The corner dot, the state's mark
and the rule-less list change on all of them together (one list, one
look; the architecture standard's no per-screen branch). An App's page
shows no corner dot (its App is the page's, as its place line already
left the App out). The visual gate's baselines for those pages move with
it; the coordinator retakes them in the Docker gate.

## Design critique (R6)

PRINCIPLES' reviewer checklist, on the after captures (1280 and 1024,
both themes).

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Fit | 4 | Value and the change for existing users in the usability answers; the noticeable change is the state's dot moving off the icon's corner, said in answer (6). |
| 2 | Prominence | 5 | The titles lead; the one red thing on a page of ended sessions is the session that stopped with an error. |
| 3 | Default | 4 | Ended first, newest first, by day; the filters remember nothing they shouldn't. |
| 4 | Folding | 4 | Nothing folds on History (a list of rows); Archived behind its tab, a search's words only while searching. |
| 5 | Once | 5 | A failure says itself once per row (its mark and words); the App's colour once (the corner), no longer twice (corner and place line). |
| 6 | Areas | 4 | The head (title, the switch, search and filters) and the list, told apart by space; the days by their labels, no bands. |
| 7 | Colour | 5 | Ink titles, muted facts, the App's identity colour only on its dot; red only on L3; axe clean both themes. |
| 8 | Heading, label, value | 4 | Title 22 px, the day labels the section label's capitals, titles 14 px ink, facts 13 px muted. |
| 9 | One primary | 4 | No filled button: a reading page; Ended and Archived a segmented control. |
| 10 | Pickers and lists | 4 | Project, App and Tool pickers offer what the others leave, with counts; the list pages. |
| 11 | Doors | 4 | A row opens its session; its project opens the project. |
| 12 | Words | 4 | "Stopped with an error", "Ended", "Archived in its app": plain. |
| 13 | States | 4 | Reading (skeleton), empty, no match (with the outside-search link) and a page that can't be read, each said once (unchanged). |
| 14 | Hand check | 4 | Driven at 1280 and 1024 in both themes on the History week, searched, the Archived list opened, every capture described; the persona walk by hand is R5's. |

**Critique notes.** History was already quiet in its words; the noise was
structural: a frame and a rule around every row, a tinted band per day,
and the state's colour at the icon's corner beside the App's colour in the
place line (two dots of two meanings on one row). After the pass a row is
its App's icon with the App's dot, its title, its facts, and its state at
the end; a crash adds its red ✕ and red words. Left, with reasons: the
search box keeps its edge (every search field's look; a field is
PAT-SURF-6's filled control in the kit, a change for every search box at
once, not History's alone); "Stopped" (you stopped it) still reads
"Ended" as before (the rail's word, unchanged here).

## Captures (R7): what changed in each

Gallery fixture only (`HISTORY_FIXTURE`); `*-before.jpg` on the tree
before the calm pass, `*-after.jpg` after it.

- **history-ended-1280-{dark,light}** (the whole page): the list's frame
  edge and the rules between its rows are gone (rows apart by space on
  the list's own surface fill, which stays); the day headings "Yesterday", "Thursday, October 10",
  "Wednesday, October 9" are the section label's quiet capitals without
  the tinted band and rule; each icon's corner dot is now its App's
  colour (Work Max blue, Personal green, Fake Desk pink) where it was the
  state's (grey for ended, red for an error); the place line no longer
  draws the App's dot before its name; the three rows that stopped with
  an error lead their red words with the red ✕ mark; "Ended" stays muted;
  Ended and Archived are a segmented control (the chosen one the kit's
  strong grey step: a dark slate with white words in light, as every
  segmented control draws it) instead of an outlined pair; the rows sit a
  few pixels tighter without the rules.
- **history-ended-1024-{dark,light}**: the same at the narrow window.
- **history-search-1280-{dark,light}** ("retries"): the same row changes
  on the one title match; the scope line under the search unchanged (the
  preview's transcripts hold no match, so no words show under the row).
- **history-archived-1280-{dark,light}**: the one archived session; its
  "Archived" tag is a fill without an outline; no rule, no frame edge.

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at 6c185b54a. Fixture: `HISTORY_FIXTURE` (the
gallery's every-status sessions: ended, stopped and handed over
yesterday, two that stopped with an error, one a desktop app's crash;
plus four from earlier days: one you stopped, one finished, one that
stopped with an error, one archived). Captures: `captures/*-before.jpg`.

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| H1 | The icon's corner dot (`SessionRow` `list`) | every row | the state's colour (grey ended, red error) at the App icon's corner | over: the audit's root cause 6, the same corner dot means the App on the rail and Home, the state here | the state word at the line's end | the corner dot is the App's colour (`ProfileBadge`), as everywhere; the state's mark moves before its words |
| H2 | The App's dot in the place line | every row (where the App is shown) | an identity dot before the App's name | over: the App's colour said twice on one row once H1 carries it (root cause 5) | H1 after the fix | the place line names the App in words only |
| H3 | "Stopped with an error" | a session that stopped with an error | red semibold words, no mark | under: L3 is red words with a glyph; the colour stood alone at the line's end | its red corner dot | the level's mark (red ✕) before the red words, once per row |
| H4 | Rows' rules (`PagedList`) | between rows | a hairline rule | over (round 2: no row dividers) | — | space; `calm` on the session lists |
| H5 | The list's frame | always | a hairline edge round the list | over (round 2: no card borders) | — | `border-frame` (none; Increase Contrast gives it one) |
| H6 | Day headings | each day | a tinted band with a rule, 13 px semibold ink | over: a band per day reads as a row of its own | — | the section label (12 px capitals, `section-label`), apart by space |
| H7 | Ended and Archived | always | an outlined pair, the chosen one the soft selected | over (PAT-SURF-6: a filled track) | — | the segmented control's track (`SEGMENTED_TRACK`) and its strong step |
| H8 | "Archived", "Archived in its app" | an archived row | an outlined tag | over (PAT-SURF-6: tags are their fill) | the Archived list | the fill only |
| K1 | The search box's focus ring | on open (the search takes the keyboard) | the accent's focus edge | kept: focus, the accent's first job (PAT-SURF) |
| K2 | "Clear filters" | a filter on | accent-hi link | kept: a door, not a status |
| C1–C4 | Titles (ink), the place line (muted), "Ended" (muted, medium), the count line ("9 sessions") | always | calm | compliant | — |

Count: 14 elements: 8 to fix (H1, H2 and H4–H8 over the budget, H3
under it: an L3 said by colour alone), 2 kept by design (K1, K2), 4 calm
(C1–C4).

**Collapsibles on this tree** (D-117 point 3): none fold on History. The
requirement names day groups and a session's subagents; days are headed,
not folded, and a History row has no subagent fold (its Subagents are a
tab on its page). Nothing to keep; nothing added. (xv) still runs the
chevron check over the list, so a fold it gains keeps its chevron.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic projects and profiles), no home paths
- [x] No transcript content
