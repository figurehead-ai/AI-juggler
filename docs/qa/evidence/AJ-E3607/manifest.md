# Evidence manifest — AJ-E3607

Task: AJ-E3607 (Accounts and Apps, calm: the Accounts screen, the
Account page and the App page; E36, D-117). Status: **IN-PROGRESS**: the
audit (R1) and the before captures are in; the calm pass follows.

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) (audit, calm pass,
budget, contrast and axe, persona walk, critique, captures).

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements on the Accounts screen (Accounts and the Apps section), the Account page and the App page against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` from `AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3607 AIJ_PW_PORT=<free port> pnpm --dir ui exec playwright test calm-captures` | every loud element listed in the audit's table form | 31 elements: 17 over the budget, 1 under it (a need with no loud mark), 6 kept by design, 7 already calm; committed before the first code change | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass | — | as the requirement | not built yet | PENDING | — | — | — |
| R3 the attention-budget test extended to the Accounts fixtures, the Out fixtures included | — | all hold | not built yet | PENDING | — | — | — |
| R4 contrast and axe, both themes | — | 0 critical or serious | not run yet | PENDING | — | — | — |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on Accounts: "Which Account is out while work runs on it? Where should my next session go?" | scores recorded | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (≥ 4 on every line) | — | ≥ 4 on every line | not written yet | PENDING | — | — | — |
| R7 before and after captures, each with what changed | `captures/*-{before,after}.jpg` | a note per capture pair | the before captures only | PENDING | — | — | — |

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

**Collapsibles on this tree** (D-117 point 3): "Which switches between
apps are tested" (a `Disclosure` under the cards); "Not measured yet ▸"
on an Account with no window read (it unfolds where its limits come
from); a CLI App's launch settings, opened from its row's menu, unfold
under it with their own Close. The requirement's "Account groups" and
"the Apps section's profile groups" are not folds on this tree: each
Account is a card and the Apps view is one list. Nothing folds on the
Account page or the App page's Overview. All are kept; none is added.

**R2 read with PAT-COLOR.** R2 (2026-11-14) asks for meters "neutral
when healthy" and a muted "Out" with nothing running. The maintainer's
later amendment (AJ-E1550, 2026-11-23, DESIGN-SYSTEM §5.13: "Choose
select colours and keep using them to always mean one same thing")
made every runway meter follow the room (green, teal, amber, a full red
bar) and Out the one red chip whatever runs on it, and Home's runway
(AJ-E3701) was built that way. So the meter's colour is the room, as on
Home; the level (live work) decides the words' colour and the tint.
That keeps one runway grammar across Home, Accounts, the pages and
Usage (a design call, "decide by the goal").

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic Accounts and projects), no home paths
- [x] No transcript content
