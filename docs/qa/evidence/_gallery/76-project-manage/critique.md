<!-- captures: b2629b3b753e -->
# 76-project-manage: project and session menus, forget, relocate, rename and pins

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design fixes.

## 0.3.2

project-actions and project-menu show the project menu with icons, grouped by rules, and a red Forget… last; forget-project's dialog is short and keeps Forget a quiet red outline. relocate puts a red "Project directory is missing" banner with Relocate… above the overview cards, which stand off the canvas in both themes, but the Activity chart's date labels are still cut by the card's bottom edge. session-menu now shows its subject: the feat/read-model row's menu open in the rail (Open its page, Show its project, then Continue on another account… ⌘⇧H, Rename…, Move to pool…, Snooze, Copy the resume command, Pin to top), wide enough that "Continue on another account…" is whole; it runs a few pixels past the rail's right edge onto the page. project-menu still captures the rail scrolled so far that the App / Project / Account switch is half cut under the top edge. rename-session is now re-rendered: the label reads "Name" in sentence case instead of small caps and Save is solid violet in dark instead of pale. After the design fixes the dark accent is lighter on the Tokens this week sparkline, the selected radio cards in settings-editor and the rail's New session outline, and the rail's feat/read-model row reads "Stopped with an error" whole in project-actions, project-menu and session-menu. settings-editor's theme, density and order choices are radio cards with the chosen one tinted, and rail-pins shows pinned projects cleanly.

## 0.4.6 (R4: Keep it apart…)

New: keep-apart-1280x800 and keep-apart-made-1280x800, both themes. Before, "Keep it apart…" opened New pool's nine steps; it now opens one sheet, here from the project's Agents card. keep-apart shows the sheet whole at 1280×800 with no scroll: the pool tile beside one plain sentence, a drawing of ai-juggler's sessions inside one closed accent frame with the way to "Other pools" stopped at its edge, three facts side by side with icons ("In this pool only", "Nothing in or out", "Still a team inside"), an example line under them, a neutral info box for what it doesn't do (no account tied, nothing started or stopped), "What does this mean?" as a link, then what it will make, named after the project ("«ai-juggler · kept apart»… join as Member and may Work together"; main's ruling, as a project's own is "web · all sessions"). The foot follows the kit: Cancel as a ghost on the left, Customise… as the secondary, and Keep apart as the one filled primary, focused, with a check. No amber or red: it's a choice, not an alarm. keep-apart-made shows the result in place: the toast "ai-juggler is kept apart", naming «ai-juggler · kept apart», with Open it, and the Agents card now reading "Kept apart: yes · in «ai-juggler · kept apart»…" with Open it ›. The pool's name is quoted with «» in all three. Both themes hold the frame's accent and the facts' column dividers.

## Weak

- relocate-1280x800 (both themes): the Activity chart's date labels are cut by the card's bottom edge.
- project-menu-1280x800 (both themes): the rail's App / Project / Account switch is half hidden under the top edge.
- session-menu-1280x800 (both themes): the row menu is wider than the rail and overhangs its right edge onto the page by a few pixels.
- keep-apart-1280x800 (both themes): the facts' icons are small grey 24 px tiles, quieter than the kit's 32 px.
- keep-apart-made-1280x800 (both themes): the page is scrolled to the Agents card, so the card above it is cut at the top edge ("is one.").

## 0.5.1

Re-captured against 0.5.1: the project menu, Keep apart dialog and Settings > General use tonal cards and filled radios (F53). Then F84 (c89a65a5b): relocate-* reads "Project folder is missing" in ink on a tone card with the red ✕ mark, no red fill or outline; keep-apart-* shows the lead, the drawing with its three facts and the example, then "What does this mean?" and the buttons: what it doesn't do and the pool it makes moved behind the disclosure (no info box, no closing paragraph).

Nothing broken (checked both themes).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Needs you's cards are tone fills with their level's mark (a stopped one in the broken tone), the most urgent first (F53, F66, F80). Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The project menu is unchanged. Home behind it is in its 0.5.5 style: Needs you sits flat on the reading column with no tinted cards (D-169), the header counts sessions ("6 sessions", was "6 open"), the lens row reads All · Needs you · Sessions · Tasks · Pools · More with Running, Finished and Failed chips, Your apps' rows say Go to (was Open) over "N sessions · M working", and feed rows are narrated with the app's mark.

Only the backdrop changed; the family's own screen did not. Scores stand.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The project and session menus are unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

## 0.5.7 round (2026-12-06)

Re-captured on release/0.5.7 after D-178 (consistent options), D-179 (moves gated on formats) and D-176 (no "started by AI Juggler" words). Every changed capture was diffed against its HEAD image (a pixel diff, the changed box per capture); Opus opened old and new side by side for the most-changed ones.

**What changed.**
- The project menus list Relocate… greyed, "Its folder is where AI Juggler last saw it" (D-178).
- The session menu keeps Replay greyed with "It's still running: Replay plays a session back once it has ended", and Copy the conversation's id, after Pin to top.

Scores stand unless a table below says otherwise: the change follows the design system's patterns and opens no new weakness.
