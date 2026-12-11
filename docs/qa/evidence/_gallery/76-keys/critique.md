<!-- captures: 9e6981292c54 -->
# 76-keys: the keyboard shortcuts sheet and the folded rail on a session page

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

sheet-1280x800 lays the shortcuts out in two columns (Anywhere, Screens) with key caps right-aligned on thin rules; it is easy to scan, and the dark sheet sits a step above the dimmed page. After the design fixes the close button's focus ring is in the lighter dark accent (sheet, both sizes). After the second pass the sheet is wider and ends in a "More below ⌄" chip when its list runs past the window: at 1024x680 the list stops at "Close a sheet, menu or search" with the chip under it, so "Open a row's menu" and "Open a session's page" are signposted rather than silently hidden. At 1280x800 the chip shows too, under "Open a session's page (on its row)", although the window has room left below the sheet; in both sizes the last visible key cap (Esc, ↩) is still slightly clipped at the bottom of the list's scroll area. folded-1024x680 shows the session page with the rail folded to marks, and folded-1280x800 the full page; the "Where it runs" and Runway cards lift off the canvas in both themes, and the terminal's black now fills its card to the edges in both themes (no white frame in light, no lighter frame in dark), with the text inset from the black's edge. The rail in folded-1280x800 now reads "Stopped with an error" whole, without the cut-off age, and the logo mark and the rail's New session outline take the lighter accent.

## 0.4.1

The maintainer found the right column's key caps cut off at the sheet's edge in the app ("⌘0", "⌘⇧P", "⌘F" half hidden): WebKit's fonts and a visible scrollbar took the room Chromium left. The sheet is now 48rem wide (`Modal broad`), its columns are as many as fit at 19rem each (one when narrow), labels wrap and key caps never shrink, and the list keeps a stable scrollbar gutter, so a scrollbar never covers a key. sheet-1024x680 and sheet-1280x800 (both themes) show two columns with a clear gap right of every key cap; the list still scrolls and still ends in "More below ⌄". Checked in WebKit too (the app's engine): at 1024 × 680 two columns and at 720 × 680 one, 0 of 54 key caps outside the list either way.

## Weak

- sheet-1024x680, sheet-1280x800 (both themes): the last visible key cap (Esc at 1024, ↩ at 1280) is still slightly clipped at the bottom of the list above "More below".
- sheet-1280x800 (both themes): the list scrolls ("More below") although the window has room for the sheet to grow.

## 0.5.1

Re-captured against 0.5.1: the shortcut sheet is unchanged in layout, its keycaps are tonal chips, and the only bright line is the focus ring on Close; the rail behind shows the chosen Project segment filled. F89: ⌘⇧I now folds the session page's side column, and the folded captures show it: folded-1280x800 and folded-1024x680 (both themes) are the header line, Switch account… right-aligned under it where the column was, and the terminal across the page's full width; the tab strip is hidden. Nothing clipped; the terminal's black fills its card to the edges in both themes.

Nothing broken (checked both themes).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** Keyboard shortcuts gains "Show or hide the side panel"; the rows below move down one.

Scores stand.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The Keyboard shortcuts sheet is unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The shortcuts sheet reads "Undo the last action" (was "Undo what a toast offers"); Home behind it has the Your apps card (cause 2).

Scores stand.
