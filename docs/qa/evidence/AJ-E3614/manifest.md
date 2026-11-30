# Evidence manifest — AJ-E3614

Task: AJ-E3614 (Sheets, dialogs and toasts, calm, E36, D-117). Status:
**IN-PROGRESS**: R1–R4, R6 and R7 pass; R5 (the Sonnet persona glance and
walk by hand, verified by Opus) is **PENDING** for the release walk batch
(D-137).

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) and reads D-117 with
D-126 as [`AJ-E3612/manifest.md`](../AJ-E3612/manifest.md) does.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements in every sheet, dialog, popover and toast against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` (`calm-captures.spec.ts`, `AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3614`: the 27 dialogs N1 opens at 1280, the six busiest at 1024 too, the palette, its preview and its offline line, the update and offline banners, a toast with Undo and a failed one, both themes; 82 captures); the dark 1280 set read by a Sonnet pass and the findings checked by eye and in the code | every loud element listed | 45 lines: 26 over the budget, 11 kept by design, 8 calm; committed before the first code change | PASS | 24d30468d | 2026-11-30 | Claude Opus (self) |
| R2 the calm pass: one filled primary per sheet; destructive actions red text on a ghost or bordered button, filled only in a destructive confirm; toasts neutral except an L3 one; banners at their level, one tinted block at most; every collapsible kept, chevrons as D-117 point 3 | the fixes D1–D26 below; vitest `src/components/sheets-calm.test.tsx` (7: the toasts' marks and boxes, a failure L3 with the broken Alert's tint and no outline, a note's banner without the fill, the summary panel and the carried tiles, the still running step, the notice marks and tones), `notification-views`, `palette-dialog`, `switch-where`, `limit-dialog` updated to the calm look, with all 87 files that cover the touched components (822 tests); `pnpm lint` clean on every file touched; platform, plain-words, terminology, design-tokens and rich-mode lints OK on them; `debt_baseline.py` no new debt of mine | as the requirement | all pass. One fill per sheet held by R3; destructive actions keep the kit's danger button (the ruling), the kill confirm its red fill; a failure is the one loud toast; the info banner's main action the filled secondary; the limit's carries-over, Why this order? and the rules diff's Show changes gained a chevron, no fold lost one | PASS | 7cb8ca5ac, 9513531c7 | 2026-11-30 | Claude Opus (self) |
| R3 the attention-budget test extended to the sheet and dialog fixtures | `attention-budget.spec.ts` (xix) on `fixtures/sheets-calm.ts`: N1's 27 dialogs at 1280 (six at 1024 too), the palette (1280, 1024), its preview and offline line, the update and offline banners, a toast with Undo and a failed one, both themes: (i)–(iii) on the shown one, amber or red only where its level says, danger buttons counted apart, ≤ 1 filled accent button (a note's banner and a toast none), (viii), every note L1 (ink-2, muted glyph), (v), (vii), axe | all hold | 82 passed (11.3 min, `AIJ_PW_PORT=4479`). A mutation run (the recovery warning back to its amber fill, the palette row back to the accent) failed "amber fills" and "something chosen in a loud fill", then the code was restored. Home's, the rail's, the header's, a session page's and two Settings panes' budgets re-run after the notice marks changed: 42 passed | PASS | 9ad350694 | 2026-11-30 | Claude Opus (self) |
| R4 contrast and axe, both themes | the same tests' axe on each scene's area (WCAG 2.0–2.2 A/AA) once what arrives has settled; no new token pairs (ink-2 and muted on surface-2; the kit's secondary on surface-2, already the limit's and Settings'; the broken Alert's tint, already the banner's) | 0 critical or serious | 0 on every scene, both themes, both sizes | PASS | 9ad350694 | 2026-11-30 | Claude Opus (self) |
| R5 a Sonnet persona glance (5 s and 10 s) and walk by hand, verified by Opus | `docs/qa/0.5-walks/calm-glance.md` on New session, Switch account…, the limit and a failed toast | scores recorded | not run | PENDING: the release walk batch takes every screen pass's walk in one round (D-137) | — | 2026-11-30 | — |
| R6 the design-quality critique (≥ 4 on every line) | below, "Design critique (R6)", VALIDATION §5's 19 lines | ≥ 4 on every line | lowest 4 | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |
| R7 before and after captures, each with what changed | `captures/*-{before,after}.jpg`, gallery fixtures only, both themes; each after pair compared by a Sonnet pass and the dark set opened by eye, its findings checked (one fixed: the summary panel's tags) | a note per capture pair | 41 scenes × 2 themes (+ six at 1024): 26 scenes changed (52 after captures kept), 15 byte-identical or changed only in the dimmed screen behind (their after not kept), each described below | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

**Performance** (a sheet opens in ≤ 150 ms, no regression): the pass
changes classes, swaps hand-drawn buttons for the kit's, adds three
chevrons and an Alert in two places; it adds no read and no render. Not
timed.

## How D-117 and D-126 meet on sheets (read 2026-11-30)

DESIGN-SYSTEM §2.3 puts every wizard (Switch, Add a machine), every
create and add sheet (New session, New project, Add an app), every edit
sheet and the decision dialogs (the limit, identity mismatch, the
isolation offer, worktree and switch set-up offers) under **Rich**; it
puts the toasts, the notification centre and the palette under **Calm**.
The reading AJ-E3612 gave Settings holds here:

- **Keep every rich dial** (MD-2): the header icon tile, the logos on
  choices, the chosen card's accent ring, the current step's accent, the
  one Suggested or Recommended tag, filled secondaries beside the one
  primary, Cancel ghost.
- **Status colour is the same in both modes**: amber only where work
  waits on the user, red only where something broke, each once per area.
  A fact about a choice is a note (L1). The maintainer's ruling for this
  task: an L1 note's icon is quiet everywhere (the muted info glyph
  beside ink-2 words; a status mark such as ✓ keeps its quiet hue on the
  glyph only, never a fill).
- **One filled button per view**: the sheet's primary. A banner or toast
  never spends it (a note's action is a filled secondary). Destructive
  actions keep their danger style (the tinted danger button; the red
  fill only in a destructive confirm, never the default).
- **Containers**: the summary panel is `surface-2` with no ring and no
  rules (DESIGN-SYSTEM §2.2 and §8, PAT-SER-5); choice cards and inputs
  keep their quiet edge; floating layers keep their rim; no amber or
  coloured outline, no box in a box, no row rules.
- **Nothing loops**, and **every fold keeps its chevron** (D-117 point 3).
- **The OS-prompt priming sheets** (PAT-OSP, `docs/design/os-prompts.md`)
  keep the registry's words and structure; only the shared look changes.

## The audit (2026-11-30, R1)

Tree: `release/0.5.4` at b9e5fcb86 (with the other builders' work in
progress on the switch flow). Fixtures: allStatuses and each N1 case's
seams (`ui/tests/visual/fixtures/dialog-cases.ts`, moved there unchanged
from `dialog-fit.spec.ts` so the calm pass opens the same dialogs), and
`fixtures/sheets-calm.ts` for the palette, the banners and the toasts.
Inventory (every sheet, dialog, popover and toast the app draws, by
file): New session (`screens/NewSession.tsx`, `new-session/`), the switch
(`SwitchFlow`, `switch/*`, `SwitchBackFlow`, `CrossMachineSwitch*`),
Continue on another account (`ContinueDialog`), the limit
(`LimitDialog`), quit (`QuitSheet`), delete (`DeleteInstanceDialog`),
restart or quit an App (`RestartApp`), stop a process (`KillSheet`) and
clean up a session's leftovers (`GroupCleanupSheet`), the wrong account
(`IdentityMismatchDialog`), a folder of its own (`IsolationOfferDialog`),
remove a worktree (`WorktreeGit`), Copy settings (`AccountSettingsSheet`,
`SwitchSetupList`), New project, Add an app, Report a bug, Rules and MCP
servers (`ProjectSyncSheet`), the recovery code (`RecoveryCodeSheet`),
the restore plan (`BackupRestoreCard`), Move to pool and New pool
(`PoolSheet`), keep a project apart, Re-create the office, Add a machine,
a model's download, usage statistics asked again, the OS-prompt priming
sheet (`OsPromptSheet`), confirms (`ConfirmSheet`, `MarkSheet`), the
palette (`GoToPalette`, `palette/`), the notification centre's rows
(`NoticeRow`), the banners (`Banner` over `Alert`, `OfflineBanner`), the
toasts (`ToastStack`), the Ask card (`AskCard`).

| ID | Element | Condition | Kind | Loud? | What it repeats | Fix |
|---|---|---|---|---|---|---|
| D1 | Toasts: the mark (`ToastStack` TONE_MARK) | every toast | a 20 px circle filled in the tone's soft step (accent for a plain result, green, amber, red) | over: a fill behind a mark; amber is never a fill (COL-5); a plain result is L0 | the words | the glyph alone in its quiet hue (muted ✓, success ✓, amber !), no circle fill; an error's ✕ in red |
| D2 | Toasts: an error | a failure | a red outline round the toast, the soft red circle | the tint kept (L3, one block); the outline over (PAT-SURF, as AJ-E3612 S15) | — | the toast tinted danger-soft over its surface, its rim the hairline, a red ✕ |
| D3 | Toasts: the time bar | a toast that counts down | the accent, 2 px, running down | over: the accent is for the primary, links, focus and selection | Undo's seconds | the bar in muted (still once, `forwards`, never loops) |
| D4 | Palette: the highlighted row | the row ↑↓ rests on (`aria-selected`) | the accent's soft fill, its words accent-hi | over: a list's selection is the selected look (PAT-SURF-3, budget viii) | — | `SELECTED_FILL`, words ink |
| D5 | Palette: "AI Juggler's service isn't answering" | offline | an amber-tinted strip | over: an amber fill (COL-5); the window's banner already says it (L3, once) | the offline banner | a note: the quiet info glyph, ink-2 words, on surface-2 |
| D6 | Banners: an info banner's action (`Banner` `primary`) | an update available or installed, a parked session's reset | a filled accent button | over: a note never spends the view's one fill (Home's is its first need's) | Home's primary | at the info level `primary` draws the filled secondary; amber and red banners keep it |
| D7 | Banners: the meter on an info banner | — (no caller today) | the accent | over, as D3 | — | muted |
| D8 | The switch's summary panel (`switch/Facts` FactPanel): Move or Copy, the wizard, the done step, cross-machine | always | the accent's soft fill, hairline rules between rows, plain facts' icons in accent-hi | over: DESIGN-SYSTEM §8 draws it `surface-2`, no ring, no rules (PAT-SER-5); the accent isn't a fact's colour | — | `surface-2`, rows apart by space, a plain fact's icon muted (done and warn keep their hue on the glyph) |
| D9 | The switch: what's carried, the summary's mark (`CarrySummary`) | nothing stays behind | a green-tinted tile behind ✓; the headline on an accent-tinted card | over: a fill behind an L1 mark; an accent block | the words | the neutral tile with the ✓ in success; the headline on surface-2 |
| D10 | The switch: each carried thing's tile (`carry-marks` CARRY_TONES) | goes along, recreated, not there yet | green, accent and **amber** soft fills behind the icon | over: an amber fill (COL-5), tints behind plain facts | the tags' words | one neutral tile (surface-3), the icon's hue: success, ink-2, muted (not there yet is a note), ink-2 |
| D11 | The switch: a step under way (`switch/StepParts`) | running | a spinner (`animate-spin`, loops) | over: nothing loops (D-117 rule 6) | the step's words | the live dot (`dot-live`: breathes three times, then still), as AJ-E3611 did for a turn's step |
| D12 | The switch, done: the success tile | switched | a 40 px green-tinted tile | over: a fill behind an L1 mark | the title | surface-2 tile, ✓ in success |
| D13 | The limit (`LimitDialog`): Continue now | a target exists | an accent-tinted card | over: an accent block; the Suggested tag and the filled button already lead | the primary | surface-2, no edge |
| D14 | The limit: Wait for the reset; Parked | always; after Park | outlined cards | over: PAT-SURF-1 | — | surface-2, no edge |
| D15 | The limit: "Ready to continue in …" | a target prepared | green words | over: a plain fact in a status hue (COL-4) | — | ink-2 words after a success ✓ |
| D16 | New session: the stated choice (`StatedChoice`) | always | an accent-tinted card | over: an accent block; it is the sheet's summary panel | — | surface-2 |
| D17 | New session: the low-room note (`ChoiceNotes`) | the App is low, nothing depends on it yet | the amber ▲ beside ink words | over: low runway nobody depends on is L1 (`attentionLevel`); out of room and not signed in stay L2 (the launch would stop) | — | the quiet info glyph; the notes without the rule above them |
| D18 | The wrong account (`IdentityMismatchDialog`) | a sign-in changed | an amber outline round the whole dialog, ⚠ in ink, the facts in an outlined box, hand-drawn outlined Check again and Cancel, later ways out accent-tinted | over: a bright outline (PAT-SURF-8), a box in a box, hand-made buttons (PR-11), accent blocks | — | the dialog's rim; the ⚠ amber (its one L2 mark); the facts on surface-2; the kit's secondary and ghost; later ways out filled secondary; the first stays the one fill |
| D19 | A folder of its own (`IsolationOfferDialog`) | another session in the project | hand-drawn outlined Cancel and a hand-drawn primary | over: PR-11 | — | the kit's ghost and primary (its `data-primary` kept) |
| D20 | The recovery code (`RecoveryCodeSheet`) | first backup | an amber fill with an amber outline behind the warning; hand-drawn outlined Copy and Save… | over: COL-5, PR-11 | — | the consequence on surface-2 with its ⚠ in amber (AJ-E3612 S12's look); the kit's secondary |
| D21 | Switch back (`SwitchBackFlow`) | the original gone; keep it running; a failed return | amber-outlined boxes of amber words; "Return didn't complete" amber; the plan's tag accent-tinted | over: the first two are facts of a choice (notes), a failed switch is L3 (red, once: its ✕), outlines, an accent tag | — | two notes; the failed title in ink after a red ✕, its words ink-2 with no box; the tag neutral |
| D22 | Clean up what a session left (`GroupCleanupSheet`) | a PID that changed hands | "Won't stop it: …" in amber on every row; rules between rows | over: the safety check refusing is a fact (L1), repeated ×4 | the disabled Stop | a note per row (quiet glyph, ink-2); rows apart by space |
| D23 | Stop a process (`KillSheet`) | refused; a group | the refusal on a red tint with a red outline; outlined member rows; "not started by AI Juggler: left running" amber | over: the refusal is the check working (no work lost); a reassurance in amber | — | the refusal on surface-2 with no edge; member rows spaced on surface-2; "left running" ink-2 |
| D24 | Copy settings (`SwitchSetupList` verdict tags) | each setting | "Can copy" and "Can set up" green-tinted, "You turn it on" accent-tinted, "Needs a step from you" amber words | over: plain facts as status pills (AJ-E3612 S3); a later step nothing waits on is L1 | — | neutral tags; ✓ in success before Can copy and Can set up |
| D25 | Rules and MCP servers (`ProjectSyncSheet`) | a rules file differs | "1 rules file differs" and "Differs from CLAUDE.md" amber; the master row accent-tinted | over: a fact (L1); the master is a choice (the selected look) | — | ink-2 words; the master row `SELECTED_FILL` (the diff's own green and red bands are data, kept) |
| D26 | The notification centre's rows (`NoticeRow` NoticeMark) | every notice | 32 px tiles filled amber, red, green, violet, teal | over: amber fills (COL-5), a tint behind every mark | the row's words | one neutral tile, the icon's hue: amber for an ask or a warning, red for a stop, success for done, muted for news |
| K1 | The one filled primary in each sheet (New session's Start, the switch's Next and Switch, the limit's Continue, Quit anyway, Move, Copy 3 settings, Keep apart, Re-create, Restore, Save, Apply, the wrong account's first way out) | — | the accent's fill | kept: one per view (BTN-1; dialog-fit check 8) | — | — |
| K2 | Destructive actions: Delete permanently, Restart, Discard and remove, Stop N checked processes, Clear (the tinted danger button); the kill confirm (the red fill) | — | red | kept: the maintainer's ruling (danger style stays); the red fill only in a destructive confirm, never the default | — | — |
| K3 | Move or Copy's "Both Apps restart" Alert | the move restarts Apps with work running | needs-you (amber edge and bell) | kept: DESIGN-SYSTEM §8, the one amber place, only when true | — | — |
| K4 | The offline banner (`OfflineBanner`) | the service not answering | broken (red tint, ✕) | kept: L3, once in the window | — | — |
| K5 | The Ask card (`AskCard`) | an open ask | amber kind words and the L2 dot; the first allow filled only when it leads | kept: L2 once per card (0.5.1 F59); Deny and stop keeps its danger style | Home's and the session's budgets hold it | — |
| K6 | Rich dials: header icon tiles, the switch's from → to strip, step marks (current filled accent), the chosen card's ring, the Recommended, Suggested and Fastest tags, a model's download progress | — | the accent | kept: D-126 (selection, progress, previews, one recommendation) | — | — |
| K7 | Keyboard focus: the palette's field, Quit's Cancel, Report a bug's text box | focused | the accent ring | kept: focus | — | — |
| K8 | Rules and MCP servers: the diff's added and removed lines | a diff open | green and red bands | kept: data (a diff), not status | — | — |
| K9 | Feedback on the user's own click: a failed save, quit or launch (`text-danger role="alert"`, a failed set-up result) | only after a click failed | red or amber words | kept: L3 feedback on an action, gone on the next try (AJ-E3612 K4) | — | — |
| K10 | Kill and clean up: "may lose unsaved work" | a process with unsaved state | amber words | kept: the consequence of a destructive choice the user is about to make (L2: decide first) | — | — |
| K11 | Keep a project apart: the diagram's group edge | always | a violet outline | kept: the pool diagram's own drawing (an illustration, D-126 KIT) | — | — |
| C1–C8 | DialogFrame (fixed header and footer, the rim of a floating layer); choice cards and inputs (a quiet edge); Cancel ghost, secondaries filled; empty and blocked lines; Continue on another account's target cards; the OS-prompt priming sheet; Re-create the office, Move to pool, Add a machine, Prices (its empty table's outline is Usage's, AJ-E3608); the folds below | always | calm | compliant | — | — |

Count: 45 lines: 26 over the budget (D1–D26; D2 only its outline), 11
kept by design (K1–K11), 8 already calm (C1–C8, the folds counted once).

**Collapsibles on this tree** (D-117 point 3), every one kept: New
session's More options and its folder and App pickers; the switch's
Carries row and each "What does this mean?"; Copy settings' five "What
does this mean?"; Report a bug's "Goes with it" and "The whole report";
a model download's "What changes if I add it?"; the kill sheet's
Details; Add an app's More; keep apart's "What does this mean?". The
limit's "see what carries over" is an inline words-fold that never had
a chevron (it reads as a link in its sentence): left, noted for the
critique.

**One primary per view.** Read in the before captures: every dialog has
at most one filled accent button, except where a banner adds a second
over a screen (the update banner's Review on Home: D6). The palette has
none at rest (its preview's Open is the one fill while a preview shows).

## Design critique (R6)

VALIDATION §5's lines, on the built sheets (the after captures, the
budget's 82 runs, the code). Most sheets are rich surfaces (§2.3), so
line 19 is scored; the palette and the toasts are calm ones.

| # | Line | Score | Why |
|---|---|---|---|
| 1 | Job | 4 | Each sheet still asks its one question end to end (start, switch, continue, quit, confirm a destructive step); nothing removed, only re-toned. |
| 2 | Prominence and prime space | 4 | The one decision leads: the primary, the chosen card, the Suggested tag. The summary panel no longer competes with the choice above it. |
| 3 | Default and folding | 4 | Every fold kept; three gained the app's chevron (the limit's carries-over, Why this order?, the diff's Show changes). |
| 4 | Mode | 5 | Rich sheets keep §2.2's rich dials (icon tiles, logos, the chosen card's ring, step marks, Recommended); the palette and toasts calm; status colour the same in both (MD-2). |
| 5 | Matches the mock-up | 5 | DESIGN-SYSTEM §8's worked Move or Copy now matches its drawing: a surface-2 summary panel with icon, muted label and ink value rows, no ring, no rules; the needs-you Alert the one amber. |
| 6 | Areas and spacing | 4 | No box in a box left in the sheets seen (the wrong account's facts, the limit's cards, the kill sheet's members, the clean-up rows); rows apart by space. |
| 7 | Colour | 5 | Amber only on the Move's restart Alert, the wrong account's and the backups' ⚠ and New session's out-of-room or signed-out ▲; red only a failure (the toast, a failed return, the offline banner); green only as a ✓; the accent only for the primary, links, focus, the chosen card and the current step. |
| 8 | Type and hierarchy | 4 | Unchanged: titles, section labels, values in ink, labels muted; a failed return's title in ink with the broken Alert below. |
| 9 | Actions | 4 | One filled primary per view everywhere measured; the info banner's Review and Restart to update are filled secondaries; Cancel ghost; the hand-made buttons (the wrong account, the isolation offer, the recovery code) are the kit's. |
| 10 | Serious and destructive choices | 4 | Destructive actions keep the danger button and the kill confirm its red fill, never the default; the recovery code's and the restore's consequences say it on a neutral panel with their ⚠. |
| 11 | Doors and in-place | 4 | Unchanged: Switch account…, Choose another app, Sign in first, Check again, Show me how. |
| 12 | Words | 4 | No words changed; the notes keep theirs ("Won't stop it: …", "not started by AI Juggler: left running"). |
| 13 | States and speed | 4 | Running, done and failed states each said once: the step's still dot, the done tick on the inset tone, a failed return as the broken Alert; empty and blocked lines unchanged. |
| 14 | Consistency | 5 | One summary panel (FactPanel) for every switch screen, one Alert for notes and failures, one note look (the quiet glyph beside ink-2 words), one neutral tile for every carried thing and every notice. |
| 15 | Accessibility by hand | 4 | axe clean on every scene both themes; every fold reached and focused by the budget with its chevron; toasts and notes keep their live regions as before (a note in a sheet is not one). |
| 16 | Hand walk | 4 | Every scene driven at 1280 (and 1024 for six) in both themes from the gallery fixtures and each capture pair described; the persona walk is R5's. |
| 17 | System prompts | 4 | The OS-prompt priming sheet is untouched in words and structure (PAT-OSP); no new prompt. |
| 18 | Usability reasoning | 4 | The six answers hold on the built sheets: (2)'s grey summary panel and quiet notes are what the captures show; each (6) watch-for is visible (the limit's grey card, the toast's bare ✓, the error toast's tint, the grey Review, the quiet Won't stop it, the wrong account's ⚠). |
| 19 | Rich-mode colour | 4 | The rich accent stays where it means chosen, current or the one action; what left was status hue on facts and accent on panels that aren't a choice; the sheets are neither a Christmas tree nor monochrome (rich-mode lint OK). |

**Critique notes, left with reasons.** The limit's two ways on now
differ by the Suggested tag and the filled button only (the tag shows
when the ranking suggests it; the fixture's target isn't suggested):
kept, the accent card repeated the button. The error toast in light
mode is a larger area of red tint than its old outline: kept, it is the
one loud toast (L3) and draws as the broken Alert everywhere does. The
notification centre's tones still map "room again" to the warning glyph
(the rail's indicator says it the same way, outside this task); the
three L1 kinds this pass met (leftovers, a paused Keep alive, an App
that can't start here) are notes. Prices and details' empty table keeps
its outline (Usage's, AJ-E3608). Copy settings' "Show me how ▸" is still
an outlined hand-made button (`SwitchSetupTurnOn`): a small follow-up for
the kit's secondary.

## Captures (R7): what changed in each

Gallery fixtures only; `*-before.jpg` at 24d30468d's tree, `*-after.jpg`
after 9513531c7. A scene whose after render was byte-identical (or
differed only in the dimmed screen behind, from other tasks' work) keeps
its before only.

- **toast-undo-1280**: the ✓ is a bare muted glyph, where it sat in a
  violet circle; the countdown bar along the foot is grey, not violet.
- **toast-error-1280**: the failed snooze's toast has no red outline; its
  mark is a red ✕ (was ! in a red circle) and the toast takes the broken
  Alert's red tint (in light a pink fill). In the notification centre
  behind, every notice's icon sits on the neutral tile (no violet, amber
  or red tile); the reply's icon is amber, not violet.
- **palette-{1280,1024}**, **palette-preview-1280**: the highlighted row is
  the selected look (a neutral fill, ink words), where it was violet
  tinted with violet words and a violet +.
- **palette-offline-1280**: the "service isn't answering" line is the
  inset tone with a muted ⓘ, where it was an amber-tinted strip; the
  highlighted row as above.
- **banner-update-1280**: Review is the filled grey secondary, not the
  violet primary; Not now unchanged.
- **dialog-new-session-{1280,1024}**: the stated choice's panel is the
  inset grey (it was lavender, violet-navy in dark); its rows, the
  Suggested tag, the links and Start unchanged.
- **dialog-the-limit-{1280,1024}**: Continue now and Wait for the reset
  are both the inset tone with no outline (Continue was violet-tinted,
  Wait outlined); "see what carries over" ends in a chevron.
- **dialog-move-or-copy-to-account-{1280,1024}**: What happens is the grey
  summary panel with no rules between rows and muted row icons (it was
  violet-tinted with violet icons and hairlines); its tags (1 archived, 3
  folders gone) sit a tone up on it. The cards, the Restart Alert and Move
  unchanged.
- **dialog-the-switch-wizard-1280**, **dialog-the-switch-wizard-confirm-{1280,1024}**,
  **dialog-the-switch-done-1280**: the same summary panel; on Confirm the
  Carries ✓ sits on the neutral tile, not a green one; on done the ✓ tile
  is the inset tone, not green.
- **dialog-the-switch-wizard-whats-carried-1280**: the headline "Nothing
  stays behind · 4 go along · 1 recreated" is on the inset tone (was
  violet) with its ✓ on the neutral tile; each carried thing's tile is
  neutral with its icon's hue.
- **dialog-continue-on-another-account-{1280,1024}**: Why this order? ends
  in a chevron; the cards unchanged.
- **dialog-the-wrong-account-1280**: no amber outline round the dialog;
  the title's ⚠ is amber; the facts are on the inset tone without a box;
  Cancel (ghost) then Check again (filled grey), where both were outlined.
- **dialog-a-folder-of-its-own-1280**: Cancel is the kit's ghost (no
  outline); Create the worktree and launch the kit's primary.
- **dialog-the-recovery-code-1280**: the warning is the inset tone with
  only its ⚠ amber (was an amber fill and outline); Copy and Save… are
  filled grey, not outlined.
- **dialog-clean-up-what-a-session-left-1280**: each "Won't stop it: …" is
  ink-2 after a muted ⓘ (was amber); no rules between rows.
- **dialog-copy-settings-into-an-app-1280**: Can copy is a neutral tag
  with a green ✓ (was green-tinted); Needs a step from you a neutral tag
  (was amber words).
- **dialog-rules-and-mcp-servers-1280**: "1 rules file differs" and
  "Differs from CLAUDE.md" are ink-2 (were amber); Hide changes ends in a
  chevron; the diff's own colours unchanged.
- **Unchanged** (before only): the offline banner, Add an app, New
  project, Quit (both sizes), Re-create the office, Prices and details,
  Report a bug, Add a machine, a model's download, usage statistics asked
  again, the restore plan, remove a worktree; keep a project apart and
  Move to pool changed only in the dimmed project page behind.
- **Not in a capture, held by vitest or the code:** the kill sheet's
  refusal and members, switch back's notes and failed return, the low-room
  note in New session, a warning toast, the parked and reset banners.

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic Accounts and projects), no home paths
- [x] No transcript content
