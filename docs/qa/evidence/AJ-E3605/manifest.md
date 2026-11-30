# Evidence manifest — AJ-E3605

Task: AJ-E3605 (Pools, calm, on 0.4.6's calm pool redesign, E36, D-117).
Status: **IN-PROGRESS**: the audit (R1) is written before any change; the
rest follows.

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md).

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
