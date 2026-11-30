# Evidence manifest — AJ-E3613

Task: AJ-E3613 (First run, calm, E36, D-117). Status: **IN-PROGRESS**:
the audit (R1) is written before any change; the rest follows.

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) and reads D-117 with
D-126 as [`AJ-E3612`](../AJ-E3612/manifest.md) does for Settings.

## How D-117 and D-126 meet on first run (read 2026-11-30)

DESIGN-SYSTEM §2.3 lists "every wizard: … first run" and "Add an app,
Add a fresh app" under **Rich**, and the onboarding rule (2026-11-23)
asks for hand-holding: a step-by-step wizard, each Mac permission
explained, clips on the feature cards, the real logo, every OS prompt
announced before it appears. AJ-E3612's reading of the two rules holds
here, as it held for sheets (AJ-E3614):

- **Keep every rich dial** (MD-2): the wizard's steps column with the
  current step in the accent and each step's value, the eyebrow, the
  icon tiles, the tools' logos on their groups, the chosen card's ring
  (More options), the clips, the one Recommended word, filled secondaries
  beside the one primary. Calm attention here is not monochrome.
- **Status colour is the same in both modes**: amber only where work
  waits on the user, red only where something broke, each once per area.
  On first run the one L2 is an App still to sign in (on Sign in: work
  can't start on it until it does); the one L3 is a copy that couldn't
  come in (its outcome). A fact about a setup (a tool not installed yet,
  a sign-in that may have expired, a place the scan only partly checked,
  a folder that is very large) is a note: the quiet info glyph beside
  ink-2 words. The maintainer's ruling: an L1 note's icon is quiet
  everywhere; a status mark (✓) keeps its quiet hue on the glyph only.
- **One filled button per view**: the step's primary, last in the foot.
- **Containers**: areas by tone (PAT-SURF, CRD-3); choice cards and
  inputs keep their quiet edge; floating layers keep their rim; no amber
  box, no outline round a list, no row rules.
- **Nothing loops** (the clips play three times, then rest: MOT-2; the
  mark's rise plays once), and **every fold keeps its chevron**.
- **The OS prompts' priming** (PAT-OSP) keeps the registry's words and
  structure; only the shared look changes.

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at e16ddbb96. Fixture: a new install
(`ui/tests/visual/fixtures/first-run-calm.ts`): Claude Code's standard
folder in use now and two profiles (one whose sign-in may have expired),
a Codex folder while Codex itself isn't installed, OpenCode installed
with nothing set up, a Claude app profile open whose folder isn't known,
one place the scan could only partly check; Accessibility and Screen
Recording not asked; Bot's helper not set up and Apple's AI not checked
(H22's first check offered). Captures: `captures/first-run-*-before.jpg`
(the Welcome, every wizard step, a copy that failed, Accounts' Add an
app, its found step and Add a fresh app; 1280, and 1024 for the five a
newcomer meets first; both themes: `calm-captures.spec.ts`,
`AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3613`). The code read step by
step: `Welcome`, `setup/SetupWizard` and its steps, `FirstRun` and its
parts, `FreshAccountStep`, `AddProviderSheet`, `ai/BuiltInAiCard`,
`ai/EngineSetup`.

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| F1 | Your apps: "Codex itself isn't installed yet…" (`first-run-no-<tool>`, `first-run-no-cli`) | a tool's setups found, the tool not installed | an amber-filled box with an amber outline | over: COL-5 (amber is never a fill behind words); nothing waits: its setups can still come in, and the words say how to install it | the tool's group head ("Codex · 1", no "installed" words) | a note: the quiet info glyph and ink-2 words on the inset tone, no edge |
| F2 | Your apps: the list (`FirstRun` list, `ToolGroup`, `FreshGroups`) | always | an outlined card, a rule between rows, a rule between groups | over: CRD-3 (no card border), round 2's no row dividers | — | the list on its surface tone, rows apart by their padding, groups by their head's band |
| F3 | A row's "In use now", "Running in a terminal" (`FoundRow`); a profile's "Open now" (`DesktopRow`) | a setup open now | teal words | over: a plain fact in a status hue (COL-4); D-117's working mark is a still dot | — | a still teal dot beside the words in the row's muted ink |
| F4 | A row's Details (`FoundRow`) | always | a text "▸" turned by hand | a chevron, kept (D-117 point 3), but not the app's (PR-11, as AJ-E3612 S16) | — | `FoldChevron` |
| F5 | A row's "Couldn't bring in" / "Couldn't set up" (`RowState`, `DesktopRow`, `FreshRow`) and the outcome's reason (`first-run-failed`) | a copy failed | red words on the row and red words in the outcome | over: one failure said loud twice in one area | each other | the row's words in ink-2; the outcome's item the one L3 mark: a red ✕ before its name, its reason in ink-2 beside Try again |
| F6 | The outcome (`first-run-outcome`) | after a bring-in | an outlined card | over: CRD-3 | — | the surface tone, no edge |
| F7 | Where we looked: "Partly checked" (amber), "Couldn't check" (red) | a probe partly or not checked | amber or red words | over: a scan that couldn't look somewhere breaks nothing (L1) | the probe's own line | a note each: the quiet glyph, ink-2 words |
| F8 | Sign in: the list (`FirstRunSigninStep`) | always | an outlined card, a rule between rows | over: CRD-3, row rules | — | the surface tone, rows apart |
| F9 | Sign in: a row's "Not signed in yet" (`SigninRow`) | an App still to sign in | muted words | under: this is the one thing waiting on the newcomer (L2: no session can start on it until it signs in), said in the same grey as "Later" | the step's heading ("Sign in to 3 apps.") | the L2 mark (amber dot) beside ink words, once per App, `data-level="2"` |
| F10 | Sign in: "Finish signing in below" (`SigninRow`) | the sign-in under way | teal words | over: as F3 | the terminal card under it | a still teal dot beside ink words |
| F11 | Sign in, Your apps, Mac access, Meet Bot: "Signed in", "Brought in", "Set up", "Allowed" | done | green words (a ✓ before most) | over: a plain fact in a status hue (AJ-E3612 S3) | — | the ✓ in the success hue beside ink words |
| F12 | Mac access: each permission's card (`PermissionsStep`), Meet Bot's engine card (`MeetBotStep`) | always | a hairline ring round each card (0.5.1 F46: "every card the same quiet edge") | over: CRD-3 (cards by tone; the rich edge is for choice cards and inputs, and these are neither) | — | the surface tone, no ring |
| F13 | Meet Bot: the first check's "Checking…" (`BuiltInAiCard`), the engine setup's "Checking…" (`EngineSetup`) | while it checks | a spinner (`animate-spin`, loops) | over: nothing loops (D-117 rule 6, AJ-E3614 D11) | the words | the live dot (`dot-live`: breathes three times, then still) |
| F14 | Add apps: a done step's mark (`StepMarks`) | a step behind | a green-tinted disc behind ✓ | over: a fill behind an L1 mark (AJ-E3614 D12) | the step's words | the neutral tile (surface-3) with the ✓ in success |
| F15 | Add apps: Open now, not added yet (`DesktopApps`) | profiles seen open, not added | an outlined section, rules between rows | over: CRD-3, row rules | — | the surface tone, rows apart |
| F16 | Add an app (`AddProviderSheet`): Desktop | a desktop App | the accent chip | over: a kind tag is never the accent (AJ-E3604's Usual) | — | the neutral chip |
| F17 | Add an app: each tool's mark | always | a muted monochrome letter mark (`ToolMark`) | over the other way: rich mode leads a choice with its App's own logo in full colour (PAT-COLOR-4, -8; the requirement's "App icons in the App tone"); Your apps' groups already do | — | `ToolLogo` (the installed tool's icon, read at run time) |
| F18 | A folder picked (`FolderStep`): very large; already in AI Juggler; a duplicate | after Add from another folder… | an amber-filled box; outlined boxes | over: COL-5 (a large folder is a fact, L1), CRD-3 | — | a note on the inset tone; the inset tone without an edge |
| F19 | A folder picked: not a setup folder; moved | after the pick | a red tint with a red outline | the tint kept (L3, feedback on the pick, one block); the outline over (AJ-E3612 S15) | — | the tint without its edge |
| F20 | The Welcome's found line (`welcome-found`) | always | an outlined pill | over: a chip's edge (PAT-SURF-6: a tag is a fill) | — | the surface tone, no edge |
| K1 | The wizard's steps: the current step's accent disc, done steps' accent-soft ✓, the eyebrow in accent-hi | always | the accent | kept: D-126 (progress is the rich accent), the kit's `FlowSteps` (AJ-E3614 K6) | — | — |
| K2 | The one filled primary per step: Get started, Bring in N apps, Sign in to all N, Next, Turn on (Meet Bot, while the first check is offered; Next is then the filled secondary), Take the tour, Create and sign in, Continue | — | the accent's fill | kept: one per view (BTN-1) | — | — |
| K3 | Mac access: Allow (`variant="accent"`) | not allowed | the accent tint | kept: the step's own way to raise each prompt, tinted, never filled; the foot's Next stays the one fill | — | — |
| K4 | More options: the chosen card's ring | a placement chosen | `SELECTED_CARD` | kept: the rich highlight of a pick (D-126) | — | — |
| K5 | Feedback on the user's own click: a failed save, a scan that failed, a sign-in that failed (`text-danger role="alert"`) | only after a click failed | red words | kept: L3 feedback on an action, gone on the next try (AJ-E3612 K4) | — | — |
| K6 | The Welcome: the mark's rise (once), the clips (three plays, then still: MOT-2), the trust line's green shield, the icon tiles in the accent's soft step | always | motion once; the accent; green | kept: the onboarding rule's real logo and clips; nothing loops; the shield is a mark, not a status block | — | — |
| K7 | The setup wizard's header and foot: a divider under the header, over the foot | always | the divider | kept: the window's frame (a pinned header and foot), not a card's edge | — | — |
| C1–C8 | The wizard's frame and steps column; the group heads' band (surface-2) with the tool's logo and a select-all; the rows' tick, the App's dot and the Terminal/Desktop tags (neutral fills); Keep running's rows (the kit's switch); the tour's offer; Add a fresh app's field (an input's quiet edge); Add an app's choice rows (a choice card's quiet edge) and its sheet's rim; the folds below | always | calm | compliant | — | — |

Count: 35 lines: 20 over the budget (F1–F20; F9 under it, F19 only its
outline), 7 kept by design (K1–K7), 8 already calm (C1–C8, the folds
counted once).

**A sign-in needed at L2 once (R2).** Only on Sign in, once per App
still to sign in: its row's amber mark beside ink words. Your apps' row
says "Not signed in: you can sign in later" in muted words (a fact
before the App is in; nothing waits on it yet), and the steps column's
value ("None needed", "Later") stays neutral.

**Confidence levels as quiet glyphs and words (R2).** Found, Likely and
Guessed have been gone from every row since AJ-E1545 F18 and F29: a row
says where it came from in plain words under Details ("from its folder's
name"); a sign-in that may have expired says so in the row's muted words.
Nothing is loud here; kept as is.

**Collapsibles on this tree** (D-117 point 3), every one kept: Your
apps' Installed, not set up yet; each row's Details; More options; Where
we looked; Providers' terms; the Welcome's How it works; Add an app's
More; a sign-in row's ⋯ (its own words: the command, Sign in later).

**One primary per view (R2).** Read in the before captures: every step
has one filled accent button (the Welcome's Get started; Your apps'
Bring in N apps; Sign in's Sign in to all N; Mac access's Next; Meet
Bot's Turn on with Next as the filled secondary; Keep running's Next;
the tour's Take the tour; Add a fresh app's Create and sign in; the
outcome's Continue with N apps), and Add an app none (each tool its
secondary).
