<!-- captures: 6c6162fe393b -->
# 77-menus: every row menu, the palette's action list and a submenu

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

The menus share one pattern: a small header naming the object, icon rows grouped by rules, and the destructive item (Remove…, Delete…, Forget…, Stop this session) last in red. In dark the menus are a lighter surface than the page and in light they are white with a shadow over the grey canvas, so they stand out in both. The session menus are now wide enough for their longest label: "Continue on another account…" is whole beside its ⌘⇧H shortcut in session-menu, session-menu-greyed and session-submenu. session-menu-greyed explains its disabled items in place ("It has no conversation to carry over yet"); after the second pass the rail is scrolled to its Needs you rows and the menu opens beside the clicked feat/read-model row instead of from the top of the window (at about 245 px in light, 200 px in dark), so the Needs you rows above it stay visible (the rail's search and App/Project/Account switch are scrolled out of view); but its top edge cuts through the lower half of that row's own name, its bottom edge half-covers the name of a later feat/read-model row, and in light the rail's first visible row shows only "Asks you", its name scrolled under the header. session-submenu opens "Snooze or mute" to the side with a focus ring on "For 15 minutes". palette-actions opens with Go to it highlighted under the search field ("Act on feat/read-model, or search…") and a cut row at the bottom hinting at more; after the second pass the square-cornered violet ring around the search field is gone in both themes, but nothing replaces it, so no ring, caret or underline shows that typing goes into the field. In dark the lighter accent shows on the logo mark, New session and the palette's Go to it. In account-menu and history-menu the rail's feat/read-model row now keeps its time whole ("ai-j… · 3 h ago" where it read "ai-jugg… · 3 …"). The project menu in project-menu still covers the rail rows it opens over, and account-menu's menu covers its own card's row.

## Weak

- project-menu-1280x800 (both themes): the menu sits over the rail rows it belongs to, cutting "Fake Desk app" to "app" and "Stopped with an error" to "Stopped with an e".
- palette-actions-1280x800 (both themes): the search field shows no focus at all (no ring, caret or underline), so only the highlighted Go to it hints where the keyboard is.
- session-menu-greyed-1280x800 (both themes): the menu's top edge cuts through the lower half of the clicked feat/read-model row's name in the rail, and its bottom edge half-covers a later feat/read-model row's name.

## 0.4.1 (E21, 2026-11-07): re-shot

What changed, each looked at: every menu reads "Continue in another app…" (was "Continue on another account…", a6756c0e1); a project's menu, from the Projects screen and the rail alike, is the one shared list (Open its page, Open in Finder, New session here, Copy path, Rename…, Pin to top, Change its mark…, Set its app…, Compare rules and servers…, Forget…, 5485a076c). The header's ‹ › and the rail's App headers are other 0.4.1 work.

## 0.4.2 (2026-11-12): the fixture renamed

Only the captures that showed the old fixture folder name were re-shot: the copy, its menu header and its row now read "acme-max". Nothing else on these screens moved; the critique above stands.

## 0.5.1

Re-captured against 0.5.1: menus are tonal panels with soft shadows, the highlighted submenu row carries the only ring, Stop this session is red words with no fill, and the disabled Archive gives its reason inline. The account menu and palette are unchanged in content.

Nothing broken (checked both themes).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The session menu's items are unchanged; it opens lower because the App-lens rail now groups Needs you under state headings (1 asks you, 1 limit reached, 1 probably stuck…). Home behind it is in its 0.5.5 style: Needs you sits flat on the reading column with no tinted cards (D-169), the header counts sessions ("6 sessions", was "6 open"), the lens row reads All · Needs you · Sessions · Tasks · Pools · More with Running, Finished and Failed chips, Your apps' rows say Go to (was Open) over "N sessions · M working", and feed rows are narrated with the app's mark.

Only the backdrop changed; the family's own screen did not. Scores stand.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The session menus are unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

## 0.5.7 round (2026-12-06)

Re-captured on release/0.5.7 after D-178 (consistent options), D-179 (moves gated on formats) and D-176 (no "started by AI Juggler" words). Every changed capture was diffed against its HEAD image (a pixel diff, the changed box per capture); Opus opened old and new side by side for the most-changed ones.

**What changed.**
- Session menus keep every item in place:
  - Replay greyed with why while it runs;
  - Copy the conversation's id (greyed "It has no conversation yet" without one);
  - Go to it, Watch… and Stop greyed once it ended.
- The ⌘K palette lists the same, greyed rows saying why.
- Project menus show Relocate… greyed, and the account menu adds "Sign in again…".

**Weak.** The greyed session menu is long, 15 rows. Each greyed row says why on its own line, so it reads, but it's the longest menu in the app.

| # | Line | Score | Note |
|---|---|---|---|
| 14 | Consistency | 5 | Every menu keeps its items in the same place; greyed with why (D-178). |

Scores stand unless a table below says otherwise: the change follows the design system's patterns and opens no new weakness.
