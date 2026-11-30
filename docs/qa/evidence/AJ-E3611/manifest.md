# Evidence manifest — AJ-E3611

Task: AJ-E3611 (a session's pages, calm, E36, D-117). Status:
**IN-PROGRESS**: R1 (the audit) done before any change; the calm pass,
the budget, axe, the critique and the after captures follow, on the
screen-pass template AJ-E3606 set.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements on the session page (head, chips, tabs, the conversation, the subagents tab, usage, the reply area) against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` from `AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3611 AIJ_PW_PORT=4431 pnpm --dir ui exec playwright test calm-captures`, run on a clean checkout of the tree's HEAD | every loud element listed in the audit's table form | 36 elements: 23 over the budget, 5 kept loud or tinted by design, 8 already calm; committed before the first code change | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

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
