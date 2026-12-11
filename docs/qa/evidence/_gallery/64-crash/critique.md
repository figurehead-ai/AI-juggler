<!-- captures: 946a4ac72b58 -->
# 64-crash: the crash-report ask after a crash, and the crash-report setting in Privacy

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design fixes.

## 0.3.2

In ask, the dialog puts the whole report in a dark code box under a short plain sentence, and the solid violet Send, with its focus ring, clearly leads Don't send and Always send; in dark, Send now uses the lighter violet. The report lines now wrap inside the box, so the long frame line ends whole on a second line ("app/src/commands.rs:4211:41") instead of losing ":41" at the right edge. It breaks after the hyphen in "juggler-", which is acceptable for a path. The report still stops mid-way, with the "app_version" line half cut at the bottom of the box and no fade or scroll cue. setting is re-framed on its subject: the "Crash reports · Ask me each time" row now sits near the top of the view with its scrub explanation and "1 kept on this computer" line, followed by the What it reads list. It still opens on the tail of the line above ("days, then only totals."), sliced at the top edge, with no Privacy section heading in view. The rail's ai-juggler row now reads "Stopped with an error" whole in both captures.

## Weak

- ask-1280x800-dark/light: the report box ends mid-report, with the "app_version" line half cut and no scroll hint.
- setting-1280x800-dark/light: the view opens on a sliced line ("days, then only totals.") above Crash reports, with no section heading in view.

## 0.5.1

Re-captured against 0.5.1: the next-launch question keeps its scrubbed report in a dark well with Send focused, and the Privacy rows are calm tonal cards; the setting reads Ask me each time with the kept-report note under it. Content did not change.

Nothing broken (checked both themes).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.2 (2026-11-25, AJ-E1558, Opus side-by-side, both themes)

Re-captured on the host from a clean export of HEAD (the shared tree held another agent's unbuilt Bot work), both themes, every changed capture diffed (changed-pixel count and box) and looked at old beside new in contact sheets; the ones named below also opened at full size. Mock-ups: `d126-rich-ui/kit-dark.png` and `notif-dark.png` (rich mode), `calm-ui/mock-r2-*.png` (the rail). Captures: setting, both themes.

**What changed.** Crash reports and session search lead with their chips (a bug, a search), the switch is the kit's, the rows spaced instead of ruled.

**Judged.** Dark and light side by side: in dark the chips and the accent's soft step read clearly against the cards; in light the soft step is paler but the lit chip's violet glyph, the switch's accent fill and the chosen fill still mark what is on (two cues each, never colour alone). No outline came back (PAT-SURF): separation is the card's tone and spacing. Text keeps the type roles (14 px titles, 13 px help), AA in both themes (the gate's contrast spec). Kit rows.

| # | Line | Score | Note |
|---|---|---|---|
| 4 | Mode | 4 | Rich, the kit's dials: icons on every row and choice, the accent for on and chosen. |
| 6 | Areas | 4 | Tone, not outlines; no box in a box. |
| 7 | Colour | 4 | The accent means on, chosen, recommended or navigation; status keeps its hue (amber words on neutral, never a fill). |
| 14 | Consistency | 4 | The kit's own pieces (RowChip, the switch, ChoiceOption cards, SELECTED_FILL, Modal's icon tile). |
| 19 | Rich-mode colour | 4 | Before (42aab7661): 2, monochrome rows, bare checkboxes, a dot or a ✓ alone for chosen. Now every row and choice its icon, on and chosen in the accent's soft step, chosen a fill. |

The other lines are as the 0.5.1 critique scored them (unchanged by this work; lowest 4).

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The dialog is unchanged. Home behind it is in its 0.5.5 style: Needs you sits flat on the reading column with no tinted cards (D-169), the header counts sessions ("6 sessions", was "6 open"), the lens row reads All · Needs you · Sessions · Tasks · Pools · More with Running, Finished and Failed chips, Your apps' rows say Go to (was Open) over "N sessions · M working", and feed rows are narrated with the app's mark.

| # | Line | Score | Note |
|---|---|---|---|
| 19 | Rich-mode colour | 4 | Unchanged: the dialog's choices as before. |

Only the backdrop changed. The other lines are as the sections above scored them.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The crash dialog and its setting are unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

| # | Line | Score | Note |
|---|---|---|---|
| 19 | Rich-mode colour | 4 | Unchanged. |

Only the backdrop changed. Scores stand. The other lines are as the sections above scored them.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** `setting` is the lower half of Privacy: Crash reports and the Search switch (now On, reworded, cause 4 and 5). `ask` is unchanged but for Home behind it (cause 2): Home's right column is one "Your apps" card (D-192): each App's row carries its Account's runway (bar and "58% left · resets at 3:13 AM", or an "Out · resets 4:13 AM" chip), the separate "Runway by account" card is gone and the column is taller. The sample report's "~/Dev/…" path is the already-scrubbed fixture.

Scores stand.

| # | Line | Score | Note |
|---|---|---|---|
| 19 | Rich-mode colour | 4 | Unchanged. |

The other lines are as the sections above scored them.
