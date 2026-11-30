# Evidence manifest — AJ-E3612

Task: AJ-E3612 (Settings, calm, E36, D-117). Status: **IN-PROGRESS**:
R1–R4, R6 and R7 pass; R5 (the Sonnet persona glance and walk by hand,
verified by Opus) is **PENDING** for the release walk batch (D-137).

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) (audit, calm pass,
budget, contrast and axe, persona walk, critique, captures).

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements in Settings (every pane, search, the Privacy page) against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/settings-*-before.jpg` (`calm-captures.spec.ts`, `AIJ_CALM_CAPTURE=before`, every pane at 1280 and 1024 and the search, both themes) | every loud element listed | 34 lines: 16 over the budget, 7 kept by design, 9 calm; committed before the first code change | PASS | 0a005022d | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass: panes without card borders; switches and segmented controls filled; one primary per pane; a missing permission or sign-in at L2 once; Serious-choice tips muted until opened; every collapsible kept, chevrons as D-117 point 3 | vitest `src/screens/settings/keep-alive.test.tsx` ("says a paused Keep alive and an App that can't start as notes, never amber"), `desktop-apps.test.tsx` (the exact window's ✓ On, no green pill), `renewal-differs.test.tsx` (a note beside Choose…), `local-cache.test.tsx` (a disk nearly full a note), `src/components/backup-restore.test.tsx` (the other-computer warning without an amber fill), with all of `src/screens/settings` and `settings-sections`, `privacy-page`, `settings-screen`, `settings-revert`, `renewal`, `renewal-twins`, `diagnostics`, `cloud-backup`, `privacy-card`, `runtime-settings`, `notification-views`, `pools`, `floor-list` (30 files, 248 tests); `pnpm lint` clean on every file touched; platform, plain-words, design-tokens and rich-mode lints OK | as the requirement | all pass. Cards were already borderless (AJ-E1558 F1) and switches and segments filled (F3, F53): kept; the one primary per pane held by R3; no row shows a permission or sign-in that stops work, so nothing is L2 (audit); no Serious-choice tip sits in Settings, every fold the quiet Disclosure; every fold kept, the pool access fold now the app's chevron | PASS | 6b4bfb144 | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the Settings fixtures | `attention-budget.spec.ts` (xvii) on the Settings world (`openSettingsPane`): all 13 panes at 1280 and 1024, both themes (52 tests), the folds counted on five panes and a search that dims (4 more): (i)–(iii), no amber or red words in a resting pane, every note L1 (ink-2 words, a muted glyph), the Desktop apps' two notes, exactly the panes' filled primary (Agent access's offer, Advanced's Connect account; none elsewhere), every switch filled exactly while on, no chosen segment in a loud fill, (v), every fold's chevron at rest and focused | all hold | 56 passed (3.5 min, `AIJ_PW_PORT=4467`). A mutation run (the paused note back to the warning tone, the pool fold's chevron hidden) failed Desktop apps on "amber/red words … for 0 needs" and Agent access on "chevron of Work together", then the code was restored | PASS | 2a47eba23 | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe, both themes | the same tests' axe on `[data-testid='settings-screen']` (sidebar and pane, WCAG 2.0–2.2 A/AA) on every pane at 1280 and 1024 and while searching; no new token pairs (ink-2 words and a muted glyph on the card's surface, the success ✓ on the neutral chip's surface-2, the warning ⚠ on surface-2: all already gated by `contrast.spec.ts`) | 0 critical or serious | 0 on every pane, both themes, both sizes | PASS | 2a47eba23 | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on Settings: "Turn Keep alive back on for the Lab profile; is anything here asking for you?" | scores recorded | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (≥ 4 on every line) | below, "Design critique (R6)", VALIDATION §5's 19 lines | ≥ 4 on every line | lowest 4 | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | `captures/settings-*-{before,after}.jpg`, gallery fixture only, both themes, 1280 and 1024, the whole page; each opened by eye (the Privacy claims and Advanced's Backup also cropped and compared) | a note per capture pair | 27 scenes × 2 themes: 5 panes changed (20 after captures), 8 panes and the search byte-identical after (their after not kept), each described | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

**Performance** (no regression): the pass changes classes and one
glyph, swaps two hand-drawn buttons for the kit's and adds a note tone;
it adds no read and no render. Not timed.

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

## Design critique (R6)

VALIDATION §5's lines, on the built panes (the after captures, the
budget's 56 runs, the code). Settings is a rich surface, so line 19
is scored.

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Job | 4 | Find one setting and see what is on: every pane still does its job end to end; nothing was removed, only re-toned. |
| 2 | Prominence and prime space | 4 | The section titles and the rows' titles lead; the facts that were amber (paused, can't start) now sit under their row's words, where they belong; nothing niche moved up. |
| 3 | Default and folding | 4 | The rare stays folded (Terminal, quiet hours, What's in it, the timings, each claim, each pool's access); every fold kept, one gained the app's chevron. |
| 4 | Mode | 5 | Rich, as §2.3 registers it, with §2.2's dials: icon chips, logos, the switch and the lit chip in the accent, filled secondaries; status colour at the calm setting both modes share (MD-2: one dial adjusted, nothing swung). |
| 5 | Matches the mock-up | 4 | The d126 kit's Settings (`notif-*.png`): rows with chips, the kit's switch, a quiet info note ("None showing? Allow…") as our notes now draw it. Deviation, kept from AJ-E1558: no side preview column on Notifications (a separate task's). |
| 6 | Areas and spacing | 4 | No box in a box left in the panes seen (Muted, the Floor's hidden Apps, the Privacy claims now on their card's tone, spaced); Advanced's per-App cleanup groups stay inner tones (a group inside a section, not an outline). |
| 7 | Colour | 5 | No amber or red in a resting pane on any of the 13 (budget-held); green only as a ✓ mark; the accent only for on, chosen, where you are, the one primary and links; App icons in full colour. |
| 8 | Type and hierarchy | 4 | Title, section, row title (ink, medium), line of why (muted), notes (ink-2, label size); unchanged by this pass. |
| 9 | Actions | 4 | One filled primary at most per pane (Agent access's offer, Advanced's Connect account), the rest filled secondaries; Backup's two buttons now the kit's. |
| 10 | Serious and destructive choices | 4 | Unchanged: Clear cache, Re-create the office, restore and uninstall ask first with what they do; the restore sheet's other-computer consequence is now a neutral panel with its ⚠, read rather than alarming. |
| 11 | Doors and in-place | 4 | Open Accounts, Open its page, Manage watches, Choose… (renewal) unchanged; each setting is changed where it is shown. |
| 12 | Words | 4 | Unchanged words; the notes keep theirs ("Open it to start it and keep it alive again."). |
| 13 | States and speed | 4 | Empty rows said once (Nothing is muted, None yet, Apps you add show here); reading states unchanged. |
| 14 | Consistency | 5 | One note tone (`RowNote tone="note"`) for every L1 fact in Settings; the kit's Button and FoldChevron replace two hand-made parts. |
| 15 | Accessibility by hand | 4 | axe clean on every pane both themes and sizes; every fold reached and focused by the budget with its chevron shown; a note is not a live region (a resting fact), a failed step still is. |
| 16 | Hand walk | 4 | Driven at 1280 and 1024 in both themes on the Settings world, every pane opened from its sidebar row and the search used, every capture described; the persona walk by hand is R5's. |
| 17 | System prompts | 4 | Set up… (Accessibility) and the terminal-tabs switch (Automation) are the only prompts, each primed in its row and in `os-prompts.md`; unchanged. |
| 18 | Usability reasoning | 4 | The six answers hold on the built panes: (2)'s notes and ✓ On are what the captures show; (6)'s watch-fors are each visible (the paused note, ✓ On, the violet switches, the restore panel in vitest). |
| 19 | Rich-mode colour | 4 | Every row keeps its chip lit while on, the pane tiles their violet, choices their icons (rich-mode lint OK); the pass took status hue off plain facts and left the rich accent whole, so Settings is neither a Christmas tree nor monochrome. |

**Critique notes.** Settings was already mostly calm after AJ-E1558's
rich pass; the noise left was status colour on facts (two amber notes
on Desktop apps, a disk note, a renewal mismatch, green pills) and a
few outlines the rich pass missed (the Privacy claims, two boxed lists,
Backup's buttons). Left, with reasons: the Agent tools offer card's
raised shadow on Agent access (the one offer on the pane; it is the pool
wizard's own question, `TeamToolsQuestion`, shared with the pool setup,
so its look moves with the wizard, not here);
the Exact window row ignores the OS card's "reopen" state (it offers
Open System Settings where first run offers Reopen AI Juggler and its
note): not a loudness question, logged in the hand-back for a fix.

## Captures (R7): what changed in each

Gallery fixture only (the Settings world); `*-before.jpg` at 0a005022d's
tree, `*-after.jpg` after 6b4bfb144. A pane whose after render was
byte-identical to its before keeps its before only.

- **settings-desktop-apps-{1280,1024}-{dark,light}**: Your apps' Claude
  app · Lab line "Open it to start it and keep it alive again." and
  Claude app · Old's "Can't be started from here: its folder is gone."
  are ink-2 words after a small muted ⓘ, where both were amber words
  after an amber ⚠; the rows, their Start, Keep alive and ⋯ are
  unchanged. (The exact window says ✓ On only once allowed: not in this
  fixture; vitest holds it.)
- **settings-notifications-{1280,1024}-{dark,light}**: Muted's two rows
  (Finished sessions, payments-api) sit on the card itself, apart by
  space, where they were an outlined box inside the card with a rule
  between them.
- **settings-privacy-{1280,1024}-{dark,light}**: What it reads, What it
  changes, What it sends and What it never does are the Settings card's
  tone with no outline or drop shadow, each claim apart by space with no
  rule between claims; every claim keeps its chevron.
- **settings-advanced-{1280,1024}-{dark,light}**: Backup & restore's
  Back up now… and Restore from a backup… are the kit's filled secondary
  buttons, where they were hand-drawn outlined ones (with an accent edge
  on hover); the rest of the pane is unchanged (Connect account stays
  its one primary).
- **settings-agent-access-{1280,1024}-{dark,light}**: each pool's "Work
  together" fold ends in the app's chevron (the svg every fold draws),
  where it was a text "›".
- **Unchanged, byte-identical** (before only): General, The Floor (no
  App hidden in this fixture, so its list isn't drawn), Accounts (no
  renewal mismatch here), Sessions, Switching, Models, Your Macs,
  Keyboard, and the search (settings-search-1280).
- **Not in a capture, held by vitest instead:** the restore sheet's
  other-computer panel, Diagnostics' What the zip holds and its timings,
  the cloud error, the disk-nearly-full note, the renewal mismatch, the
  Moving section's ✓ Checked.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic Accounts and projects), no home paths
- [x] No transcript content
