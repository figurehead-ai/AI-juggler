# Evidence manifest — AJ-E3612

Task: AJ-E3612 (Settings, calm, E36, D-117). Status: **IN-PROGRESS**:
the audit (R1) is written, before any change.

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) (audit, calm pass,
budget, contrast and axe, persona walk, critique, captures).

## How D-117 and D-126 meet on Settings (read 2026-11-30)

Settings is a making screen: DESIGN-SYSTEM §2.3 lists "every Settings
pane, including Settings › AI › Models" under **Rich**, and AJ-E1558
(0.5.2, the maintainer's "monochrome hell" on the 0.5.1 Nightly) gave it
the d126 kit's look: each row's 30 px icon chip lit in the accent's soft
step while on, the kit's switch filled while on, the pane tiles in
navigation's violet, filled secondary buttons, cards by tone. D-117 is
not a second look laid over that. §2.2's dials say what changes between
the two modes, and **status colour is the one dial that is the same in
both**: only L2 and L3 are loud, each once per area. So this pass reads
the two together as:

- **Keep every rich dial as AJ-E1558 set it** (MD-2: adjust a dial,
  never swing to the other mode's extreme). The accent stays where it
  means "on", "chosen" or "where you are" (the switch, the lit chip, the
  pane shown, the chosen card, the one Recommended tag); icons stay on
  every row; secondary buttons stay filled. Calm attention here is not
  monochrome.
- **Spend status colour only on what stops work.** A fact about a
  setting (a Keep alive paused, an App that can't be started from here,
  a disk nearly full, two dates that differ, a permission granted) is
  L0 or L1: words in ink-2 with a quiet glyph, never amber words or a
  green pill. A permission or sign-in is L2 only when work waits on it;
  the optional permissions Settings offers (the exact window, the
  terminal's tabs) say what still works without them, so they stay L0
  with their Set up….
- **Take the last outlines and rules the rich pass missed** (PAT-SURF:
  tone separates; rich keeps an edge only on inputs, choice cards and
  floating layers): the Privacy claims' outlined, shadowed cards, lists
  boxed inside a card with rules between rows, hand-drawn outlined
  buttons.
- **Every fold stays, with its chevron** (D-117 point 3), one primary
  per pane (BTN-1), and a tip stays muted until opened.

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at 632e9959e. Fixture: the Settings world
(`ui/tests/visual/fixtures/calm-screens.ts`, `openSettingsPane`): the
places desktop's four Accounts on a busy day, the Lab profile's Keep
alive paused after three stops, the Old profile that can't be started
from here, the exact window's permission not asked yet, one paired Mac,
two mutes. Captures: `captures/settings-*-before.jpg` (every pane as the
whole page at 1280 and 1024, and the search, both themes:
`calm-captures.spec.ts`, `AIJ_CALM_CAPTURE=before`). The code read pane
by pane, with every card a pane draws from `components/`.

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| S1 | Desktop apps › Your apps: "Open it to start it and keep it alive again." (`RowNote tone="warning"`) | a Keep alive paused after its stops | amber ⚠ and amber words | over: `attentionLevel()` puts "kept alive or paused" at L1; nothing waits on it here | the row's own line ("Keep alive paused: …"); the rail's and Home's kept-alive mark | an L1 note: the quiet info glyph and ink-2 words |
| S2 | Desktop apps › Your apps: "Can't be started from here: …" | an App whose launch is gone | amber ⚠ and amber words | over: a fact about the row (its Start is disabled with the reason), no work waits | the disabled Start | an L1 note |
| S3 | Desktop apps › Going to a session: the exact window's "On" | Accessibility and System Events allowed | a green tinted pill (`Chip tone="success"`) | over: a plain fact as a status pill; L1's look is a quiet glyph beside neutral words | — | ✓ in the success hue beside neutral "On" |
| S4 | Desktop apps › Moving conversations: "Checked" | an app version AI Juggler checked | a green tinted pill | over: as S3 | the row's words ("Move and Repair are available") | ✓ beside neutral "Checked"; "Not yet" stays the neutral chip |
| S5 | Accounts › Renewal dates: "Its apps say different dates" | an Account whose Apps said different dates | amber words | over: a choice to make some day, no work waits (COL-4: a plain fact is never amber) | the row's Choose… | an L1 note beside Choose… |
| S6 | Advanced › Local cache: "Your disk is nearly full, so the cache keeps to …" | low disk while the cache is on | amber ⚠ and amber words | over: the cache keeps small and nothing stops (L1); This Mac raises disk pressure itself | This Mac's pressure | an L1 note |
| S7 | Privacy › What it reads, changes, sends, never does (`PrivacyClaims`) | always | outlined cards with a shadow, a rule between every claim | over: PAT-SURF-1/2 and CRD-3 (AJ-E1558's F1 calmed `PaneSection`, not these four) | — | the section card's tone (`PaneSection`'s), claims spaced, no rules, no shadow |
| S8 | Notifications › Muted (`NoticeMutes`) | one mute or more | an outlined list inside the card, a rule between rows | over: a box in a box, row rules | — | rows on the card, spaced |
| S9 | The Floor › More: Apps hidden from the Floor | an App hidden | an outlined list, a rule between rows | over: as S8 | — | rows spaced on the section's tone |
| S10 | Advanced › Local cache › What's in it | unfolded | a rule between rows | over: round 2's no row dividers | — | rows spaced |
| S11 | Advanced › Backup & restore: Back up now…, Restore from a backup… | always | hand-drawn outlined buttons, an accent edge on hover | over: PAT-SURF-6 and PAT-SURF-8 (a bright line on hover), and not the kit's button (PR-11) | — | `Button variant="secondary"` (the filled secondary every other card uses) |
| S12 | Advanced › the restore sheet: "This backup comes from …" | a backup made on another computer | an amber fill with an amber outline | over: COL-5, amber is never a fill behind words | — | the consequence on the neutral tone with its ⚠ mark in amber (the kit's summary panel, `WARNING_CHIP`'s rule) |
| S13 | Advanced › Diagnostics: How fast AI Juggler answers, a slowest time | ≥ 300 ms (`SLOW_MS`) | amber figure | over: COL-4, a plain figure judged in amber; the "Slow:" line under the table says it in words | the Slow line | the figure semibold in ink |
| S14 | Advanced › Diagnostics: What the zip holds | after Export diagnostics… | an outlined box | over: PAT-SURF-1 | — | the inner tone (`surface-2`), no edge |
| S15 | Advanced › Figurehead & Cloud: a failed step | an error | a red tint block with a red outline | the tint kept (L3, a failure, one block); the outline over (PAT-SURF, as 0.5.2 G3 did for the notice above it) | — | the tint without its edge |
| S16 | Agent access › a pool's access fold | always | a text "›" turned by hand | a chevron, kept (D-117 point 3), but not the app's (PR-11) | — | `FoldChevron`, the one every other fold draws |
| K1 | The switch (`Switch`, `SettingSwitch`) | on | the accent's fill | kept: the kit's switch; the accent marks what is on (rich dial, D-126 §1, AJ-E1558 F3) | — | — |
| K2 | The sidebar's pane tiles; a row's chip | always; while on | the accent's soft step; the pane shown its fill | kept: navigation and "on" (PAT-COLOR violet; AJ-E1558 F2, F4) | — | — |
| K3 | Switching › Hide them: "Recommended" | the default choice | the accent tag | kept: RC-3, one recommendation | — | — |
| K4 | A failed save's words (`text-danger role="alert"`, a `RowNote` warning after a failed click) | only after a click failed | red or amber words | kept: L3 feedback on the user's own action, gone on the next try; never in a resting pane | — | — |
| K5 | The searched row's tint | a search lands on a row | the accent's soft step for 2.4 s, once | kept: where the search landed (accent: selection), never loops | — | — |
| K6 | Models › the Bot's state line when the engine failed | failed | the amber ⚠ beside ink-2 words | kept: already L2's look (the Bot can't answer until it is fixed) | — | — |
| K7 | Models › a model's "Works well" (`ModelParts`) | a tested model | success words | kept: the models-screen mock's tested-tag vocabulary (AJ-E3812), a fact about a model the user is choosing (PAT-COLOR green: ready) | — | — |
| C1–C9 | Section cards (`PaneSection`: tone, `inset-ring-frame` transparent); rows (icon chip, ink title, muted line of why); footers in ink-2; segmented controls (the chosen segment's strong step); the search field (an input's quiet rim) and its results (a floating layer's rim); the "Set up…" for an optional permission (secondary, L0); the one filled primary on a pane (Advanced's Connect account, Agent access's Yes, let them work together); empty rows ("Nothing is muted", "Apps you add show here", "None yet"); the folds below | always | calm | compliant | — | — |

Count: 34 lines: 16 over the budget (S1–S16; S15 only its outline), 7
kept by design (K1–K7), 9 already calm (C1–C9, the folds counted once).

**A permission or sign-in at L2 (R2).** On this tree no Settings row
shows a permission or a sign-in that stops work: Settings › Accounts
links to the Accounts page, where each sign-in is shown (AJ-E3607's
pass); the exact window and the terminal's tabs are optional (Go to it
still brings the App forward), so they stay L0 with their Set up….
Nothing is made L2; the budget test holds that no word in a resting pane
is amber or red.

**Serious-choice tips (R2).** No "What does this mean?" tip (`Explain`)
sits in Settings; every fold that holds an explanation is the quiet
Disclosure (muted words until opened). Kept as is.

**Collapsibles on this tree** (D-117 point 3), every one kept: Sessions
› Terminal; Notifications › More: quiet hours; The Floor › More: Apps
hidden; Agent access › each pool's access; Privacy › each claim;
Advanced › Local cache's What's in it, Diagnostics' How fast AI Juggler
answers and each file in What the zip holds, Debug mode's The log's
newest steps; General › Updates' Go back to an earlier version (and a failed
update's Details); Models › the jobs a recommended or other model can't
do yet, and the approval's what changes; Agent access › Agent tools' details.

**One primary per pane (R2).** Read in the before captures: General,
Desktop apps, The Floor, Accounts, Sessions, Switching, Models,
Notifications, Privacy, Your Macs and Keyboard have none at rest; Agent
access has one (Yes, let them work together, while the agent tools are
unasked); Advanced has one (Connect account, signed out). The budget
test holds it on every pane.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic Accounts and projects), no home paths
- [x] No transcript content
