<!-- captures: 26d55406b0b7 -->
<!-- captures: pending -->
# 99-usage-cost: cost you can act on

Design critique (D-57) against Usage's tiles and Top sessions (94-usage) and the shared sheet. New family (AJ-E2902).

## Checklist

| Check | Finding |
|---|---|
| Grid | Two tiles side by side on the dashboard's grid, then Cost by account as a full-width table; the review sheet stacks the same parts. |
| Hierarchy | Tile label, ~figure, one line of what it counts; the table's header row over its rows; the price list's date in the section's sub line. |
| Spacing | The dashboard's card rhythm; table rows at the Top sessions height. |
| Icons | The money and tokens icons Usage's tiles use. |
| Shared controls | StatTile, Section, the shared sheet and its paged list; Top sessions' row for every session. |
| Disabled reasons | n/a. Unknown is words: "No finished tasks in this range", "Nothing went on crashed or stuck sessions", "No list price". |
| Plain words | "On 13 sessions: 10 crashed, 3 probably stuck — see them", "API-equivalent estimate — your subscription price doesn't change per token." |
| Type sizes | Tiles' figures at the tiles' size; table 14 px, sub lines 12 px. |
| Both themes | Checked; "Crashed" and "Probably stuck…" read in amber in both. |
| 1280×800 and 1024×700 | Both; the table keeps its five columns at 1024. |

## Good

- Every figure says what it's of ("65 finished · 51 other apps' not counted"), so a reader can't take an average of AI Juggler's sessions for all sessions.
- The wasted sessions are a click away and each says why it's there.
- The review puts last week beside the week before with the change, and exports just that week.

## Weak

- "Price" says "list price" on every row in the preview; the column earns its place only when a model lacks a price.
- The review's tiles repeat the dashboard's look closely; a reader may not notice they're a different week until the subtitle.

## Fixed

- First render (seen by eye): the review opened scrolled down at 1024, focus on the table's first account button; it now opens at its top.
- Axe (scrollable-region-focusable): the wasted sheet's list scrolled but couldn't be reached by keyboard when its rows held no button. A paged list that scrolls on its own is now a focusable, named region (every sheet using it).

## 0.4.1 re-score (2026-11-07, AJ-E3305)

The whole family was retaken on release/0.4.1 for the 14-line re-score (AJ-E3305, `docs/qa/0.4-walks/design.md`) and opened on contact sheets, both themes, 1280 and 1024. Shared with every screen since the last shoot: the header's New session is tinted (one filled button per view), the Floor button is a split control with its own menu, This Mac's line is its dot below 1120 px, and the rail's App headers put the profile first.

"3.2M tokens a task · 65 finished · 51 other apps' not counted" reads "· not counting 51 sessions other apps ran" (9d96ccd06).

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The cost cards and tables are unchanged; names read Claude Code CLI.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** Usage's cost part is reorganised as "Cost and caps": two figure cards (Per finished task ~$28; Crashed or probably stuck ~$490 with "see them"), Cost by account as a table (Account · Tokens · ~Cost · Mostly on), and Monthly caps with Set a monthly cap. Top sessions sits above it, out of this crop.

| # | Line | Score | Note |
|---|---|---|---|
| 2 | Prominence | 4 | The two figures lead; the table follows; unchanged score. |
| 6 | Areas | 4 | Figure cards, then a table, then caps: three clear areas by tone. |

The other lines are as the sections above scored them.
