<!-- captures: c10935a44a30 -->
# 23-alerts: alerts on the Processes page: a process using a lot of memory, an idle process, both at once, keyboard focus on an alerted row, and the stop sheet for the memory hog

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

idle-nudge-* and mixed-* still show the alerts as plain full-width rows above the table ("python3 has been idle for 2h — review it in Processes.", "node (vite) under Work Max holds 3.1 GiB — review it in Processes.") with a quiet "Show it" link; they carry no mark or colour, so two stacked alerts in mixed-* read like ordinary text rows, and "review it in Processes" is odd when the user is already on Processes. The hog alert says 3.1 GiB while the table shows 2.9 GB for the same node (vite) row. keyboard-pass-1440x900-dark draws a clear focus ring around the alerted row after "pid:8123" is searched, now in the lighter dark accent like the Work Max cleanup toggle below, but still leaves an empty band under it inside the table. hog-staged-* still show a "Won't stop it" sheet with "program ?" and "ports —" instead of the memory-hog stop sheet, which looks like a broken state. The 1024x700 captures are still the same images as the 1440x900 ones (1440 px wide), so the smaller width is not actually shown. The rail's error rows read "Stopped with an error" with no cut age. After the second design pass the wider Processes table re-spaces its columns: State moves right and CPU sits closer to it, and after a later fix State is 11rem wide, so the long "Left behind while closed" label ends with a clear gap before its "0.2 %" CPU value in idle-nudge-* and mixed-*; the hog-staged-* sheet is unchanged, only the blurred table behind it moved.

## Weak

- idle-nudge-*, mixed-*: alerts have no mark or colour; "review it in Processes" on the Processes page.
- mixed-*, keyboard-pass-1440x900-dark: "3.1 GiB" in the alert vs "2.9 GB" in the table for the same process.
- hog-staged-*: a "Won't stop it" sheet with "program ?" and "ports —" instead of the hog's stop sheet.
- *-1024x700-*: identical to the 1440x900 captures; the narrower width is not captured.
- keyboard-pass-1440x900-dark: an empty band below the focused row inside the table.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. Dialog and Processes content are unchanged.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The Won't stop it dialog has its icon at the title and a neutral note; the layout follows the dialog style.

Scores stand: the change follows the design system's patterns and opens no new weakness.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The Processes page behind keyboard-pass has Automatic cleanup in plain sentences (causes 3 and 5: "Only dev servers and watchers AI Juggler can verify ..."; each switch says what on does). The hog-staged captures' won't-stop dialog now reads "Payments API · payments · In a CLI app session" (HEAD: "Started by AI Juggler"; cause 5). Nothing is cut off. (Pre-existing: the same sheet says "Juggler will not touch it" and "What AI Juggler recorded", two names.)

Scores stand: the change follows the design system's patterns and opens no new weakness.
