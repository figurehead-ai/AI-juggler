<!-- captures: 06e39c5df650 -->
<!-- captures: pending -->
# 99-report-bug: Report a bug

Design critique (D-57) against the shared sheet and Settings › Advanced › Diagnostics. New family (AJ-E2911).

## Checklist

| Check | Finding |
|---|---|
| Grid | One sheet: title, what happened, then each part that goes with it as a ticked card with Show. |
| Hierarchy | The promise first ("Nothing leaves this computer until you open the form or copy the report."), then the user's words, then the parts. |
| Spacing | Card rhythm; the footer's Copy and Open the bug form at the right. |
| Icons | None beyond the checkboxes and chevrons. |
| Shared controls | The shared sheet, fields, checkboxes and Buttons. |
| Disabled reasons | n/a. |
| Plain words | "Scrubbed on this computer: no messages, transcripts, credentials, names or home folder." |
| Type sizes | 14 px fields, 12 px card details. |
| Both themes | Checked dark and light. |
| 1280×800 and 1024×700 | Both. |

## Good

- Every part that goes is readable in full and can be left out.
- Nothing is sent by AI Juggler itself.

## Weak

- At 1024 the parts list scrolls inside the sheet; the last part is below the fold.

## Fixed

- Nothing on first render.

## 0.4.1 re-score (2026-11-07, AJ-E3305)

The whole family was retaken on release/0.4.1 for the 14-line re-score (AJ-E3305, `docs/qa/0.4-walks/design.md`) and opened on contact sheets, both themes, 1280 and 1024. Shared with every screen since the last shoot: the header's New session is tinted (one filled button per view), the Floor button is a split control with its own menu, This Mac's line is its dot below 1120 px, and the rail's App headers put the profile first.

Unchanged in design: one "Goes with it… · Change" fold, "The whole report" fold, Copy and Open the bug form.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The bug dialog is unchanged.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged; the lens switch's chosen segment is a solid fill. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The Report a bug sheet has its icon at the title; nothing else.

Scores stand.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The Report a bug sheet is unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The Report a bug sheet is unchanged; Home behind it has the Your apps card (cause 2).

Only the backdrop changed. Scores stand.
