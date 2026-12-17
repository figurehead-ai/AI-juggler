<!-- captures: 61233318d801 -->
# 99-bot-memory: What Bot remembers, as named memories (Bot memory v2 §9)

Design critique (D-57, Opus, 2026-12-14) of AJ-E3887, the memory screen rebuilt on Bot memory v2. Compared with the mock-up `AIJuggler-design-refs/feed-x-reports-055/5-memory.html`, the calm kit and the 0.5.6 screen it replaces. Captured by `ui/tests/visual/bot-gallery.spec.ts` (`AIJ_BOT_OUT`, the states `memories`, `memoryopen`, `memorymap`, `upkeep`, `forget`) on the preview's real-shaped data: generic Accounts Work Max and Personal, session api, projects web-app and acme-shop. Both themes, 1280×860 and 1024×860, 20 captures, each opened by eye. axe reports 0 critical or serious findings on each 1280 capture.

## Checklist

| Check | Finding |
|---|---|
| Grid | Tier tiles, then the List / Map / Upkeep switch. Under it, the sort filters on one line with "By what it's about, newest use first" beside them. The list is grouped by subject under a header per thing, and "What it's about" is the right column (beside the list at 1280 and 1024). |
| Hierarchy | Each row's sentence is in ink at body size. The second line holds the sort word (semibold), the other things it names (chips), "from 7 events", where it came from, when it was last used, and the tier pill, all muted. Group headers are semibold on the surface tone. |
| Spacing | Rows keep the 0.5.6 rhythm (mark tile, two lines, actions on the right). An opened row indents its detail under the sentence. |
| Icons | The mark tile per sort comes from the registry (the bookmark for what you said, the list mark for patterns, the sparkle for Bot noticed). |
| Shared controls | Segmented filters, the shared side column (`useSideColumn`, the header's toggle, ⌥⌘B, the slim edge), ConfirmSheet for Forget, WindowedRows for paging. |
| Disabled reasons | A watch's Forget is disabled, with the reason as its title: "It's kept with its watch. Remove the watch on the Watches page." |
| Plain words | "Pattern", "Fact", "You said", "Watch", "Bot noticed", "from 7 events", "What it rests on", "its record is no longer kept", "Rolled up", "Confirmed". No node, kind, graph or intensity words. |
| Type sizes | Body for sentences, meta for the second line, label for chips and the tier pill: the 0.5.6 scale. |
| Both themes | Checked. Chips and pills sit on surface-2 in both. The source links use the accent link tone. |
| 1280 and 1024 | Both. At 1024 the tiles stack 1 + 2 + 2 and the subjects column stays beside the list, with the sentences wrapping to two lines. |

## Good

- Every row is a fact with a name, a count and a date: "Account "Work Max" hit its usage limit 7 times on 5 days since 3 Nov, mostly Thursday afternoon". There are no score words and no "A account". Core and the view model both refuse a row without a named subject.
- An opened pattern lists the dated events it rests on. Each line links to the session it came from, and a record that is gone says so.
- Upkeep says what each pass did in words ("4 old events rolled up into their patterns", "Bot noticed 1 new thing · 1 left out") and names what moved. Each moved item opens in place.
- "What it's about" filters the list to one thing in one click and hides like every side panel.

## Weak

- The second line wraps to a third on long rows: where it came from, plus "used 4 times", plus the tier. It reads as a tail of bullets; a later pass could put the tier first or drop "used N times" when it was used recently.
- The mock-up groups by kind ("What Bot noticed", "What you told Bot") with Edit. §9 groups by subject and says Correct, so the screen follows the design doc. The mock's "Noticed · why" line survives as the habit row's own line.
- The detail's mini-map draws its "about" labels over the node boxes when the boxes sit close (a 0.5.6 drawing, unchanged here).

## Scores

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 5 | See what Bot keeps about your work, why, how often and since when. Correct or forget it. |
| 2 | Prominence | 4 | A tab of Bot's page, as before. |
| 3 | Default | 5 | All sorts, every tier, grouped by subject. |
| 4 | Mode | 5 | Calm: muted meta, one accent for links and the chosen filter. |
| 5 | Mock-up | 4 | Rows, actions and the side column follow the mock and the kit. The grouping follows §9 (above). |
| 6 | Areas | 5 | Tiles, switch, filters, groups, side column. |
| 7 | Colour | 4 | Sort marks on the tile tone; the tier pill neutral; links in accent. |
| 8 | Type | 4 | Three sizes; the second line's wrap (above). |
| 9 | Actions | 5 | Correct, Forget (its own way per sort, or disabled with why), Open; evidence links. |
| 10 | Serious | 5 | Forget asks first and says what goes; Forget everything asks with the backups paragraph. |
| 11 | Doors | 5 | Open goes to the subject's page; each event opens its session; upkeep items open in place. |
| 12 | Words | 4 | Plain; "AI Juggler's notices and records" is long for a meta line. |
| 13 | States | 4 | Empty, put away, opened, map, upkeep and forget are captured. Paging past 20 is in vitest, not captured. |
| 14 | Consistency | 5 | Shared side column, ConfirmSheet, segmented filters, Bot rows' mark tile. |
| 15 | Accessibility | 5 | axe clean on every 1280 capture. A chip's name starts with its visible words. Map nodes are buttons; the list is the map's text alternative. |
| 16 | Hand walk | 4 | Driven by the spec in a built app with preview data; not walked by hand in Dev. |
| 17 | System prompts | 5 | None. |
| 18 | Usability | 4 | PAT-USE (the task file): a pattern answers who, what, how often and since when at a glance. |
| 19 | Rich-mode colour | 4 | Not a create or settings surface; calm colour, accent on links and the chosen filter. |

Lowest: 4. Fixed in this round:
- Chips read "Projectacme-shop" to a screen reader (axe label-content-name-mismatch); the word and name now have a space.
- The mini-map's chips began their names with the link word; they now begin with what they show.
- Evidence dates were the long "Tuesday, November 17 11:30 AM"; they now use the app's past-time rule ("Tue 11:30 AM", "Thu, Nov 12 9:30 AM").
- Upkeep said "1 duplicates merged".
- Upkeep claimed which memories moved "isn't recorded"; it now says each pass names up to 5.

## What Bot noticed, subject first (Opus, 2026-12-14)

The coordinator's check of `memories-dark-1280`: a reflection read "About Account “Work Max”, Bot sees: it runs out on …", repeating what its "Bot noticed" sort already says. The registry's one template for reflections is now "{subject} {object}". The model writes what follows the subject's name (reflect.rs), and a subject it writes anyway is left out. The row reads "Account “Work Max” runs out on the days acme-shop’s agents run overnight", like every other row. All 20 captures were taken again; `memories`, `upkeep` and `memorymap` in both themes were opened by eye. Scores unchanged; line 12 (Words) is now cleaner.

