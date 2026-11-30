# Evidence manifest — AJ-E3614

Task: AJ-E3614 (Sheets, dialogs and toasts, calm, E36, D-117). Status:
**IN-PROGRESS**: R1 done (the audit, below); the calm pass, the budget,
axe, the critique and the after captures follow.

The screen pass follows the template in
[`AJ-E3606/manifest.md`](../AJ-E3606/manifest.md) and reads D-117 with
D-126 as [`AJ-E3612/manifest.md`](../AJ-E3612/manifest.md) does.

| Claim / Req ID | Command / fixture / live step (exact) | Threshold | Observed | Verdict | Commit SHA | Date | Reviewer |
|---|---|---|---|---|---|---|---|
| R1 an audit of the loud elements in every sheet, dialog, popover and toast against the budget, before any change | below, "The audit (2026-11-30, R1)"; before captures `captures/*-before.jpg` (`calm-captures.spec.ts`, `AIJ_CALM_CAPTURE=before AIJ_CALM_TASK=AJ-E3614`: the 27 dialogs N1 opens at 1280, the six busiest at 1024 too, the palette, its preview and its offline line, the update and offline banners, a toast with Undo and a failed one, both themes; 82 captures); the dark 1280 set read by a Sonnet pass and the findings checked by eye and in the code | every loud element listed | 45 lines: 26 over the budget, 11 kept by design, 8 calm; committed before the first code change | PASS | (this commit) | 2026-11-30 | Claude Opus (self) |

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

## Redaction checklist (tick before commit)

- [x] No credentials, tokens, or keys in any file here
- [x] Fixture names only (generic Accounts and projects), no home paths
- [x] No transcript content
