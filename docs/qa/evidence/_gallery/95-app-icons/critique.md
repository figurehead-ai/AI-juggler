<!-- captures: c786c1014a3c -->
# 95-app-icons: installed apps' own icons on Home, in the rail, in History and in the Go to session palette

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

The app marks do their job at every size: Claude's and Terminal's own icons lead the Your apps cards (home-1280, home-2000), the rail's group headers (rail-1280, rail-2000), the History rows (history-1280, history-2000) and the Go to session palette's rows (palette-1280, palette-2000), with the profile's colour dot beside the name rather than on the icon. ChatGPT has no icon in this fixture and falls back to a neutral lettered "C" tile, which sits quietly beside the real icons and does not look broken. The app cards and the Needs you and Runway cards stand off the dark canvas and read as white cards on grey in light; Open its page is the solid violet primary, and the amber "1 needs you" chips and "Asks you" labels stay legible in both themes. In dark the lighter accent shows on the logo mark, the header's New session, the rail's New session label and History's focused search ring; the top bar stays one row with "This Mac · Plenty of room" and "7 to clean up" whole at 1280 and 2000. The palettes are re-rendered now on the 0.3.2 palette: "Go to a session or screen, or type what to do…", an Actions group (New session… ⌘N, lit) above Sessions, an icon and "Work Max · in Claude" on every row, "open" on the right and "↩ open its page · ⌘↩ go to its app" in the footer; the last row ("Fix the flaky login test") is cut by the list's bottom edge, which reads as "scroll for more". As elsewhere on Home, the ChatGPT card, the only one without a "1 needs you" chip, drops Open ChatGPT to the chip's line, so it sits lower than the other cards' Open buttons (home-1280, home-2000). After the second pass the rail keeps every time whole and cuts the project instead ("trip-not… · viewed 40 min ago", "ai-ju… · viewed 2 min ago", "payments-… · 4 min ago", "ai-… · 2 min ago") in rail-1280, rail-2000 and every Home and History capture; the palettes changed only in the blurred rail behind them. A later fix closed the gap after short projects and the "2 min ago" / "Probably asks you" collision while keeping every time whole ("blog · 12 min ago", "ai… · 2 min ago", the project giving way). rail-1280-dark now opens with a Needs you group above Open now (Migrate the billing webh…, Answer the release ques…, Tidy the blog's images, each with its state and an open-in-app mark), whose meta lines are cut ("payments-api · Claude · Wo…"); Open now and its groups move down under it.

## 0.4.1

Your apps cards line up (the maintainer's report): every card has the same rows and one bottom row, the action ("Open"; the card names the app, the screen reader hears it whole) on the left and "1 needs you" on the right. In home-1280 and home-2000 the four Open buttons sit on one line, ChatGPT's included, and the three amber chips sit level at the right of that line. Nothing is measured in this fixture, so the account row is left out rather than kept empty (design review 83 says unknown room says nothing); 94-places/home-cards shows the rows with room measured.

## Weak

- rail-1280-dark: the Needs you rows cut their meta ("payments-api · Claude · Wo…", "ai-juggler · Terminal · Work …") and titles ("Migrate the billing webh…").
- history-2000-dark: the two rows sit at the top of a wide centred list with the rest of the page empty; fine for two rows, thin for a real history.

## 0.5.1 design critique (2026-11-24, Opus, VALIDATION §5, batch B2)

Re-captured after F53 at 1280 and 2000. Home is the approved two-column feed (Needs you now with each need card, the feed's empty card with "Include my actions", the Mac access card) beside Your apps (each App's mark, its profile's dot, "1 needs you" and Open; Not running with Start) and Runway by account; the rail is grouped by App with each App's mark and its profile dot; History and ⌘K's rows carry the same marks. Claude's mark is the preview's stand-in; Codex and ChatGPT fall back to a lettered tile, quiet beside it.

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 4 | Tell Apps apart at a glance. |
| 2 | Prominence | 4 | |
| 3 | Default | n/a | |
| 4 | Mode | 4 | Calm. |
| 5 | Mock-up | 4 | The calm r2 mock and the home-feed design. |
| 6 | Areas | 4 | |
| 7 | Colour | 4 | Marks muted except where an App needs you (calm r2). |
| 8 | Type | 4 | |
| 9 | Actions | 4 | Open its page the feed's one primary. |
| 10 | Serious | n/a | |
| 11 | Doors | 4 | |
| 12 | Words | 4 | |
| 13 | States | 4 | A fallback tile for an App without an icon. |
| 14 | Consistency | 4 | One mark per App on every surface. |
| 15 | Accessibility | 4 | |
| 16 | Hand walk | 4 | PL1 E1 walked the rail in the Dev app. |
| 17 | System prompts | 5 | None (icons read from the installed apps, no prompt). |
| 18 | Usability | 4 | |

Lowest: 4.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The app marks are unchanged; Home at 2000 wide is in its new style. Home behind it is in its 0.5.5 style: Needs you sits flat on the reading column with no tinted cards (D-169), the header counts sessions ("6 sessions", was "6 open"), the lens row reads All · Needs you · Sessions · Tasks · Pools · More with Running, Finished and Failed chips, Your apps' rows say Go to (was Open) over "N sessions · M working", and feed rows are narrated with the app's mark.

Only the backdrop changed; the family's own screen did not. Scores stand.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The app marks are unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** `home`: Home's right column is one "Your apps" card (D-192): each App's row carries its Account's runway (bar and "58% left · resets at 3:13 AM", or an "Out · resets 4:13 AM" chip), the separate "Runway by account" card is gone and the column is taller; each App's own icon still leads its row. `palette`: Suggested reads "Room left per account" (was "Runway by account"; cause 7).

Scores stand. In the Your apps card a wrapped fact line starts with a stray "·" ("· Limits not measured yet", "· c…@example.com") where the separator lands at the line start; a nit, not a clip.

**Opus check (2026-12-10).** a wrapped not-measured line in Your apps no longer starts with a stray “·”.
