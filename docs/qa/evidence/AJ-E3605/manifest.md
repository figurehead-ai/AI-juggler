# Evidence manifest — AJ-E3605

Task: AJ-E3605 (Pools, calm, on 0.4.6's calm pool redesign, E36, D-117).
Status: **IN-PROGRESS**: R1–R4, R6 and R7 pass; R5 (the Sonnet persona
glance and walk by hand, verified by Opus) is **PENDING** for the release
walk batch (D-137).

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md).

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements on the Pools screen, a pool's page and canvas, and the new-pool wizard, made on 0.4.6's calm pool redesign merged | below, "On 0.4.6's calm pool redesign" (the precondition checked: `v0.4.6` and 0f61081b4 are ancestors) and "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` (`AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3605`, 12 scenes × 2 themes, three at 1024 too) | every loud element listed | 32 lines: 15 over the budget, 9 kept by design, 8 calm; committed before the first code change | PASS | 98608056e | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass, reusing 0.4.6's token names: a member waiting on you amber once per area, a paused pool or failed delivery at its level, lines and nodes calm at rest; the wizard's steps calm with one primary; every collapsible kept | vitest `src/pages/pool/pools-calm.test.tsx` (4: an ask and a paused line on the inset tone with quiet answers, a waiting message L2 once with Deliver a neutral fill, a node's level), with every pool suite (`src/pages/pool`, `src/screens/pools`, `src/components/pools`, `rail-only-pool`, `rail-pool-warm`: 67 files, 455 tests); `pnpm lint` clean; platform, plain-words, terminology, design-tokens, rich-mode, native-controls and size-budget lints OK; no token added (`--level-2`, `.level-mark`, `bg-control`, `surface-2` as 0.4.6 and 0.5 use them) | as the requirement | all pass. On the canvas a waiting member says it once on its node (its word and dot); its ask, a paused line and a waiting message carry no amber fill or edge; a working dot is still, without its halo; lines unchanged (quiet at rest since 0.4.6, one pulse per message); the wizard keeps its rich dials and one primary per step, its all-set panel off the accent; every fold kept | PASS | 4b1248139, fe18523ad, 4dfc984c2 | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the pool fixtures (canvas included) | `attention-budget.spec.ts` (xxii) on `POOL_SCENES` (`fixtures/pools-calm.ts`): 15 scene-sizes × 2 themes (30 tests), per area (the screen; the header, canvas and inspector; the List view; the wizard): (i)–(iii) (a destructive action counted apart), every node's level its need's and no amber or red fill on a node, one filled accent button at most, (viii), (v), every fold's chevron, axe | all hold | 30 passed (`AIJ_PW_PORT=4487`), after three findings were fixed (the scope chip's 22 px target, axe target-size; the inspector's ask card without its level; Delete pool… counted as loud). A mutation run (the node's ask block back to the amber fill) failed the canvas on "amber fills"; the code was restored and rebuilt | PASS | 9fd0b0bec | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe, both themes | the same tests' axe on each area (WCAG 2.0–2.2 A/AA, target-size among them), at 1280 and at 1024 for the screen, the canvas and the List view; no new token pairs (ink words on surface-2, the L2 mark (a 6 px mark), the control fill's ink words: all gated by `contrast.spec.ts`) | 0 critical or serious | 0 on every area, both themes (the header's scope chip raised from 22 to 24 px for it) | PASS | 9fd0b0bec | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on Pools: "Which member waits on you? Answer it." | scores recorded | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (≥ 4 on every line) | below, "Design critique (R6)", VALIDATION §5's 19 lines | ≥ 4 on every line | lowest 4 | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | `captures/*-{before,after}.jpg`, gallery fixture only, both themes; each opened by eye | a note per capture pair | 15 scene-sizes × 2 themes: 14 changed (28 after captures), the wizard's first step byte-identical (its after not kept), each described | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

**Performance** (the canvas keeps its frame budget; nothing loops on
lines or nodes): the pass changes classes, removes a box-shadow halo
(less paint), adds a 6 px mark and a `data-level` attribute; no render or
read added. Not timed.

**The inspector (AJ-E2114, kept exactly).** No change to how it hides,
shows, folds to its slim edge or docks; only its ask card gained its
level attribute and Delete pool… its danger marker.

## On 0.4.6's calm pool redesign (checked 2026-11-30)

The task's text makes the redesign its precondition. It is in this
branch: `v0.4.6` and `origin/release/0.4.6` are ancestors of
`release/0.5.4` (`git merge-base --is-ancestor`), and so are its two
commits that carry the redesign: 0f61081b4 (the running canvas calm:
App logos as 0.4.6 drew them, one mark a need on its node, a line quiet
at rest, no badge on a card's corner) and 42f3a3d64 (the pool galleries
to the d126 mock-ups). Its token names are the 0.5 ones
(`--level-2`, `--color-section`, `.level-mark`, `SELECTED`), so this
pass adds none. Since PAT-COLOR-4 (AJ-E1550) App logos on nodes are in
full colour; `.app-tone` stays a marker with no filter.

## How the modes meet on Pools (read 2026-11-30)

DESIGN-SYSTEM §2.3: a running pool's canvas is **Calm**; the pool wizard
and a pool still being set up are **Rich**; the Pools list with Move to
pool and the canvas's inspector are **Mixed**, decided per region. So:
the canvas, its nodes and lines, the header and the List view take the
calm look (only L2 and L3 loud, each once per area; no outlines, no
glow, nothing loops); the wizard and the setting-up canvas keep 0.4.6's
rich dials (logo cards, the chosen card's ring, the one Suggested tag,
the preview, the accent for progress) and take only the status rule.
The inspector is the pool's side column since AJ-E2114 (it hides, shows
and folds to a slim edge): its behaviour is kept exactly; only colour is
read here.

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at aca6ffdfe. Fixture: the 0.3 gallery's canvas
pool (`ui/tests/visual/fixtures/pool-canvas.ts`, through
`fixtures/pools-calm.ts`): Checkout team, a lead and five members on
three tools, one asking to message the lead, one asking in its own tool,
one parked, one ended, a message waiting for Deliver and a chain paused
at the hop limit; two project pools; a Web team still being set up.
Captures: `captures/*-before.jpg` (the Pools screen; the canvas at fit
and at 100 %, an ask and a paused line opened on their node; the
inspector on a member, a line and the pool's settings; the List view;
setting up; the wizard's first and last steps; 1280, the screen, the
canvas and the List view at 1024 too; both themes:
`calm-captures.spec.ts`, `AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3605`).
The code read file by file: `screens/pools/`, `pages/PoolPage.tsx`,
`pages/pool/`, `components/PoolCards.tsx`.

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| P1 | Pools: a pool's card (`PoolCard`) | always; while it waits on you | an outlined card, an amber outline while asks wait, an accent edge on hover | over: CRD-3, an amber line (PAT-SURF-8, the need already said on the card), a bright edge on hover | the card's words | the card on its tone, hover its fill step, no edge |
| P2 | Pools: a card's line ("6 sessions · 3 need you · 2 tasks moving") | asks wait | the whole line amber | over: the counts are facts; only the need is L2 | the header's and the rail's need | the L2 mark before the line, its words in ink (`data-level="2"`), once per card |
| P3 | Pools: nothing yet (`pools-empty`) | no pool | a dashed box | over: no dashed boxes (AJ-E3604) | — | one line in ink-2 |
| P4 | A pool's page (`PoolPage`) | always | an outline round the whole page | over: CRD-3 | — | the page on its tone |
| P5 | The header: "Project pool"; "sealed" | a project's pool; kept apart | an outlined tag; a red chip | over: a tag is a fill (PAT-SURF-6); sealed is a setting, not a failure (red is L3) | the inspector's settings | neutral tags |
| P6 | A node's ask (`AskLine`, at 100 % and in a compact node's panel) | an agent asks | an amber-filled block with an amber outline, its first answer amber-tinted | over: COL-5 (amber is never a fill); the node's amber word and dot already say it | the node's "Asks you", Needs you's row | the inset tone; the answers the kit's quiet buttons, the first a neutral fill |
| P7 | A paused line on its node (`PausedLine`) | a chain at the hop limit | as P6 | over: as P6 | the node's mark | as P6 |
| P8 | A waiting message (`PendingChip`, the List view and the inspector) | a message waits for Deliver; a chain paused | an amber outline, a drop shadow, amber words, an amber-tinted Deliver | over: an amber edge and fill; one fact said in two hues | — | the inset tone, the L2 mark beside ink words (`data-level="2"`), Deliver a neutral fill |
| P9 | A node's "1 more ask" (`CanvasNode`) | more than one ask | amber words | over: the node's need is said once by its word | the node's "Asks you" | ink-2 words |
| P10 | A working member's dot (`CanvasNode`, `CompactNode`, `PoolCards`) | working | a teal dot with a teal halo | over: D-117's working mark is a still dot without a glow (the rail's) | — | the still dot |
| P11 | The List view: Members, Who talks to whom (`MemberList`) | the List view | outlined boxes, rules between rows | over: CRD-3, row rules | — | the boxes on their tone, rows apart |
| P12 | The List view: who may message whom (`PairRule`) | always | an outlined box | over: CRD-3 | — | the box on its tone |
| P13 | Seal… confirm (`SealSetting`) | sealing | an amber-filled box with an amber outline | over: COL-5; sealing loses nothing (it can be undone) | the confirm's words | the inset tone, no edge |
| P14 | Delete pool… confirm (`InspectPool`) | deleting | a red tint with a red outline | the tint kept (a destructive confirm, rich-compact, AJ-E3614 K2); the outline over (AJ-E3612 S15) | — | the tint without its edge |
| P15 | The wizard's review: "Everything it needs is set" (`NewPoolReview`) | all set | an accent-tinted block, a filled accent ✓ tile | over: a fact in the accent (AJ-E3614 D13); the accent is for the one primary, progress and selection | Make pool | the inset tone, the ✓ in its quiet hue on the neutral tile |
| K1 | A node that waits on you: its amber word and dot ("Asks you", "Asks you +1"); one that stopped by itself: its red word and dot | L2; L3 | amber; red | kept: one mark a need on its node (0.4.6), loud once | — | — |
| K2 | The header's "3 need you" door; the inspector's need pill; the inspector's edge mark when folded | needs | amber | kept: L2 once per area (the header, the inspector), each a door to the answers | — | — |
| K3 | A chosen node's ring; the inspector's chosen-thing accent edge | selected | the accent ring | kept: AJ-E3012's one selection treatment | — | — |
| K4 | Lines: their colour and dash on hover or when chosen; a message's one pulse along its line | hovered, chosen; a new message | the accent; one 1.2 s pulse | kept: 0.4.6 (a line is quiet at rest), the pulse plays once (`repeatCount="1"`) | — | — |
| K5 | The wizard and the setting-up canvas: logo cards, the chosen card's ring, the Suggested tag, the current step, Setting up's progress pill, the header tile in the accent while being set up, the preview | always | the accent | kept: D-126 rich dials (MD-2) | — | — |
| K6 | The wizard's "Before it can work" (`Alert level="needs-you"`) and Where's needs-you note | something must be done first | amber | kept: L2, the one amber place on its step | — | — |
| K7 | Delete pool… (red link), the delete confirm's danger button | — | red | kept: destructive actions keep their danger style (AJ-E3614 K2) | — | — |
| K8 | Drag affordances: the canvas's empty drop zone, the palette's dashed items, the remove zone while dragging, the drop hint's accent edge | while dragging; an empty canvas | dashed edges, red or accent while over | kept: a drop target's edge is the affordance, shown only while it applies | — | — |
| K9 | Feedback on the user's own click: a failed answer, rename or save (`text-danger role="alert"`) | only after a click failed | red words | kept: L3 feedback (AJ-E3612 K4) | — | — |
| C1–C8 | The canvas's surface and dot grid; nodes on their tone with a soft shadow (no border, no glow); the zoom bar; Diagram/List segmented control (`SELECTED_STRONG`); the inspector's sections and folds; the palette; the List view's role menus; Tasks and Messages over the canvas | always | calm | compliant | — | — |

Count: 32 lines: 15 over the budget (P1–P15; P14 only its outline), 9
kept by design (K1–K9), 8 already calm (C1–C8, the folds counted once).

**A member waiting on you, amber once per area (R2).** On the canvas,
each waiting member says it once on its node (K1); its ask's block and
answers carry no amber after P6. In the header once (K2). In the
inspector once (its pill), its ask's card in the inspector's own words.
On the Pools screen once per card (P2).

**Collapsibles on this tree** (D-117 point 3), every one kept: the
inspector's pool sections (Who may message whom, What they may do on
their own, Allowed without asking, Messages into sessions, Used this
week, Notifications, More settings), a member's own choice in the List
view, the palette's Add a member and its More, Every rule in full on the
review, the wizard's intro, Talk's and Tools' folds, the folded rail of
the inspector (its slim edge, AJ-E2114).

**One primary per view (R2).** Read in the before captures: the Pools
screen's New pool; the canvas none at rest (the ask's first answer in
the inspector, Allow once, is its one fill while a member is chosen);
the wizard's Next or Make pool; the setting-up canvas's open checklist
item (Turn on team tools).

## Design critique (R6)

VALIDATION §5's lines, on the built screens (the after captures, the
budget's 30 runs, the code). The canvas, header and List view are calm;
the wizard and setting up are rich (line 19 scored on them).

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Job | 4 | See who is in the pool, who talks to whom and who waits on you, and answer it in place: every screen does its job; nothing removed or moved. |
| 2 | Prominence and prime space | 4 | The canvas leads; a waiting member is the one amber thing on it; the answer sits on its node or in the inspector. |
| 3 | Default and folding | 4 | The inspector's rare settings stay folded; every fold kept. |
| 4 | Mode | 4 | Calm on the running canvas, rich in the wizard and setting up, the inspector per region (§2.3 Mixed); one dial moved (status colour), none swung. |
| 5 | Matches the mock-up | 4 | The d126 kit's `running-*.png` and `canvas-*.png` (nodes on their tone, one mark a need, quiet lines) as 0.4.6 built them; the asks' boxes now on the inset tone where the mock's are neutral cards. |
| 6 | Areas and spacing | 4 | No outline round the page, the List view's boxes, the member rows or a card; rows apart by space. |
| 7 | Colour | 5 | Amber only on a waiting member's word and dot, the header's door, the inspector's pill and a waiting message's mark, once each per area; red only for what stopped and for Delete; teal a still dot. |
| 8 | Type and hierarchy | 4 | Unchanged: names, roles, state words, counts. |
| 9 | Actions | 4 | One filled primary at most per view (New pool, the wizard's Next or Make pool, the inspector's first answer); an ask's answers on a node the kit's quiet buttons. |
| 10 | Serious and destructive choices | 4 | Delete keeps its danger look and its confirm (tint without an edge); sealing confirms on the inset tone; Don't deliver stays a choice beside Let it continue. |
| 11 | Doors and in-place | 4 | Every ask answered where it shows (node, inspector, List view); "3 need you" a door to Tasks or Messages; unchanged. |
| 12 | Words | 4 | Unchanged. |
| 13 | States and speed | 4 | Loading, empty (now a line), a pool being set up and a pool running each said once; nothing loops. |
| 14 | Consistency | 5 | The L2 mark beside ink words, the still working dot, neutral tags, the kit's quiet buttons and PagedList's calm look, as the rail and the other passes draw them. |
| 15 | Accessibility by hand | 4 | axe clean on every area both themes (the scope chip now a 24 px target); every fold focused with its chevron; a node says what waits in its description. |
| 16 | Hand walk | 4 | Driven at 1280 and 1024 in both themes on the canvas pool, every scene reached by a user's clicks, every capture described; the persona walk by hand is R5's. |
| 17 | System prompts | 4 | None of its own; the agent tools' offer is primed where offered; unchanged. |
| 18 | Usability reasoning | 4 | The six answers hold on the built screens; (6)'s watch-fors are each visible in the after captures. |
| 19 | Rich-mode colour | 4 | The wizard keeps its logo cards, chosen ring, Suggested tag, preview and accent progress (rich-mode lint OK); only its all-set panel left the accent. |

**Critique notes.** 0.4.6 had already calmed the running canvas; what
was left was amber used as a fill (an ask's and a paused line's box, a
waiting message's chip, the seal confirm), outlines (the Pools cards, an
amber one while a pool waits, the page, the List view), red on a setting
(sealed), a halo on a working dot, and the wizard's all-set panel in the
accent. Left, with reasons: drag affordances keep their dashed and
coloured edges while they apply (K8); the setting-up canvas's accent
tile and progress pill (rich, K5). **A finding for its owner, not this
pass's:** at 1024 the List view's member rows cut each name to a letter
or nothing ("Pl…", "F", " · Asks you"), before and after alike (the
role menu and time take the row); logged in the hand-back.

## Captures (R7): what changed in each

Gallery fixture only (the canvas pool); `*-before.jpg` at 98608056e's
tree, `*-after.jpg` after 4dfc984c2. A scene whose after render was
byte-identical keeps its before only.

- **pools-screen-{1280,1024}-{dark,light}**: each pool card sits on its
  tone with no outline; Checkout team's card has no amber outline and
  its line reads "6 sessions · 3 need you · 2 tasks moving" in ink after
  a small amber dot, where the whole line was amber.
- **pool-canvas-{1280,1024}-{dark,light}**: the page has no outline;
  the working members' teal dots (Planner, Fix the cart totals) are
  still dots without their halo; "Asks you" and "Asks you +1" stay amber
  on their nodes.
- **pool-canvas-full-1280-{dark,light}**: Checkout copy pass's "wants to
  message Planner" sits on the inset tone with Allow once a neutral
  filled button and Deny quiet, where it was an amber-filled box with
  amber-tinted buttons; Review's paused line likewise; no outline round
  the page.
- **pool-node-ask-1280-{dark,light}** and **pool-node-paused-1280-{dark,light}**:
  the node's panel shows the ask, or the paused line with Let it
  continue and Don't deliver, on the inset tone with the kit's quiet
  buttons, where both were amber boxes.
- **pool-inspect-member-1280-{dark,light}**: the page without its
  outline; the inspector unchanged on screen (its ask card already drew
  the L2 mark; it now carries its level for the budget).
- **pool-inspect-edge-1280-{dark,light}**: the waiting message's chip in
  the inspector reads "1 message waiting" in ink after the amber dot, on
  the inset tone, with Deliver a neutral fill, where it had an amber
  outline, a shadow, amber words and an amber-tinted Deliver.
- **pool-settings-1280-{dark,light}**: the page without its outline; the
  header's scope chip 2 px taller (a 24 px target).
- **pool-list-{1280,1024}-{dark,light}**: Members' rows and Who talks to
  whom's rows on their box's tone with no outline and no rules; who may
  message whom without its outline; the two waiting chips as in the
  inspector (the amber dot, ink words, neutral Let it continue and
  Deliver).
- **pool-setting-up-1280-{dark,light}**: the page without its outline;
  the planned team and checklist unchanged (rich).
- **new-pool-review-1280-{dark,light}**: "Everything it needs is set" on
  the inset tone with a green ✓ on a neutral tile, where it was an
  accent-tinted panel with a filled accent tile.
- **Unchanged, byte-identical** (before only): the wizard's first step.
- **Not in a capture, held by vitest or the code instead:** sealed and
  Project pool as neutral tags (the canvas pool is neither), the seal
  and delete confirms, the empty Pools line, a project's Pool tab's rows
  (PagedList's calm look).

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic pools, sessions and projects), no home paths
- [x] No transcript content
