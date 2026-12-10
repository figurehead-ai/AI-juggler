<!-- captures: e2f1efcb2a45 -->
# 20-kill: the "Stop vite?" sheet for a process AI Juggler started: choosing what to stop, the 5-second wait, the outcome, and when the PID now belongs to another program

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

The verify-* sheets read top to bottom as they should: what was checked, a Details fold, three radio choices with a plain hint each ("The narrowest choice"), the process group in mono rows, an amber "Includes a terminal shell that may hold unsaved state", then Cancel and a red "Stop vite (PID 8123) and free :5173"; the page behind is blurred and dimmed. The only design-fix change in this family is the lighter dark accent: the selected radio dot in verify-* and windows-wording-* and the "Saved in Cleanup history" link in outcome-freed-* and outcome-report-* are a brighter violet. At 1024x700 the last paragraph ("First each process is asked to close… stopped by force.") is still cut in half by the footer in verify-pid, verify-pgid and verify-tree. The red button keeps the same "PID 8123" label when "Whole session tree" or "This process and its helpers" is chosen, so it does not say what will be stopped. grace-countdown-* still end with an empty footer band under a divider, and the dialogs stay the same small size at 1440x900, where their 11–12 px text looks tiny; verification-failed-* still say "Juggler will not touch it" beside "What AI Juggler recorded", and offer only "Cancel" when nothing is left to cancel. windows-wording-* swap the last line for "On this system a stop is immediate: there's no waiting time to cancel in.", which fits above the footer. In the second pass only the blurred Processes table behind each sheet moved (its columns re-spaced); the sheets themselves are unchanged. All captures were re-rendered.

## Weak

- verify-pid-1024x700-*, verify-pgid-1024x700-*, verify-tree-1024x700-*: the last paragraph is cut in half by the footer.
- verify-pgid-*, verify-tree-*: the stop button still names only "PID 8123" when a wider choice is selected.
- grace-countdown-*: an empty footer band under the divider.
- verification-failed-*: "Juggler" and "AI Juggler" in the same sheet; the only button is "Cancel".

**0.5.0 (the re-walk's R3, CI on bfbc2013c):** outcome-freed-* now show the Processes page with the success toast, "Stopped vite (PID 8123). :5173 is free. Saved in Cleanup history.", and a Cleanup history action: a plain success closes the sheet (one press, one stop) instead of drawing a report inside it. The report itself still shows for a stop that left something behind (outcome-report-*). Checked by eye at 1440x900 light.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The stop dialogs are unchanged; the red Stop button and radio rows are filled by tone, not ringed.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The Stop dialog is in the D-126 dialog style: an icon at the title, an amber "Unsaved work may be lost" note on top, Checked / Stops / How icon rows, What to stop as cards with icons and a check, Details folded at the end, and the button "Stop vite and free :5173" in the destructive style.

| # | Line | Score | Note |
|---|---|---|---|
| 10 | Serious | 5 | The risk is the first thing read, then what stops and how. |
| 14 | Consistency | 4 | The same dialog pieces as every other confirm. |

The other lines are as the sections above scored them.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The Stop dialog says what the target is instead of who started it: the subtitle reads "Payments API · payments · In a CLI app session" (HEAD: "Started by AI Juggler"); Checked reads "the same process (same start time and program) · its session has ended · stopping frees :5173" (HEAD: "the process AI Juggler started ..."); the middle choice's hint is "The ones AI Juggler can verify" (HEAD: "The ones AI Juggler started") (cause 5). The dialog is a little shorter and so sits a few pixels lower. Nothing is cut off.

Scores stand.
