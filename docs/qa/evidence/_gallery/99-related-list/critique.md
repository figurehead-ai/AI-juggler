<!-- captures: 4b451c35deac -->
# 99-related-list: the one related list and the one session row (0.4, E31, AJ-E3103)

Design critique (D-57, AJ-E2814). First critique of this family, written from its captures (`ui/tests/visual/related-list-gallery.spec.ts`).

## 0.4

The fixture is one CLI App, Claude Code · Work Max, with eleven sessions: one that asks, two working, one idle, four that ended this week and three older ones. A second App, Side project, has none. Each screen is opened from the rail's App header, as a user would open it.

**app-sessions-long (1280 and 1024, both themes).** The Sessions tab reads "Sessions 11", and the tab's count is at full strength now (see Fixed). A search field fills the row, with two chips at its end: "State: All" and "Project: All". There is no App chip (this is the App's own page) and no Account chip (the App's folder is on one Account). The line "11 sessions · 4 open" heads one card with five section headings in order: Needs you, Working, Open, Last 7 days, Earlier.

Each row has the same anatomy:
- the Claude Code icon, with the state's dot at its corner;
- the title on line 1;
- on line 2, the project's mark and name, then when;
- the state word in its colour at the end of line 2: "Asks you" in amber, "Working" in the live colour, "Idle" and "Ended" muted.

This page is the App's, so the rows leave out the App's name. At 1024 the rail folds to icons and the rows keep both lines; nothing is cut except long titles.

**filter-menu (both themes).** The Project chip's menu is the shared Picker. It lists All ✓, then "ai-juggler · 5", "No project · 3" and "payments-api · 3": every value the list holds, each with how many rows it shows, the most rows first.

**filtered (both themes).** "State: Open now" and "Project: ai-juggler · 2" are lit, with "Clear filters" beside them. The heading reads "2 sessions · 2 open" over the two working rows. There are no section headings, because only one section remains.

**no-match (both themes).** A search for "kubernetes" leaves one card: "Nothing here matches “kubernetes”." and a "Clear the search" link. The Project chip goes away, since there's nothing left to narrow.

**app-empty (both themes).** Claude Code · Side project has no session yet. One card says "No sessions in Claude Code · Side project yet", then "Sessions you start on this folder, here or in a terminal, show up here, what needs you first.", then one primary button, New session.

**home-recent (both themes).** Home's "Pick up where you left off" draws its rows with the same row as the list:
- the icon with a grey dot;
- the title;
- "payments-api · 5 h ago" on line 2, with "Ended" at its end;
- "Mark reviewed" at the end of the title line.

In this narrow column the App's words fold away (container query); the icon still says which app it was.

## Fixed while critiquing

- Axe found that the chosen tab's count failed contrast: "11" at 70 % on the accent tint. The chosen tab's count is at full strength now; other tabs keep theirs dimmer than their name (`pages/PageShell.tsx`). This changes, by a few pixels, every page capture whose chosen tab has a count.
- In the rail, a row with no project read "1 …" for "1 h ago": the time was capped against a project that wasn't there. It reads "1 h ago" now (`row/RowParts.tsx`).
- Home's rows had "Mark reviewed" in a third column, which cut the project to "pa…". It now ends the title line, so the place line has the row's width.
- "Mark reviewed" was 20 px tall (axe target-size). It is 24 px now.
- The project filter's "No project" shared All's value: React warned about duplicate keys, and choosing it showed everything. It has a value of its own now.
- Outside the gallery, the project page's Sessions tab counted only AI Juggler's open sessions in the design preview ("Sessions 3" over a list of 27). It counts what its list shows now (27).

## Weak

- At 1280 a row's state word sits about 850 px from its title, at the end of line 2. Read down, the states form a column; read across, the eye travels far. Columns for project and App at wide widths would fill the gap, but would give the row a second anatomy. Left for the maintainer's review.
- A search that leaves fewer than two values takes that filter's chip away (no-match), so chips appear and disappear as you type.
- On Home every row says "Ended". It is true, and it is the row's anatomy, but in a list that is all ended it repeats.
- The fixture's projects have no marks, so every row shows the neutral folder tile. Real projects show their own marks.
- "↑ 3 new" and "Show in order" are not captured: the design preview has no backend to say sessions changed (not-captured.md).

## 0.4.1 re-score (2026-11-07, AJ-E3305)

The whole family was retaken on release/0.4.1 for the 14-line re-score (AJ-E3305, `docs/qa/0.4-walks/design.md`) and opened on contact sheets, both themes, 1280 and 1024. Shared with every screen since the last shoot: the header's New session is tinted (one filled button per view), the Floor button is a split control with its own menu, This Mac's line is its dot below 1120 px, and the rail's App headers put the profile first.

An empty list's step is a secondary button now: a CLI App with no sessions had two filled buttons (the header's New session here and the card's New session); the card also says "Sessions you start in this App", not "on this folder" (9d96ccd06).

## 0.5.1

Re-captured against 0.5.1: the App's Sessions list, its State and Project filters and the empty-search state sit on tonal surfaces with the chosen segment filled (F53). F83: the two home-recent captures, which no spec wrote any more (they showed the old Home's "Pick up where you left off"), are deleted; Home's feed is in home-feed-finished and in 68-home-feed. The home-recent notes above are history.

Nothing broken (checked both themes).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The top Needs you row follows Needs you's order (F80). Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.2 (2026-11-26, AJ-E3713, Opus, both themes)

Re-captured on the host; every changed capture opened (contact sheets, four to a sheet) beside its last capture and the approved story-feed mock (`AIJuggler-design-refs/story-feed/`). Captures: home-feed-finished (dark, light).

**What changed (AJ-E3713).** Home's feed below the pinned needs is the story feed now: the tabs All · Needs you · Sessions · Tasks · Pools · Switches & limits · This Mac (the chosen one the accent's soft fill), the state chips Running / Finished / Failed in their soft tints with today's counts, Showing: Every app at that row's end, and posts in place of log rows: a tone card each with the App's own icon (or AI Juggler's mark), the calm line "**Claude Code CLI** · Work Max · 10 min", the story with its thing as an accent-soft chip, a quiet gesture bar (↑ ↓ + … Mark reviewed · ↗ Open). Nothing else on these screens moved. Finished on: the finished posts by day (This morning, Yesterday, Thu Oct 29, Sun Oct 25), each with its gesture bar.

Scores unchanged but for: line 5 (Mock-up) 4: the feed follows the approved story mock (68-home-feed's 0.5.2 section lists the deviations); line 19 (Rich-mode colour) **4**: the feed's filters are choices, the chosen tab a soft accent fill, the state chips their own hues with a ✓ when on, the Showing picker's options with their icons; nothing chosen by a ring.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed (since its 0.5.2 stamp, both 0.5.5 rounds).** The App page's Sessions list says "2 sessions · 2 running" (J37, was "2 open"); the group labels Needs you, Working, Open and Last 7 days are small capitals; each row's state is a word with its dot at the row's end, and the app mark no longer carries a state badge. home-feed-finished shows Home in its 0.5.5 style. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

**Weak.** One group is still labelled "Open" (idle sessions still open), and the State filter's choice reads "Open now": the word J37 retired as a count survives as a state name. Left for a later round.

Scores stand.
