# Evidence manifest — AJ-E3613

Task: AJ-E3613 (First run, calm, E36, D-117). Status: **IN-PROGRESS**:
R1–R4, R6 and R7 pass; R5 (the Sonnet persona glance and walk by hand, a
newcomer with 1 App and one with 3, verified by Opus) is **PENDING** for
the release walk batch (D-137).

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) and reads D-117 with
D-126 as [`AJ-E3612`](../AJ-E3612/manifest.md) does for Settings.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements in first run (Welcome, the scan and its found rows, Found / Likely / Guessed, the access step, Add provider and the fresh-Account step) against the budget | below, "The audit (2026-11-30, R1)"; before captures `captures/first-run-*-before.jpg` (`calm-captures.spec.ts`, `AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3613`, 17 scenes × 2 themes) | every loud element listed | 35 lines: 20 over the budget (one under it), 7 kept by design, 8 calm; committed before the first code change | PASS | 8fe5068c9 | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass: confidence levels as quiet glyphs and words (L1), a sign-in needed L2 once, one primary per step, cards without borders, App icons in the App tone; every collapsible kept, chevrons as D-117 point 3 | vitest `src/screens/first-run-calm.test.tsx` (7: open now a still dot, Details' chevron, ✓ beside ink words, a failed row quiet, a note's look, Where we looked's notes, Mac access's edgeless card and ✓ Allowed), `src/components/ai/built-in-ai-card.test.tsx` (a still dot while it checks), with every first-run, setup, AI, Bot and Models suite (`src/screens/first-run*`, `firstRunScan`, `fresh-account-settings`, `add-provider-sheet`, `welcome`, `first-run-policy`, `src/components/setup`, `src/components/ai`, `src/screens/settings/ai`, `src/components/bot`: 30 files, 324 tests); `pnpm lint` clean (FirstRun's prefer-tag-over-role baseline lowered 5 → 4: the large-folder note is a resting fact, no live region); platform, plain-words, terminology, design-tokens, rich-mode, native-controls, os-prompt and size-budget lints OK | as the requirement | all pass. Found, Likely and Guessed were already gone (AJ-E1545 F18, F29): nothing to calm; the sign-in L2 sits on Sign in only; one filled primary per step held by R3; every list and card on its tone; Add an app's tools now their logos; every fold kept, Details now the app's chevron | PASS | 2c6f60fe1 | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the first-run fixtures | `attention-budget.spec.ts` (xxi) on `FIRST_RUN_SCENES` (`fixtures/first-run-calm.ts`): 17 scenes × 2 themes (34 tests): (i)–(iii), amber or red words only a failed copy's ✕, three L2 marks on Sign in and none elsewhere, exactly the step's one filled primary (Add an app none), (viii), every note in sight L1 with ink-2 words and a muted glyph (two on Your apps, one beside a failed copy), (v), every fold's chevron at rest and focused | all hold | 34 passed (`AIJ_PW_PORT=4487`). A mutation run (the note's words back to the warning tone; the sign-in mark hidden) failed Your apps on "amber/red words … for 0 needs" and Sign in on the L2 count (0, expected 3); the code was restored and rebuilt | PASS | 5436e62fa | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe, both themes | the same tests' axe on each scene's area (the wizard, the Welcome, Add an app, the found and fresh steps; WCAG 2.0–2.2 A/AA), at 1280 and at 1024 for the five a newcomer meets first; no new token pairs (ink-2 words and a muted glyph on surface and surface-2, the success ✓ on surface, the L2 mark (a 6 px mark, not text), the danger ✕ on surface: all gated by `contrast.spec.ts`) | 0 critical or serious | 0 on every scene, both themes | PASS | 5436e62fa | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand (a newcomer with 1 App, one with 3), verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on first run: "Set up AI Juggler; is anything waiting on you?" | scores recorded | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (≥ 4 on every line) | below, "Design critique (R6)", VALIDATION §5's 19 lines | ≥ 4 on every line | lowest 4 | PASS | aca6ffdfe | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | `captures/first-run-*-{before,after}.jpg`, gallery fixture only, both themes, 1280 (and 1024 for five), the whole page; each opened by eye | a note per capture pair | 17 scenes × 2 themes: 8 changed on screen (24 after captures), Meet Bot, Keep running, the tour and Add a fresh app not (their after not kept), each described | PASS | aca6ffdfe | 2026-11-30 | Claude Opus (self) |

**Performance** (no regression on the first-run journey): the pass
changes classes, adds one small note component and one state helper,
swaps a glyph for the app's chevron and a spinner for a still dot; it
adds no read and no render. Not timed.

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

## Design critique (R6)

VALIDATION §5's lines, on the built steps (the after captures, the
budget's 34 runs, the code). First run is a rich surface, so line 19 is
scored.

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Job | 4 | Find what's here, bring it in, sign in, allow what helps, meet Bot, keep it running: every step still does its job end to end; nothing was removed or moved (D-118), only re-toned. |
| 2 | Prominence and prime space | 4 | Each step's title and its list lead; the facts that were amber boxes (a tool not installed, a place partly checked) now sit as quiet lines above or inside the list; the one thing waiting (a sign-in) is the one amber mark on its step. |
| 3 | Default and folding | 4 | The rare stays folded (Installed, not set up yet; More options; Where we looked; each row's Details; Providers' terms; How it works); every fold kept, Details gained the app's chevron. |
| 4 | Mode | 5 | Rich, as §2.3 registers every wizard and Add an app: the steps column in the accent, logos on the groups and now on Add an app's tools, the chosen card's ring, the clips; status colour at the calm setting both modes share (MD-2). |
| 5 | Matches the mock-up | 4 | The d126 kit's add-app and wizard captures (`addapp-*.png`, `start-*.png`): logo-led rows on their tone, a quiet note, the step's one primary last in the foot. Deviation, kept: Add an app's tool rows keep their quiet choice edge (AJ-E3614's reading of a choice card). |
| 6 | Areas and spacing | 4 | No box in a box and no row rules left on the steps seen: the found list, the sign-in list and the outcome sit on their tone, rows apart by their padding, groups by their head's band. |
| 7 | Colour | 5 | No amber or red at rest on any step (budget-held), only the sign-in's amber marks and a failed copy's one ✕; green only as a ✓ mark; teal only as a still dot; the accent for progress, the one primary, the chosen card and links. |
| 8 | Type and hierarchy | 4 | Title, lead, group head, row title, muted status line, notes in ink-2; unchanged by this pass. |
| 9 | Actions | 4 | One filled primary per step (Get started, Bring in N, Sign in to all N, Next, Turn on, Take the tour, Create and sign in, Continue with N); the rest filled secondaries or links; Allow stays the accent tint. |
| 10 | Serious and destructive choices | 4 | Make separate copies keeps its words and its card; a copy that fails says so once with Try again and Use it where it is instead; nothing destructive on these steps. |
| 11 | Doors and in-place | 4 | Install how, Choose its folder…, Use it where it is instead, Look again, Add from another folder… unchanged; each answer is where its fact is. |
| 12 | Words | 4 | Unchanged words; the notes keep theirs ("Codex itself isn't installed yet. You can bring these in now…"). |
| 13 | States and speed | 4 | Scanning, nothing found, a scan that failed, a copy that failed, a sign-in under way and done, a permission asked and allowed: each said once; the checks show a still dot, never a spinner. |
| 14 | Consistency | 5 | One note (`SetupNote`) for every L1 fact in first run, the look AJ-E3612 and AJ-E3614 gave theirs; the app's chevron, the still working dot and the ✓-beside-ink look the other passes use. |
| 15 | Accessibility by hand | 4 | axe clean on every scene both themes; every fold reached and focused by the budget with its chevron shown; a note is not a live region (a resting fact), a failure's outcome still is (`role="alert"`). |
| 16 | Hand walk | 4 | Driven at 1280 and 1024 in both themes on the new-install fixture, every step reached from the Welcome as a newcomer would, every capture described; the persona walk by hand is R5's. |
| 17 | System prompts | 4 | Mac access shows each dialog macOS will show and what to click before Allow; Turn on says "macOS may ask once"; Keep running names the login item's notice (PAT-OSP); unchanged. |
| 18 | Usability reasoning | 4 | The six answers hold on the built steps: (2)'s notes, still dot, ✓ Allowed, the sign-in marks and the failed copy's ✕ are what the captures show; (6)'s watch-fors are each visible. |
| 19 | Rich-mode colour | 4 | Logos on every group and on Add an app's tools, the accent's steps, the chosen card's ring, icon tiles on Mac access and Meet Bot (rich-mode lint OK); the pass took status hue off plain facts and left the rich accent whole, so first run is neither a Christmas tree nor monochrome. |

**Critique notes.** First run was mostly rich and calm after AJ-E1545
and its 0.5.1 critique; the noise left was status colour on facts (the
not-installed box, the partly-checked words, teal "in use" words, green
done words), a failure said twice, the one real need (a sign-in) said in
grey, and outlines round lists and cards. Left, with reasons: the first
check's card keeps its raised shadow on Meet Bot (it is also Home's
one-time card, and the one offer on its step, as AJ-E3612 left Agent
access's offer card); a sign-in row's ⋯ toggles its ways in place
without a chevron (it reads as a "more" control beside Sign in, not a
fold; the budget names it apart): both noted for the closing pass
(AJ-E3617). Add an app's provider rows keep their quiet edge (choice
cards, AJ-E3614's reading).

## Captures (R7): what changed in each

Gallery fixture only (the new install); `*-before.jpg` at 8fe5068c9's
tree, `*-after.jpg` after 2c6f60fe1. A scene whose after render showed
no change keeps its before only.

- **first-run-welcome-{1280,1024}-{dark,light}**: the found line ("We
  found Claude Code and OpenCode on this computer.") is a pill on its
  surface tone with no outline; the rest of the Welcome is unchanged.
- **first-run-wizard-apps-{1280,1024}-{dark,light}**: "Codex itself
  isn't installed yet…" is a note (a small muted ⓘ, ink-2 words, the
  inset tone), where it was an amber-filled box with an amber outline;
  the list has no outline and no rules between rows or groups; Default's
  "Running in a terminal" and the design profile's "Open now" are muted
  words after a small still teal dot, where they were teal words; each
  Details ends in the app's chevron, where it was a small "▸"; Where we
  looked's "Partly checked: one folder couldn't be read" is a note,
  where it was amber words.
- **first-run-wizard-apps-copies-failed-1280-{dark,light}**: work's row
  says "Couldn't bring in" in ink-2, where it was red; the outcome under
  the list (no outline now) names work after a red ✕ with "Disk full —
  this one couldn't be copied." in ink-2 under it, where the reason was
  red words; "Brought in" is ink words after a green ✓, where the words
  were green.
- **first-run-wizard-signin-1280-{dark,light}**: each of the three rows
  says "Not signed in yet" in ink after a small amber dot, where it was
  muted grey words; the list has no outline and no rules.
- **first-run-wizard-access-{1280,1024}-{dark,light}**: each permission's
  card sits on its tone with no hairline ring.
- **first-run-wizard-access-allowed-1280-{dark,light}**: as above, and
  "Allowed" is ink words after a green ✓, where the words were green.
- **first-run-add-an-app-1280-{dark,light}**: Claude Code and Codex lead
  with their own logos in full colour (OpenCode's letter tile where its
  icon isn't read), where each had a muted monochrome letter mark.
- **first-run-add-found-{1280,1024}-{dark,light}**: the list has no
  outline and no rules; Default's "Running in a terminal" after a still
  teal dot; each Details with the app's chevron.
- **No visible change** (before only): Meet Bot (the first check's
  spinner, now a still dot, shows only while it checks: vitest holds
  it), Keep running and the tour (byte-identical), Add a fresh app (its
  field's caret alone differed).
- **Not in a capture, held by vitest or the code instead:** a done
  step's mark on Add apps' step marks (the neutral tile), Open now, not
  added yet's list, a picked folder's notes and its tint without an
  edge, the engine setup's still dot.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic Apps and paths under /Users/you), no home paths
- [x] No transcript content
