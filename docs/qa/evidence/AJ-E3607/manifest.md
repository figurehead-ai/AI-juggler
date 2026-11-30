# Evidence manifest — AJ-E3607

Task: AJ-E3607 (Accounts and Apps, calm: the Accounts screen, the
Account page and the App page; E36, D-117). Status: **IN-PROGRESS**:
R1–R4, R6 and R7 pass; R5 (the Sonnet persona glance and walk by hand,
verified by Opus) is **PENDING** for the release walk batch (D-137).

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) (audit, calm pass,
budget, contrast and axe, persona walk, critique, captures).

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements on the Accounts screen (Accounts and the Apps section), the Account page and the App page against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` from `AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3607 AIJ_PW_PORT=<free port> pnpm --dir ui exec playwright test calm-captures` | every loud element listed in the audit's table form | 31 elements: 17 over the budget, 1 under it (a need with no loud mark), 6 kept by design, 7 already calm; committed before the first code change; 4 more rules found during the pass (A16–A19), fixed | PASS | 96e226493 | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass: runway meters neutral when healthy, amber at ≤ 10 % with a live session, red when out with live work; Out with nothing running muted with its reset; Measure its limits an ink-2 link; Account discs kept; cards without borders; every collapsible kept | vitest `ui/src/screens/accounts/accounts-calm.test.tsx` (10: the ring is the room's colour and never the accent, Out the whole ring in red, credits an amber groove; a window's words amber at L2 and red at L3 by `attentionLevel`'s quota rule with the Account's live sessions; the room chip loud only at its level, a note with its glyph's hue below it, as before without the live count; a renewal the neutral chip; the Out line tinted only under live work), `warning-chip.test.tsx`, `account-apps.test.tsx`, and every test reading the changed parts (42 files, 260 tests: the accounts, Account page and App page tests, the Out filter's, the room mark's, the runway's, Home's runway Out); the folds untouched (R3 checks their chevrons) | as the requirement, read with PAT-COLOR (below) | all pass; `pnpm --dir ui lint` OK (no new finding), platform, plain-words, terminology, design-tokens and rich-mode lints OK, `tsc -b` clean | PASS | 163e467bc, 16c5cbebc | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the Accounts fixtures, the Out fixtures included | `ui/tests/visual/attention-budget.spec.ts` (xiv), fixture `fixtures/accounts-calm.ts` via `fixtures/calm-screens.ts`: Accounts on a busy day (Codex Pro at 8 % under its working session, Claude Pro out under open sessions, Side project out with nothing running) at 1280 and 1024 and a quiet day; the Apps view; the out and low Account pages; a desktop App's page at 1280 and 1024 and a CLI App's; both themes. Per card: its `data-level` = `attentionLevel({ need: "quota" })` from its tightest window and its live sessions, (i)–(iii), only L2 and L3 cards say anything amber or red and each once, the Out line tinted iff L3; every ring the room's colour, never the accent, Out drawn whole in red; (iv) the view's one fill; (v) nothing loops; (vii) the folds' chevrons at rest and focused; the Apps view's chips loud only at their level, no frame or rules; the pages' header, What this affects and Limits each loud at most once, Limits calm; the kind chip without an edge | all hold | 18 passed, with Usage's (xii) 26 passed (the shared ring); a mutation run (healthy rings back to the accent, the Out line always tinted, the room chip always loud) failed 14 of the 18 on the intended assertions (the rings' accent, the Side project card's tint, the Apps view's loud chips), then the code was restored | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe, both themes | the same tests' axe on `[data-testid='accounts-screen']`, `[data-testid='account-page']` and `[data-testid='app-page']` (WCAG 2.0–2.2 A/AA) in every state above; no new token pairs (the rings take PAT-COLOR's strong steps, validated in AJ-E1550 against each theme's surface; the note chip is ink-2 on `surface-2` with a `danger` glyph, pairs already in `contrast.spec.ts`) | 0 critical or serious | 0 in all 18 states | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on Accounts: "Which Account is out while work runs on it? Where should my next session go?" | scores recorded; low ones to the maintainer | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (PRINCIPLES' reviewer checklist, ≥ 4 on every line) | below, "Design critique (R6)" | ≥ 4 on every line | lowest 4 | PASS | 16c5cbebc | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | `captures/*-{before,after}.jpg`, gallery fixture only, both themes, 1280 and 1024; each opened by eye; notes below | a note per capture pair | 8 scenes × themes = 16 pairs, plus Usage's runway after (its before is AJ-E3608's), each described | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

**Performance** (no regression on the Accounts screen's first paint):
the pass changes classes and adds, per card, a count over the sessions
and conversations it already holds (`openOn`, the same count its App
rows make); no read and no render added. Not timed.

**R2 read with PAT-COLOR.** R2 (2026-11-14) asks for meters "neutral
when healthy" and a muted "Out" with nothing running. The maintainer's
later amendment (AJ-E1550, 2026-11-23, DESIGN-SYSTEM §5.13: "Choose
select colours and keep using them to always mean one same thing")
made every runway meter follow the room (green, teal, amber, a full red
bar), and Home's runway (AJ-E3701) draws it so. So the **meter's colour
is the room**, on every screen (the violet ring with its own amber and
red scale, and the dim red groove at 0 %, are gone); the **words' colour
is the level** (D-117): amber when an Account at 10 % or less has a
session working on it, red when it is out under live work, ink
otherwise. Out with nothing running is R2's muted Out: the note chip,
its words ink-2 with the reset, its glyph red (the level's hue on its
glyph, L1). A design call ("decide by the goal") that keeps one runway
grammar on Home, Accounts, the pages and Usage.

**Where the level is loud.** On an Accounts card a window's words carry
L2 (no other mark there says it); L3 is the Out line (tinted, red chip),
so the out window's words stay calm (`outSaid`). On an Account page the
header chip and What this affects carry low or out; on an App page its
header chip; their Limits keep the room's colour in calm words. Usage's
runway cards take the ring's colours and keep calm words (spend, not
live work, is Usage's job; Needs you and Accounts raise live work).

**Superseded here.** AJ-E3205 R2's "quiet Apps on a tinted surface of
their own" became a label over them (CRD-2, no box in a box); its test
says so. AJ-E411's amber and red renewal chip became the neutral chip
(a renewal is an L1 note); `warning-chip.test.tsx` says so.

## Design critique (R6)

PRINCIPLES' reviewer checklist, on the after captures (1280 and 1024,
both themes) and the round-2 mock's grammar.

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Fit | 4 | Value and the change for existing users in the usability answers; the changes people will notice (green rings, an idle Out no longer red) said in answer (6). |
| 2 | Prominence | 4 | On the busy day the Out line under live work and Codex Pro's "8% left" are the only red and amber words; the rings are colourful by design (the room, PAT-COLOR), so the eye still goes to the Out ring first. The common path (a card's name, Open, New session on the Account with room) unchanged. |
| 3 | Default | 4 | Accounts or Apps, the last chosen kept; out Accounts first. |
| 4 | Folding | 4 | Which switches are tested, Not measured yet, a CLI App's launch settings and their Options stay folds; the token history and the limit history stay on the pages, not the cards. |
| 5 | Once | 4 | Each Account's need loud once on its card (the L2 words, or the L3 Out line). The Account page says Out in its header and in What this affects (two areas, each once; the header names the page, the section says what it stops); its Limits are calm now. |
| 6 | Areas | 4 | A card's header, its runway and its Apps told apart by space and one divider (no rules between rows); the pages' sections by tone, no box in a box (the quiet Apps' tint and the Apps tab's frame gone). |
| 7 | Colour | 4 | Ink names and figures, ink-2 lines, muted labels; the room's four hues on the rings only; red and amber words only on L3 and L2; the accent only on Add an app, New session and navigation. Light theme's in-between teal (the strong step at half strength, as every runway bar) is pale on its groove; its words carry the figure. Axe clean both themes. |
| 8 | Heading, label, value | 4 | Account names 15 px ink, window names semibold ink, "62% left" ink with the reset muted; "No sessions yet" now a section label. |
| 9 | One primary | 4 | Add an app on Accounts; New session on an Account page; Go to it or New session here on an App page; all else secondary or links. |
| 10 | Pickers and lists | 4 | The Apps view is one list in its order (unchanged); Sessions on the pages page through (unchanged). |
| 11 | Doors | 4 | An Account's name opens its page, an App's row its App page; "Add its app", "Open it", "Use the original instead" and Measure its limits are ink-2 links, underlined on hover; All apps and All sessions stay navigation in violet. |
| 12 | Words | 4 | "8% left", "Out · resets 5:43 AM", "Claude Max 20x has 55% left.", "No sessions yet": plain, unchanged. |
| 13 | States | 4 | Healthy, in between, low (L1 and L2), out (L1 and L3), on credits and not measured each drawn and said (the vitest and the fixture's two days). |
| 14 | Hand check | 4 | Driven at 1280 and 1024 in both themes on the fixture (cards, the Apps view, two Account pages, two App pages, Usage's runway), every capture opened and described; the persona walk by hand is R5's. |

**Critique notes.** Before, the busy Accounts screen had two red
tinted bands (one for an Account nobody was using), a red ring at 8 %
on an Account that only needed a look, violet rings that looked like
buttons, and rules between every part of every card; the quiet day
still opened on a red band. Now the one Account whose work has stopped
carries the one tinted red line, the Account about to stop says "8%
left" in amber, and the rest reads as values. Left, with reasons: out
Accounts still sort first, an idle one too (0.4.2's rule; the note
look keeps it from shouting, and moving it is a sort change the walk
should judge, R5); the App page's limit history keeps the accent as its
series colour (a chart's colour is data, COL-10; D-69 keeps the Account
neutral beside an App); Usage's runway words stay calm (see above).

## Captures (R7): what changed in each

Gallery fixture only (`fixtures/accounts-calm.ts`); `*-before.jpg` at
96e226493's tree (before 163e467bc), `*-after.jpg` after 16c5cbebc.

- **accounts-busy-{1280,1024}-{dark,light}** (the whole page): every
  ring is the room's colour: Claude Max 20x's 62 % and 55 % green (were
  violet), the 29 %, 36 % and 40 % weeks teal (29 % was amber), Codex
  Pro's 8 % amber (was red) with "8% left" now in amber (the card's L2
  word), both 0 % rings a whole red ring (were a dim red groove).
  Claude Pro (out, its sessions open) keeps the tinted line and the red
  Out chip, now inset as a rounded block with no rule under it; Side
  project (out, nothing on it) lost its tint: its Out chip is the note
  (red glyph, ink-2 words). No rule under a card's header or between
  its App rows; one divider sets the Apps apart; ChatGPT under Codex
  Pro is no longer in a grey box.
- **accounts-quiet-1280-{dark,light}**: the same rings; Claude Pro at
  20 % amber ring with "20% left" in ink (L1: nothing at its limit);
  Codex Pro 45 % teal; Side project's Out a note, untinted, so the
  quiet day has no red words at all.
- **accounts-apps-1280-{dark,light}**: the list lost its frame and its
  row rules; the CLI and Desktop chips lost their outlines; the room
  chips are loud only on Claude app · Personal (Out, its two sessions)
  and ChatGPT (Low · 8% left, its session); the CLI Apps on the same
  Accounts and Side project's CLI show the note chip.
- **account-out-{1280,1024}-{dark,light}** (Claude Pro): the header's
  mark tile lost its outline; What this affects' rows lost their rule;
  Limits' 0 % ring a whole red ring, its week teal; How its sessions
  went lost its row rules; Its apps' quiet Claude Code CLI no longer in
  a box. The header and What this affects keep their red Out chips.
- **account-low-1280-{dark,light}** (Codex Pro): the 8 % ring amber
  (was red), 40 % teal (was violet); the amber Low chips (L2: its
  session works on it) unchanged.
- **account-healthy-1280-{dark,light}** (Claude Max 20x): green rings;
  Open now's and Last used's rows apart by space, no rules; the
  amber "Asks you" and "Probably asks you" (two needs, once each)
  unchanged.
- **app-desktop-{1280,1024}-{dark,light}** (Claude app · Work Max): the
  Desktop chip lost its outline; green rings; Open now's rows without
  rules.
- **app-cli-1280-{dark,light}** (Claude Code CLI · Work Max): the CLI
  chip lost its outline; green rings; Open now's rows without rules.
- **usage-runway-1280-{dark,light}** (after only; its before is
  [`AJ-E3608/captures/usage-busy-1280-*-after.jpg`](../AJ-E3608/captures/)):
  Usage's runway cards take the same ring: Claude Max's 62 %, 59 % and
  78 % and Codex Pro's 78 % and 53 % green, where they were violet; the
  words stay calm (Usage passes no live count).

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at 117c6bdeb. Fixture: `ui/tests/visual/fixtures/accounts-calm.ts`
(the places desktop's four Accounts, generic names: Claude Max 20x
healthy with sessions on it; Codex Pro at 8 % with its session working;
Claude Pro out while its sessions are open; a Side project Account out
with nothing on it; a quiet day where Codex is in between, Claude Pro
low at 20 % and Side project out with nothing on it). Captures:
`captures/*-before.jpg` (Accounts busy at 1280 and 1024, quiet, the Apps
view; the out, low and healthy Account pages; a desktop App's page at
1280 and 1024 and a CLI App's page; both themes).

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| A1 | Runway ring (`Ring` in `charts/Gauge`, every window on the Accounts cards, the Account and App pages' Limits, Usage's runway cards) | each window | violet ring above 30 % left, amber at 30 % or less, red at 10 % or less whatever runs on it; at 0 a dim red track with no fill | over: the accent marks a status (COL-6); a colour scale of its own, unlike every other runway meter (PAT-COLOR: green, teal, amber, a full red bar); red at 10 % with nothing live; out drawn as an empty groove (PAT-COLOR's "Out as words over an empty bar") | the window's words | the room's colour by `lib/runway-look` (green above 50 %, teal between, amber at 25 % or less, a full red ring when out, credits amber), once for all three screens (AJ-E3608's U10 left it here) |
| A2 | A window's words ("8% left · resets at 3:48 AM") | 10 % or less with a session working on its Account (L2) | ink, like any reading | **under**: an L2 need with no loud mark on the card (the red ring said "danger", not "needs you") | — | the words amber at L2 (`attentionLevel` quota, its left and the Account's live sessions); red "Limit hit" at L3 only where no Out line says it (Usage's cards) |
| A3 | The Out line (`OutLine`) on a card | the Account is out | a `danger-soft` band under a rule, the red Out chip, the sentence, a secondary button | over: an Account out with nothing running (L1) drawn as loud as one stopping live work (L3); two tinted blocks on the busy screen | the ring at 0 | the tint only at L3 (live work on it), the card `data-level=3`; out with nothing running keeps the red chip (PAT-COLOR) on a plain line; no rule |
| A4 | A card's header rule and its Apps' row rules (`border-b`, `divide-y`, `border-t` hairline) | always | rules | over (round 2: no row dividers) | — | spacing; one `divider` rule sets the Apps apart from the runway (M22) |
| A5 | An Account's quiet Apps (`account-apps-quiet`, ChatGPT under Codex Pro) | an App with no sessions yet | a `surface-2` box inside the card | over: a box in a box (CRD-2) | — | rows on the card, no fill when compact |
| A6 | Renewal chip (`RenewalChip`) | renewal within 7 days, or passed | amber ⚠ chip, red ⛔ chip | over: a renewal is a note (L1, `attentionLevel`'s NOTES); red for a date | the line's date | the neutral chip, its glyph muted |
| A7 | "Measure its limits ›" (`MeasureLimits`, Home's runway too) | a window not measured | accent-hi link | over (R2, proposal M26: the accent budget) | — | an ink-2 link, underlined on hover, the accent only on focus |
| A8 | "Add its app", "Open it", "Use the original instead" | no App, a held folder, a copied folder | accent links | over (proposal R23–R24) | — | ink-2 links, as A7 |
| A9 | "Couldn't check its sign-in…" on an App row and an App page's facts | a sign-in check failed this time | amber words | over: a note (it stays in its Account, checked again on its own), L1 | — | muted words |
| A10 | "Not signed in", "Its key isn't here" | the App can't start | amber words | kept: a sign-in is L2 (`attentionLevel` WAITS), once on its row | — | — |
| A11 | "Add an app" | always | the filled primary | kept: the view's one fill | — | — |
| A12 | "New session on Claude Max 20x" | an out line | secondary (filled control) | calm | — | — |
| A13 | Account discs (8 px) | each card | the Account's colour | kept: D-69 (Accounts stand alone here) | — | — |
| A14 | The tokens sparkline, the limit history chart | each card or Limits | the Account's colour (the App's accent on an App page) | kept: data (COL-10), marked `data-chart` for the budget | — | — |
| A15 | Accounts and Apps switch, the definition line, "Best for new work" | always | segmented control, ink-2 and ink words | calm | — | — |
| P1 | The Apps view's list (`AppsSection`) | always | a hairline frame and row rules | over (no borders, no row dividers) | — | rows on the surface, apart by spacing |
| P2 | An App's kind ("CLI", "Desktop", `AppKindBadge` chip) | each App, the App page's header | an outlined tag | over (PAT-SURF-6: a tag is its fill) | the App's icon | the fill only (`border-frame`) |
| P3 | An App's room chip (`ProfileRoomChip`) | its Account at 25 % or less (low) | the amber warning chip whatever runs on it | over at L1: amber on a plain fact (COL-4), e.g. 20 % with nothing near its limit | the Account's card | the low chip neutral (muted glyph and words) below L2; amber at L2; Out stays the red chip (PAT-COLOR) |
| P4 | An App's room chip | its Account out | the red Out chip, on every App of that Account | kept: PAT-COLOR's one Out mark; each App is its own row | the card | — |
| P5 | "New session", "Go to it", "Start" on each App row | each App | secondary buttons | calm | — | — |
| S1 | The Account page's header mark tile | always | a hairline-framed tile | over (no borders) | — | the fill only |
| S2 | The header's room chip (`useAccountRoomMark`) | low or out | amber Low chip whatever runs; red Out chip | over for low at L1 (as P3) | What this affects | low neutral below L2 |
| S3 | What this affects (`AccountAffects`) | low or out | the room chip in its sub; rows with a rule between them | the chip kept (its own area); rules over | the header chip | rows apart by spacing |
| S4 | Limits (`AccountLimits`) | always | the ring and words of A1, A2 | over (A1), under (A2) | — | A1, A2, with the Account's live sessions |
| S5 | "New session" in the header | always | the filled primary | kept: the page's one fill | — | — |
| Q1 | The App page's kind chip | always | outlined tag | over (P2) | — | P2 |
| Q2 | The App page's room chip | low or out | as P3 | over for low at L1 | — | P3, with the App's open sessions |
| Q3 | Open now's "Asks you" | a session there asks | amber words | kept: the page's one copy of that need (L2 once per area) | the rail's Needs you (another area) | — |
| Q4 | Limits on the App page | a CLI App, a desktop App on a folder | A1, A2 | over, under | — | A1, A2 |
| Q5 | "Go to it", "New session here" | always | the filled primary; Quit…, Restart…, Watch… secondary | calm (one fill) | — | — |

Count: 31 elements: 17 over the budget (A1, A3–A9, P1–P3, S1–S4, Q1,
Q2, Q4 counting the shared ring once per screen it is on), 1 under it
(A2: an L2 need with no loud mark), 6 kept by design (A10, A11, A13,
A14, P4, Q3), 7 already calm (A12, A15, P5, S5, Q5 and the cards
themselves, `Card` with a `frame` edge, and the Sections).

Found during the pass (fixed in 163e467bc and 16c5cbebc, same rule):
A16 How its sessions went's row rules (Account page); A17 Open now's
and Last used's row rules and the Projects tab's frame (Account and App
pages); A18 a CLI App's launch settings panel's frame and rules; A19 the
Account page's Apps tab frame.

**Collapsibles on this tree** (D-117 point 3): "Which switches between
apps are tested" (a `Disclosure` under the cards); "Not measured yet ▸"
on an Account with no window read (it unfolds where its limits come
from); a CLI App's launch settings, opened from its row's menu, unfold
under it with their own Close. The requirement's "Account groups" and
"the Apps section's profile groups" are not folds on this tree: each
Account is a card and the Apps view is one list. Nothing folds on the
Account page or the App page's Overview. All are kept; none is added.

(R2 read with PAT-COLOR: see above.)

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic Accounts and projects), no home paths
- [x] No transcript content
