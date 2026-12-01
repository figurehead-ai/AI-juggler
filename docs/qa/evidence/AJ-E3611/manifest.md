# Evidence manifest — AJ-E3611

Task: AJ-E3611 (a session's pages, calm, E36, D-117). Status:
**IN-PROGRESS**: R1–R4, R6 and R7 pass; R5 (the Sonnet persona glance
and walk by hand, verified by Opus) is **PENDING** for the release walk
batch (D-137), which takes every screen pass's walk in one round. On the
screen-pass template AJ-E3606 set (audit first, calm pass, budget, axe,
critique, captures).

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements on the session page (head, chips, tabs, the conversation, the subagents tab, usage, the reply area) against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` from `AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3611 AIJ_PW_PORT=4431 pnpm --dir ui exec playwright test calm-captures`, run on a clean checkout of the tree's HEAD | every loud element listed in the audit's table form | 36 elements: 23 over the budget, 5 kept loud or tinted by design, 8 already calm; committed before the first code change | PASS | 2be54dbee | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass: the state word at its level once in the head; chips muted; the reply area's one primary; the turn marks calm; the App icon in the App tone; every collapsible kept, chevrons as D-117 point 3 | vitest `ui/src/pages/session/session-calm.test.tsx` (9: each session's level is its rail row's, `head-level.ts` on `attentionLevel()`; L2 amber words and dot on a neutral tag, a ring when worked out; L3 red words and ✕, no tint; working calm words and a still teal dot, nothing animated; ended no mark, review a quiet ✓; Go to it steps down while the question card carries the fill and ↵ still goes; a turn's "asks you" muted; a subagent's state has no tone, its hue on the glyph, Stopped calm), the rest of `src/pages/session`, `src/pages/subagents`, the terminal strip's and the processes tab's tests (209 in 41 files); the App icon keeps `.app-tone` (full colour, PAT-COLOR-4, the design system's ruling over the proposal's muted tone); no fold touched | as the requirement | 209 of 209 pass | PASS | 27ef0e3c0 | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the session-page fixtures | `ui/tests/visual/attention-budget.spec.ts` (xiii) on `fixtures/session-calm.ts` via `openSession` (`fixtures/calm-screens.ts`): working (1280, 1024), asking in the Claude app (1280, 1024), AI Juggler's own asking, stopped with an error, finished, its Usage, its Subagents unfolded (1280, 1024); both themes: the head's `data-level` = `attentionLevel()` of the row's need or state (vi), (i)–(iii) on the head and the shown tab, the head's loud words ≤ 1 at L2/L3 and 0 below, no tinted status tag, (iv) exactly the expected fill (the question card's Go to it; Resume on an ended one; none otherwise), (viii) no loud selection, (v) no endless animation in the head or the tab (the terminal's own cursor aside), (vii) every fold's chevron at rest and focused | all hold | 20 passed; a mutation run (the chip's dot pulsing again, the turn's "asks you" amber again, the head's Go to it filled again) failed the working and asking tests on the intended assertions ("an endless animation on the page"; the tab's amber words for 1 need), then the code was restored | PASS | 6ec2f1ff1 | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe, both themes | the same tests' axe on the head and on the shown tab (WCAG 2.0–2.2 A/AA, colour contrast among them) in all 10 states × 2 themes; the session pages' and subagents' galleries (`session-pages-gallery`, `subagents-gallery`, axe on every capture) on the calm pass: 50 passed; no new token pairs (the pass uses ink-2, muted, warning and danger on surface-2, the control fill, live, success and danger glyphs, all already in `contrast.spec.ts`) | 0 critical or serious | 0 in all 20 budget states and 50 gallery tests | PASS | 6ec2f1ff1 | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on a session's page: "What does this session want from you? Is anything broken? What would you press?" | scores recorded; low ones to the maintainer | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (PRINCIPLES' reviewer checklist, ≥ 4 on every line) | below, "Design critique (R6)" | ≥ 4 on every line | lowest 4 (lines 1, 3, 4, 5, 6, 9–14) | PASS | 27ef0e3c0 | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | `captures/*-{before,after}.jpg`, gallery fixture only, both themes, 1280 and 1024; each opened by eye; notes below | a note per capture pair | 8 scenes, 11 scene-sizes × 2 themes = 22 pairs, each described | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

**Performance** (the task's budget: no regression on opening a session,
AJ-E3401's budgets): the pass changes classes and adds one pure call per
head render (`instanceLevel` or `conversationLevel`: the rail's own item
for the one row, no read, no subscription); no new reads, no new lazy
chunk. No timing probe was taken.

**Not in this pass, with reasons.** The runway's bars on the side column
(K4) follow `lib/runway-look`, which AJ-E3607 is calming for every
runway; this page takes that change as it lands (the handover note: one
style, never a parallel one). The Processes tab is the Processes screen's
own view; only its page's head changed here.

## Design critique (R6)

PRINCIPLES' reviewer checklist, on the after captures (1280 and 1024,
both themes) and the round-2 mock's grammar.

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Fit | 4 | Value, flow and the change for existing users are in the usability answers; what people will notice is Working no longer pulsing and the head's Go to it no longer filled while the question card shows, both said in answer (6). |
| 2 | Prominence | 5 | The conversation (or the terminal) is the brightest area; the head's state and the question card are the only colour on an asking page; the common path (read, then Go to it) keeps its place and gains the one fill. |
| 3 | Default | 4 | Overview, as before; no choice to make. |
| 4 | Folding | 4 | Every fold kept with its chevron (a turn's work, Show earlier, Finished subagents, the subagent tree, Details, Apps that can take it over, the side column). |
| 5 | Once | 4 | A question is loud once in the head and once where you answer it (two areas); the turn's note and the rail's row are calm. "Asks you · 3 min" and "Claude asks you" say it twice on one page, kept: the head is read from any tab, the card is where the answer starts. |
| 6 | Areas | 4 | The head, the tabs, the main pane, the side column: told apart by tone; the conversation card keeps its head rule (a rule inside an area, PAT-SURF-1); no box in a box. |
| 7 | Colour | 5 | Amber only on an asking session's state and its question card; red only on a stopped-with-an-error state; teal only on dots and the subagents' ▷; chips, tags and the summary in ink-2 and muted; axe contrast clean in both themes. |
| 8 | Heading, label, value | 5 | The title in ink, the state's words in its level's colour (semibold at L2/L3, medium otherwise), facts muted, card titles ink. |
| 9 | One primary | 4 | One fill per view: the question card's Go to it, else Resume on an ended session, else the head's Go to it when a desktop session runs; a working terminal session has none (a monitoring view; its terminal is where you type). |
| 10 | Pickers and lists | 4 | Unchanged: the subagent tree pages by window (437 drawn windowed), Type and Sort pickers. |
| 11 | Doors | 4 | The App chip opens its App's page, the summary's counts open their views, the crumb opens the project (unchanged doors, calmer looks). |
| 12 | Words | 4 | "✕ 1 failed", "asks you", "Claude is working", "Ended yesterday": plain, unchanged words. |
| 13 | States | 4 | Empty and no-transcript states as before, each one quiet line; skeletons only while reading. |
| 14 | Hand check | 4 | Driven at 1280 and 1024 in both themes on the fixture (open from the rail and from a project, tabs, All, folds by keyboard in the budget test) and every capture opened and described; the persona walk by hand is R5's. |

**Critique notes.** Before, an asking page had five competing marks
(an amber chip in the head, an amber "asks you" chip on the turn, the
question card, and two filled Go to it buttons); now it has two amber
statements in two areas and one fill. A working page pulsed in three
places (the chip's dot, "Claude is working"'s three dots, a running
step); now nothing loops. The Subagents tab drew four hues in its summary
and a tinted pill on every row; now its counts are calm doors and each
state is a word with its glyph. Left as they are, with reasons: the
"Switch account…" lead keeps the accent's tint (D-143's one visible door
to switching, never filled); the switch-back and cross-back offers keep
their soft accent tint (rare, one at a time); a subagent page's diff
keeps +added green and −removed red (data).

## Captures (R7): what changed in each

Gallery fixture only (`fixtures/session-calm.ts`); `*-before.jpg` on a
clean checkout of 5724336c2's tree with the capture scenes added,
`*-after.jpg` on 6ec2f1ff1's. The rail is the same in each pair.

- **session-working-{1280,1024}-{dark,light}**: the head's "Working" is
  a neutral tag with ink-2 words and a still teal dot (before: a teal
  tint, teal words and a dot pulsing for ever); the App chip ("Claude
  Code CLI · Work Max ▾") is a filled control with a gap before its ▾,
  no outline; the terminal strip's "Live" is muted words beside its teal
  dot (before: teal words).
- **session-asking-{1280,1024}-{dark,light}** (the Claude app's session):
  the head's Go to it is a secondary button (before: filled, a second
  fill beside the question card's); the turn's "asks you" is muted words
  (before: an amber chip); your message's bubble is a neutral step, not
  the accent's tint; the agent's avatar and inline code lost their
  outlines; "Live" in the conversation's head is muted beside its teal
  dot; the head's "Asks you · 3 min" keeps amber words and its amber dot,
  now on a plain tag, and the question card keeps the page's one fill.
- **session-own-asking-1280-{dark,light}** (AI Juggler's own, in its
  terminal): the head's "Asks you · 2 h" is amber words with the amber
  dot on a neutral tag (the page's only colour besides the App's marks);
  the App chip filled; the terminal strip's "Live" muted.
- **session-crashed-1280-{dark,light}**: "Stopped with an error" is red
  words with the red ✕ on a neutral tag, its time ("yesterday") in calm
  ink (before: a red-tinted pill, all of it red); Resume stays the one
  fill; the App chip filled.
- **session-ended-1280-{dark,light}**: "Ended yesterday" was already
  calm; the App chip is a filled control; nothing else on the page was
  loud (Resume the one fill).
- **session-usage-1280-{dark,light}**: the head's Go to it is secondary
  while the question waits (the Usage tab has no fill now; its charts
  keep their colours, which are data); the head's state as above.
- **session-processes-1280-{dark,light}**: only the head changed (the
  Working tag and the App chip as in session-working); the Processes view
  is its screen's own.
- **session-subagents-{1280,1024}-{dark,light}**: the summary's "3
  running · 1 failed · 1 stopped · 1 with no recorded end" are ink-2
  doors (before: teal, red and amber words); each state is a neutral tag
  with its glyph in its hue (▷ teal, ✓ green, ✕ red) instead of tinted
  pills; the search is a filled control; the tree lost its outline, its
  header rule and its row rules (rows keep their height; hover is a
  fill); every fold keeps its chevron.

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at 5724336c2. Fixture:
`ui/tests/visual/fixtures/session-calm.ts` (the session pages' gallery
world, moved there from `session-pages-gallery.spec.ts` and
`subagents-gallery.spec.ts` so the gallery, the budget and the captures
share it): AI Juggler's own sessions (`allStatuses`: sess-2 working with
ten subagents, sess-3 asking, sess-8 stopped with an error, sess-6
finished) and three another app runs (one asking in the Claude app, a
Codex thread working, one ended). Captures, both themes: working (1280,
1024), asking in the Claude app (1280, 1024), AI Juggler's own asking,
stopped with an error, finished, the Usage tab, the Processes tab, the
Subagents tab unfolded (1280, 1024).

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| S1 | The head's state chip (`SessionChips`) | every session | tinted by tone: Working teal tint and teal words, Stopped with an error red tint and red words, Done, review it accent tint | over: a hue on L0 (Working) and L1 (review); a red tint is a block's look (COL-5), on a tag | the rail's row | one neutral tag; its level from its rail row's rule (`attentionLevel`, `head-level.ts`); words amber at L2 and red at L3 (semibold), calm ink below; the level's mark before them (the amber dot, a ring when worked out; the red ✕; a quiet ✓ at L1; a still teal dot while working; none once ended); `data-level` |
| S2 | The chip's dot while working | Working | `animate-pulse`, for ever | over: rule (v), motion is for change | — | a still teal dot |
| S3 | The head's Go to it (`GoToButton`) | a question waits (another app's session; a desktop session of AI Juggler's) | filled primary beside the question card's filled Go to it | over: 2 fills in one view, rule (iv) | the reply area's Go to it | secondary while the question waits (↵ still goes); primary again when nothing asks |
| S4 | "asks you" on the turn that asks (`ConversationTurn`) | a question waits | amber words on a chip | over: a second loud copy in the conversation's area (the reply area's card is the first) | the question card | muted words, no chip |
| S5 | The conversation's "Live" (`LastMessages`) | following a live session | teal words | over: a hue on L0 words | the head's state | muted words; the teal on its dot (which breathes 3 times on arrival, as before) |
| S6 | "Claude is working" (`LastMessages`) | working | teal words, three dots pulsing for ever | over: rule (v), and a hue on L0 words | the head's Working | ink-2 words; one teal dot that breathes as it arrives, then holds |
| S7 | A step under way (`TurnStretches`) | a turn running | teal dot pulsing for ever | over: rule (v) | — | the dot breathes as it starts, then holds |
| S8 | A failed command in a turn (`TurnStretches`: "· 1 failed", the step's "failed") | a tool call failed | red words | over: L3's colour on a step the agent goes on from | — | "✕ 1 failed" in ink-2 |
| S9 | The terminal strip's "Live" (`TerminalToolbar`) | an own session's terminal | teal words | over: a hue on L0 words | the head's state | muted words, the teal on its dot; "Reconnecting" words in ink-2 (its dot keeps the amber) |
| S10 | The App chip (`AccountMenu`) | every session | hairline outline, a hairline between its two halves | over (PAT-SURF-6) | — | a filled control (`bg-control`), its halves split by a gap of the page's tone |
| S11 | The App icon's fallback tile (`SessionAppIcon`) | no App known | hairline outline | over (PAT-SURF-1) | — | its fill only; `.app-tone` marks the icon (full colour, PAT-COLOR-4) |
| S12 | The agent's avatar on a turn | every agent turn | hairline outline | over (PAT-SURF-1) | — | its fill only |
| S13 | Your message's bubble | every turn of yours | the accent's soft tint | over: the accent is for actions and focus (COL-6) | — | a neutral step (`surface-3`) |
| S14 | A Codex turn's steps fold (`TurnWork` Steps) | a folded layout's steps | hairline outline | over (PAT-SURF-1) | — | its fill only |
| S15 | Inline code and code blocks (`Markdown`) | code in a turn | hairline outlines | over (PAT-SURF-1) | — | their fill only (a block's language caption keeps its rule inside the block) |
| S16 | "↻ picked up after restart" (`ItemHeader`) | a session re-adopted after a crash | accent chip | over: a fact (L0) in the accent | — | neutral tag |
| S17 | The resource line (`SessionResources`) | the session working the Mac hard | the whole line amber | over: a whole line loud | Home's This Mac | the figures muted, "— working your Mac hard" amber (L2), `data-level=2` |
| S18 | The Subagents summary's counts | some running, failed, stopped or with no recorded end | teal, red and amber words | over: four hues for facts in one line | the rows' states | calm ink, each still a door to its view |
| S19 | A subagent's state (`SubagentTree`, `SubagentDetail` pills) | every row | tinted pills: Running teal, Done green, Failed red, Stopped amber | over: hues on facts; a subagent's end is part of its session's work (it goes on) | — | one neutral tag; the hue on its glyph only (▷ teal, ✓ green, ✕ red; Stopped and Unknown muted) |
| S20 | The subagent tree's card, header rule and row rules | always | hairline outline and rules | over (PAT-SURF-1, no row dividers) | — | the card its surface; the header its tone; rows apart by hover and focus fills |
| S21 | The Subagents search | always | outlined input | over (PAT-SURF-6) | — | a filled control, the ring on focus |
| S22 | The Pools tab's tags (`SessionPools`) | a session in pools | a lead in the accent, a reviewer in teal, "sealed" red, "Left out of" words amber in an outlined box | over: hues on facts | — | neutral tags, ink-2 words, the box its fill |
| S23 | The Usage tab's model tags and its subagents line's icon box (`UsageTab`) | always | hairline outlines | over (PAT-SURF-1) | — | their fill only |
| K1 | The question card (`LastMessages` Bottom) | a question waits | amber "Claude asks you" with the L2 dot, the first answer filled | kept: the question's one loud copy in the conversation's area and the view's one fill; now `data-level=2` | the head's state (another area) | — |
| K2 | Resume (`ResumeButton`) | ended or stopped with an error | the view's one fill | kept (rule iv) | — | — |
| K3 | Switch account… (`SwitchAccountButton`, the column's lead) | every Overview | the accent's tint, never filled | kept: D-143's one visible door to switching | — | — |
| K4 | The runway's bars (`pages/session/Runway` on `lib/runway-look`) | measured | green when healthy, teal between | kept here: the shared runway look is AJ-E3607's (meters neutral when healthy); this page follows it, never a parallel style (the handover note) | — | — |
| K5 | Switch back and cross back offers (`HandoverSection`, `ContinueOn`) | a switch to undo | the accent's soft tint | kept: a rare offer, one at a time, never filled; not in the fixtures | — | — |
| C1–C8 | The tabs (the one selected look); the crumbs and the facts line; the side column's cards (no outlines already) and the column's toggle and slim edge (AJ-E2114, untouched); Where it runs and its Details fold; the conversation switcher's tree beside the terminal; the head's secondary actions (Watch…, Stop, Relaunch, Run in AI Juggler); the conversation card's head rule (a rule inside an area); the Processes tab (the Processes screen's own view and pass) | always | calm | compliant | — | — |

Count: 36 elements (C1–C8 eight): 23 over the budget, 5 kept by design,
8 already calm. A subagent's page (`SubagentDetail`) keeps its diff's
+added green and −removed red: data, as Usage's chart colours are.

**Collapsibles on these pages** (D-117 point 3), every one kept with
its chevron: a turn's runs of work (`last-turn-fold-toggle`) and a Codex
turn's work and steps folds; Show earlier; the conversation switcher's
"Finished subagents" fold; the subagent tree (each message's group, each
subagent with its own, ← and → from the keyboard); Where it runs'
Details; "Apps that can take it over"; and the side column itself
(AJ-E2114's toggle and slim edge, unchanged).

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic projects, Accounts and agents), no home paths
- [x] No transcript content (the conversation is the invented `session-chat` fixture)
