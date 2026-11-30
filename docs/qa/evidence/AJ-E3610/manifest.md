# Evidence manifest — AJ-E3610

Task: AJ-E3610 (This Mac, calm: This Mac, Processes and your Macs; E36,
D-117). Status: **IN-PROGRESS**: R1–R4, R6 and R7 pass; R5 (the Sonnet
persona glance and walk by hand, verified by Opus) is **PENDING** for the
release walk batch (D-137).

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) (audit, calm pass,
budget, contrast and axe, persona walk, critique, captures).

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements on This Mac, Processes, Cleanup and the Macs (Fleet) screen against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` (`AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3610 AIJ_PW_PORT=<free port> pnpm --dir ui exec playwright test calm-captures`) | every loud element listed | 38 elements: 24 to fix, 4 kept by design, 10 calm; written from the before captures and the code before the calm pass. Cleanup is Processes' Needs you view since AJ-E2404 (no screen of its own) | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass: "Plenty of room" a faint static dot with muted text; warning pressure L2, critical L3; leftovers L1 (L2 when heavy); gauges neutral until a threshold; Fleet chips muted; every collapsible kept | vitest `ui/src/lib/this-mac-calm.test.ts` (5: the Mac's levels are the attention scale's and the one rule's for `room`; a gauge takes a level only from its own reason; a process state's level and glyph hue), with `src/components/this-mac*`, `src/screens/this-mac-page`, `src/pages/machine`, `src/machine-state-agreement`, `src/room-means`, `src/screens/processes*`, `src/components/processes-tab`, `src/lib/process-states`, `src/components/fleet*`, `src/components/controls` (all pass); the budget (xvi) on the built screens | as the requirement | plenty: a faint, still glyph, quiet words on the head and the state line; tight: the amber ▲ and amber words on the head (L2); under pressure: the red ■ and red words (L3); the Processor and Swap gauges neutral, their own reason's strong step past a threshold; the memory gauge in greys and stripes (the accent gone); the heavy figure amber once, under "Working your Mac hard"; left behind a note (L1) everywhere, its glyph quiet; a stop that didn't take L3 (its tally's red ✕ and words); your Macs' connection and sync tags neutral with their glyph, a diverged sync the one amber tag; the two hand-made switches replaced by the kit's `SwitchBox`. Every fold kept: What's using it's tool groups, Other apps and macOS, When does it turn tight, What it means, the process tree's rows, your Macs' Details | PASS | (the calm pass commit) | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the This Mac fixtures (calm, warning, critical) | `ui/tests/visual/attention-budget.spec.ts` (xvi), fixtures in `fixtures/calm-screens.ts` (`openThisMac` calm/warning/critical on the preview's readings, `openProcesses`, `openMacs` paired/none): This Mac calm and warning at 1280 and 1024, critical at 1280, its Processes tab, the Processes page at 1280 and 1024, your Macs paired at 1280 and 1024 and none; both themes; (i)–(v), (viii), the head's and the state line's `data-level` per day, the gauges' level per day, no memory part in a status hue or the accent, the heavy figure loud once, Processes' rows with no loud words and each glyph's hue, "didn't stop" the one loud tally, your Macs' tags neutral and the notes without an edge, every fold's chevron | all hold | 22 passed; a mutation run (the heavy figure amber in its group too; the memory gauge's AI tools in the accent; a degraded link's glyph amber) failed the warning, calm and paired tests on the intended assertions, then the code was restored | PASS | (the budget commit) | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe, both themes | the same tests' axe on `[data-testid='this-mac-page']`, `[data-testid='processes-page']` and `[data-testid='fleet-screen']` (WCAG 2.0–2.2 A/AA) in every state above; no new token pairs (the strong steps as bars were validated in AJ-E1550; `ink-2` as a meter part is a graphic on `surface-3`, 3:1 or better both themes; words and glyphs on tokens already gated) | 0 critical or serious | 0 in every state | PASS | (the budget commit) | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on This Mac, Processes and your Macs: "Is my Mac all right? What is holding the memory? What did my sessions leave running?" | scores recorded; low ones to the maintainer | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (≥ 4 on every line) | below, "Design critique (R6)" | ≥ 4 on every line | lowest 4 | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | `captures/*-{before,after}.jpg`, gallery fixture only, both themes, 1280 and 1024 (This Mac, Processes and your Macs as the whole page); each opened by eye | a note per capture pair | 8 scenes, 24 pairs, each described | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

**Performance** (no regression; no added polling): the pass changes
classes, reads the Mac's reasons it already holds for two gauges
(`reasonLevel`) and a level per process state from a table; no read, no
timer, no render added. Not timed.

**Levels, as built.** The Mac: plenty L0, getting tight L2, under
pressure L3, as the top bar's dot already drew them and as
`attentionLevel()` places `room` (critical L3, else L2). Leftovers: L1,
the one rule's (`leftovers`); R2's "L2 when heavy" holds through the
heavy rule: a process left behind that works the Mac hard is a heavy
session (L2, "Working your Mac hard"), and the backend's count only knows
those two rules (a third, UI-only, would split the count from its mirror,
`features/notifications/centre.rs`). A stop that didn't take: L3 (AI
Juggler's own action failed and only you can end the process, as a switch
that failed is). A note's glyph is quiet (D-117's L1: a quiet glyph beside
neutral text; the budget holds a note's glyph to it).

**Shared on purpose.** The process state vocabulary (`process-states.ts`,
`StateChip`) is every process table's: This Mac's Processes tab, a
session's and an App's Processes tab change with the page. The segmented
track (`SEGMENTED_TRACK`, now the kit's one source) draws Processes'
views and History's Ended and Archived as Segmented does.

**Found, not fixed here (left to its owner).** Under pressure the rail's
Needs you row for the Mac draws the L2 mark while the top bar's dot and
This Mac draw L3: `noticeLevel()` never passes the `room` notice's
`critical` fact (the backend's `LevelFacts.critical`), so every room
notice is L2 in the window. The fix needs the notice to carry the fact
(a Rust change to the notice's facts) and is the rail's and Needs you's
(AJ-E3602, AJ-E3603); reported to the coordinator.

## Design critique (R6)

PRINCIPLES' reviewer checklist, on the after captures (1280 and 1024,
both themes).

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Fit | 4 | Value and the change for existing users in the usability answers; the noticeable changes (calm no longer green, the gauge part no longer violet, left behind no longer amber) said in answer (6). |
| 2 | Prominence | 5 | A calm Mac shows nothing coloured; when tight, the eye lands on the ▲ line, the gauge that crossed and the one heavy figure, in that order. |
| 3 | Default | 4 | The Overview first; Processes opens on what needs you; nothing to set up. |
| 4 | Folding | 4 | Tool groups folded but AI Juggler's; Other apps, When does it turn tight and What it means behind their chevrons; the process tree folds by row. |
| 5 | Once | 5 | The Mac's level once per area (head words, the state line's glyph); the heavy figure once (was twice); left behind once as a note; "didn't stop" once on its tally, its row a glyph. |
| 6 | Areas | 4 | Now and What's using it as two columns at 1280, the cards apart by tone without edges; Processes' tallies, views, table and rules told apart by space. |
| 7 | Colour | 5 | Greys for the running picture; amber and red only where the Mac or a stop needs you; identity hues only on marks; the accent only on the one Add a machine… and the kit's switches; axe clean both themes. |
| 8 | Heading, label, value | 4 | Titles 22 px, section titles 15 px, figures 28 px ink, labels muted. |
| 9 | One primary | 4 | No filled button on This Mac or Processes (reading and acting on rows); Add a machine… the one fill on your Macs. |
| 10 | Pickers and lists | 4 | The process table pages by scroll (virtual rows); Filters a picker panel; views a segmented track. |
| 11 | Doors | 4 | A session in What's using it opens it; See what's using it lands on the list; Clean up opens Processes' Needs you. |
| 12 | Words | 4 | "Plenty of room", "Getting tight", "didn't stop", "Left behind": plain. "Needs you" as Processes' first view name also holds notes (left behind), see below. |
| 13 | States | 4 | Measuring, no tools, nothing left behind, nothing needs you, no Mac paired: each said once (unchanged). |
| 14 | Hand check | 4 | Driven at 1280 and 1024 in both themes on calm, warning and critical, the Processes tab and page, the Needs you view, your Macs with three peers and none; every capture described; the persona walk by hand is R5's. |

**Critique notes.** The page was calm in structure already; it shouted in
colour: green for "fine", violet on the AI tools' share, amber on every
left-behind row and on the heavy figure twice, a teal word on every
working process, an amber count chip on a tab, and two hand-made switches
beside the kit's. After the pass grey means fine, and colour arrives with
a threshold: the line that says the level, the gauge whose reason crossed
it, the one heavy figure, the one stop that failed. Left, with reasons:
Processes' first view is called "Needs you" while it also lists notes
(left behind, L1) and its count (8) is not the shared Needs you count
(L2 and L3): a words change across the view, its empty line, the top
bar's link and their tests, flagged for AJ-E3617's words pass rather
than renamed in a colour pass; the rail's L2 Mac row under pressure (see
"Found, not fixed here"); AJ-E3607 draws a note's glyph (Out with nothing
running) in its hue, this pass keeps a note's glyph quiet as D-117 words
L1 and the budget's rule (i) counts a coloured glyph that is text: the
two should agree in AJ-E3617's walk.

## Captures (R7): what changed in each

Gallery fixture only (the preview's every-status fixture with its
machine readings: plenty, tight with a heavy session and two processes
left behind, under pressure; the made-up Mac's processes; three paired
Macs); `*-before.jpg` on the tree before the calm pass, `*-after.jpg`
after it.

- **this-mac-calm-1280-{dark,light}** (the whole page): the head's
  "Plenty of room" is quiet muted words, no longer green; the state
  line's dot is the faint grey (light theme's faint is a mid-dark grey),
  no longer green; the memory gauge's AI
  tools part is the strong grey step (was violet) beside the other apps'
  mid grey; the cards and What's using it lost their edges and the rules
  between the tool groups (apart by space).
- **this-mac-calm-1024-{dark,light}**: the same in one column.
- **this-mac-warning-1280-{dark,light}**: "Getting tight" stays amber on
  the head and its ▲ amber; the Swap gauge is the strong amber step (its
  reason, a growing swap, is tight), the Processor gauge stays grey (64 %,
  no reason of its own); the memory gauge's AI tools part grey; the heavy
  session's 3.0 GB is ink in its tool group and amber only under
  "Working your Mac hard"; no edges, no rules.
- **this-mac-warning-1024-{dark,light}**: the same in one column.
- **this-mac-critical-1280-{dark,light}**: "Under pressure" red on the
  head with its red ■; Swap the strong red step (its reason at
  pressure), Processor the strong amber step (its reason tight); the
  heavy figure amber once; no edges, no rules.
- **this-mac-processes-1280-{dark,light}**: This Mac's Processes tab: the
  views are a segmented track (the chosen one the strong grey step), the
  "Needs you" count plain (was an amber chip); every row's state words in
  ink-2, the glyph carries the hue: left behind a quiet ⚠ (was amber
  words and glyph), working a teal ▷ (was teal words), didn't stop a red
  ✕; no rules between rows; the table without an edge.
- **processes-1280-{dark,light}** (the whole page): the tallies' figures
  in ink ("7" was amber, "1" red), the tally cards without an edge; "didn't stop" carries the red ✕ and
  red words, the one loud tally; the rest as the tab above; Automatic
  cleanup: the kit's switches, no edges on the per-App boxes.
- **processes-1024-{dark,light}**: the same at the narrow window; the
  segmented views are narrower, so the search and Filters now fit on
  their row (they wrapped to a row of their own), the page about 50 px
  shorter.
- **processes-attention-1280-{dark,light}**: the Needs you view: the
  same changes on its rows.
- **macs-1280-{dark,light}** (the whole page): "Beta" a neutral tag (was
  violet); the Link switch the kit's; the degraded and offline notes on
  the surface's tone without an edge (the degraded one had an amber
  edge), their glyphs quiet; each Mac's name and fingerprint on a line of
  their own (the fingerprint wrapped into a column of four-letter groups
  beside the chips); no rules between the Macs; "Connected" a neutral
  tag with a green ●, "Synced" and "Nothing queued" neutral with their ✓
  glyph (were green tags);
  "Degraded" neutral with a quiet ◐ (was amber); "Find your Macs…" a
  filled control with a neutral "Cloud" (was an outlined box with a
  violet tag).
- **macs-1024-{dark,light}**: the same in one column; at 1024 before,
  Studio's fingerprint wrapped to eight lines. Its row's Unpair… still
  wraps to a second line at 1024 (as before: the row holds seven
  controls).
- **macs-none-1280-{dark,light}**: "Beta" and "Cloud" neutral, the Link
  switch the kit's, the cloud link filled; the pairing picture unchanged.

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at 6c185b54a. Fixtures: as R7's. Captures:
`captures/*-before.jpg`.

**This Mac**

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| M1 | The head's state words (`ThisMacPage` facts) | plenty | green words (`text-success`) | over: normal is grey (ISA-101, proposal H1) | the state line | muted words at L0; amber at L2, red at L3 (kept) |
| M2 | The state line's glyph (`MachineState`) | plenty | a green ● | over: as M1 | the head | the faint grey ● at L0; ▲ amber, ■ red kept |
| M3 | The memory gauge's AI tools part | AI tools running | the accent (violet) | over: the accent never marks data or status (COL-6) | its legend | the strong grey step (`ink-2`); the other parts grey and stripes |
| M4 | The Processor and Swap gauges | always | a faint fill, whatever the reading | under: R2 wants a gauge to take its level past its threshold | the state line's reasons | neutral, then its own reason's strong step (`warning-strong`, `danger-strong`) |
| M5 | The heavy figure (`TreeRow`) | a heavy session | amber semibold, in its tool group and again under "Working your Mac hard" | over: twice on one page | the rail's heavy row (another area) | amber once, under "Working your Mac hard" (L2), ink in its group |
| M6 | Cards and the What's using it box | always | a hairline edge | over (round 2: no card borders) | — | `border-frame` |
| M7 | Rules between tool groups, trees and other apps | always | hairlines | over (round 2: no row dividers) | — | space |
| K1 | "Kept awake" dot | sessions working | a teal dot | kept: teal is working (PAT-COLOR), a small mark beside its words |
| K2 | Pressure note and What it means | macOS reports pressure | muted words and a fold | kept: the explanation, quiet |
| C1–C5 | Titles, figures (ink), "Left behind" (muted words, Clean up secondary), alerts (ink, a secondary See what's using it), the AI Juggler card | — | calm | compliant | — |

**Processes (and Cleanup, its Needs you view)**

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| P1 | Tallies' figures | non-zero | "to clean up" amber, "didn't stop" red, 28 px | over: a big coloured figure for a note (left behind) | the rows | figures in ink; only a non-zero L2/L3 tally loud, on its label with its mark (didn't stop, L3) |
| P2 | The views' count on Needs you | non-zero | an amber chip (`bg-warning-soft`) | over: an amber fill (rule ii), and the count holds notes | the tallies | a plain count |
| P3 | A row's state (`StateChip`) | left behind, working, didn't stop, picked up | the whole chip in amber, teal, red or the accent | over: a loud word on every row; the accent on a state | the tallies | neutral words, the hue on the glyph; a note's glyph quiet; picked up neutral |
| P4 | The views' strip | always | an outlined strip, the soft selected | over (PAT-SURF-6) | — | the segmented track and its strong step |
| P5 | Table rules and edge | always | a rule under every row, a hairline edge | over (round 2) | — | the head's rule kept, rows apart by their hover fill and height |
| P6 | Automatic cleanup's switches | always | hand-made buttons, the accent fill on | over: a filled accent button each (rule iv), and not the kit's switch | — | the kit's `SwitchBox` (TGL-1) |
| P7 | Automatic cleanup's boxes | always | an edge per App box inside the card | over (CRD-2: no box in a box with edges) | — | the fill only |
| P8 | "Paused for every app." | paused | amber words | over: your own choice, a note | the Pause button | ink-2 words |
| P9 | Cleanup history's "still held" | a port still held after a stop | amber words in a past record | over: a plain fact (COL-4) | — | ink-2 words; the table's row rules removed |
| K3 | "Held after a restart…" | cleanup held | amber words | kept: it waits on you (L2); now with its mark |
| C6–C8 | Names, figures, the zombie explanation | — | calm | compliant | — |

**Your Macs (Fleet)**

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| F1 | "Beta" and "Cloud" | always | violet tags | over: the accent on a label (COL-6) | — | neutral tags |
| F2 | Connection tag | connected, degraded | a green or amber tag | over: normal in green; a note in amber | the degraded note | neutral words; a green ● when connected, a quiet ◐ when degraded |
| F3 | Sync tag | synced, queued | a green or amber tag | over: as F2 | — | neutral with ✓ or ⇡; diverged stays the amber tag (L2) |
| F4 | Degraded and offline notes | a peer degraded or offline | an amber or hairline edge | over (round 2: no bright borders) | the row's tag | the surface's tone, no edge, the glyph quiet |
| F5 | The Link switch | always | a hand-made button, the accent fill on | over: as P6 | — | the kit's `SwitchBox` |
| F6 | Rules between the Macs | always | `divide-y` | over (round 2) | — | space |
| F7 | A Mac's fingerprint | chips beside it | wraps to a column (8 lines at 1024) | a layout fault | — | the name and fingerprint on a line of their own |
| F8 | "Find your Macs…" | no account discovery shown | an outlined box | over (PAT-SURF-6) | — | a filled control |
| K4 | Error card | Link failed | the danger tint | kept: a failure, one block |
| C9–C10 | This Mac's card, the pairing picture | — | calm | compliant | — |

Count: 38 elements: 24 to fix (M1–M7, P1–P9, F1–F8: M4 under the
budget, F7 a layout fault, the rest over), 4 kept by design (K1–K4), 10
calm (C1–C10).

**Collapsibles on this tree** (D-117 point 3), all kept: What's using
it's tool groups and Other apps and macOS (Disclosure), When does it turn
tight and What it means, the process tree's rows (a chevron button each,
← → from the keyboard, the treegrid), Automatic cleanup's Previews, the
trust-broken card's Details. (xvi) checks every Disclosure's chevron at
rest and focused, and the tree's chevrons.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic Macs, profiles and processes), no home paths
- [x] No transcript content
