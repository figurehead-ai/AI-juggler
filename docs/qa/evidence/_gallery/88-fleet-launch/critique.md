<!-- captures: b695c3135a49 -->
# 88-fleet-launch: Fleet, starting a session on another Mac, and Usage split by machine

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

remote-sheet is a clear chooser: Runs on as three chips with Mac mini outlined in violet, folder tiles and account rows with the chosen one tinted, a footer that says what happens ("Mac mini checks it and starts it there.") and "Start there →" as the single solid violet button; the dialog lifts well off the blurred page in both themes, and in dark the Mac mini chip and the chosen storefront and Mini Max outlines now use the lighter accent. usage-by-machine moves the This Mac status into the rail ("This Mac" heading, "Mac mini · 1 open" at the bottom) and adds a Fleet tab to the header, which stays one row; the session list keeps names, account dots, right-aligned tokens and costs on one grid, and the Monthly caps and "Last 24 hours, by machine" cards sit side by side as raised cards, with MacBook Air honestly "Hasn't reported yet". The list still writes costs as "~$98" while the machine card writes "≈ $6.42", two signs for the same kind of estimate. After the second pass the rail's Refactor the settings screen row in usage-by-machine keeps its time whole ("ai-ju… · viewed 2 min ago" where it read "viewed 2 mi…"); remote-sheet changed only in the blurred page behind the dialog. In light the olive Work Max dot is dull on white but still distinct from Personal's magenta; nothing clips or overlaps.

## Weak

- usage-by-machine-1280x800-dark.png, usage-by-machine-1280x800-light.png: estimates use "~$" in the session list and "≈ $" in "Last 24 hours, by machine".
- remote-sheet-1280x800-dark.png, remote-sheet-1280x800-light.png: "Its launch setting's folder" sits alone in the second row of folder tiles, leaving half the row empty.

## AJ-E710 retake (2026-11-07)

Retaken on release/0.4.1 for the Fleet gate's screenshot set (AJ-E710), both themes, every size the family has. First pass by a Sonnet agent against a written sheet; the points marked (checked) were confirmed by eye by Opus.

New session on Mac mini: Runs on chips, folder and app tiles, one filled "Start there →". Usage by machine says "~$" in the list and "≈ $" on the card (two marks for one meaning).

## 0.5.1

Re-captured against 0.5.1: the Runs on chips and the chosen folder and app rows now carry F53's chosen fill, visible against their siblings in both themes, and the Usage by machine card is a soft tonal card. Both pages are otherwise unchanged.

F89: usage-by-machine no longer opens with the top edge through the cost tiles' titles. The capture scrolls back to their first line while the "Last 24 hours, by machine" card stays whole: "Per finished task" and "Crashed or probably stuck" read whole at the top (both themes), only the tiles' top padding sits under the edge, and the machine card ends above the window's bottom with its footnote.

Nothing broken (checked both themes).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** "New session on Mac mini" in the dialog style: icon title with "Mac mini checks it again and starts it there; it opens here.", a Runs on segmented control, Where and Which app as choice cards with marks, Cancel · Start on Mac mini (was Close · Start there →).

Scores stand: the change follows the design system's patterns and opens no new weakness.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** "New session on Mac mini" is unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.
