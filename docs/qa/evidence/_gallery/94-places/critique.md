<!-- captures: 51ddf68e299f -->
# 94-places: Home and the rail with no, one, a typical and a busy set of sessions

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

Home at three loads (home-empty, home-typical with 8 open, home-busy with 40 open), the rail alone at 1, 8 and 40 sessions, and the rail's View menu (view), in both themes. The Your apps cards, the Needs you card and the Runway by account card stand a step off the canvas in dark and as white cards on grey in light, and the one primary per screen is solid violet (New session in home-empty, Open its page on the first Needs you row, Allow on the "Jump to a session's own window" prompt). The headline "5 sessions need you" with its "40 open · 1 inactive · 1 ended today" line gives a clear top level, and the amber "Asks you" / "Limit reached" states in the rail are readable in both themes. After the design fixes the dark captures carry the lighter accent on the logo mark, New session, Open its page, Allow and the "Measure its limits ›" links, all a touch brighter on the near-black; the light captures changed only in the top bar, which stays one row with "This Mac · Plenty of room" and the whole "7 to clean up" pill. In the Your apps row the other cards put their Open button on one line and the amber "1 needs you" chip on the line below; the ChatGPT card has no chip, so Open ChatGPT drops to that bottom line and sits lower than Open Claude and Open Terminal beside it (home-typical, home-busy). In home-busy the Work Max Claude and Terminal cards break their line as "Work Max ·" with "10 sessions" alone below, and in Needs you the fix/limits row, which has no ↗ icon, pushes its Open its page button to the right edge while the rows above and below keep theirs inset, so the buttons don't line up. In home-empty the Runway by account card still sits alone in the right-hand column with nothing beside it. The rail captures (rail-1, rail-8, rail-40) are the 264 px rail only; there the account names in group headers are cut to a few letters ("Claude · Pers…", "Claude · Work…") to make room for the warning count. After the second pass the rail rows keep their time whole and cut the project instead ("trip-not… · viewed 40 min ago" where it read "viewed 40 min a…"; "ai-ju… · viewed 2 min ago" in rail-1), and after a later fix a short project sits against its dot with no gap and keeps its time whole ("blog · 12 min ago") in home-typical, rail-8 and view. The new view capture opens the rail's filter button to a View menu: Show (Inactive "in an app's list, not running", Quiet ones, Ended today, Background runs, Subagents, Other Macs, Archived) and Only (App, Profile, Account, Project, each "All ›"), with a violet focus ring on Inactive; the hints are a quiet grey beside each name and it reads well in both themes, but the Show lines carry no tick or switch, so the menu doesn't say which of them are on, and it opens over the page heading "3 sessions need you" and the rail's Account segment.

## 0.4

Re-shot with 0.4's rail and words (D-62). The rail groups by App: rail-8 now shows four App groups (Claude Code · Work Max with its three terminal sessions in one group, ChatGPT, Claude app · Personal, Claude app · Work Max) where it showed five, each header with its App's dot, and a row's ↗ reads "Go to it in Claude app · Work Max". Rows carry their App's dot, never an Account colour; Inactive apps start folded. On Home (home-typical, home-busy) the Your apps cards say their room by Account ("Claude Max 20x · not measured yet", "p…@example.com · …"), and Runway by account shows each Account in its own colour (Claude Max 20x violet, p…@example.com olive), the only place Account colours appear.

## 0.4.1

The maintainer found Home's Your apps cards out of line: badges and buttons at different heights, account lines wrapping to two lines, bars at different heights. Every card now has the same rows: the name line, one profile line, the account line and its bar, then one bottom row with the action on the left and "1 needs you" on the right. An account line is one line, cut, with the whole words in its tooltip; a card with nothing to say there keeps the row empty so the bars and buttons still line up, and when no card in view has room to show (home-typical, home-busy, where nothing is measured yet, as design review 83 asks) the row is left out, with no empty gap. The Open buttons now read "Open" (the card names the app; the screen reader hears "Open Claude app · Work Max"), so ChatGPT's Open sits level with the others and the "1 needs you" chips sit level at the right of the same row (home-typical, home-busy). A profile line no longer wraps: in home-busy "Work M… · 10 sessions" stays one line with the whole name in the tooltip; on a narrower card (1024 wide, checked in the app's preview) the count drops to a bare number beside the profile, as in the rail ("Work Max · 2", "2 sessions" in its tooltip), so the profile keeps its name. The new home-cards capture shows measured room on the three Claude cards ("p…@example.com · 18% left" in amber with a short amber bar, "Claude Max 20x · 70% left" with violet bars at one height), ChatGPT with an empty row in the same place, the kept-alive mark beside the app's name as a small ↻ chip (its words on a wide card, its tooltip "Kept alive: AI Juggler starts it again if it stops" on any), so it never cuts the name or squeezes the profile, and the two closed apps (Lab, Old) after them with their state where an account line goes and Start in the bottom row. Both themes read alike; the amber low state and the violet bars hold on the dark cards. home-empty has no cards; it changed only in the top bar, now led by the ‹ › Back and Forward buttons, which every Home capture shares.

## Weak

- home-busy: in Needs you the fix/limits row's Open its page sits further right than the rows with a ↗ icon, so the buttons in the list don't align.
- home-empty: Runway by account sits alone in the right column, leaving a large empty area to the left under "Start your first session".
- rail-8, rail-40: group headers shorten the account to "Pers…" / "Work…" beside the ⚠ count, so two Claude groups are told apart only by their colour dot.
- view-dark, view-light: the Show lines (Inactive, Quiet ones, Ended today…) have no tick or on/off mark, so the menu doesn't show what is shown.

- home-typical (0.4): the two Claude app cards (Personal, Work Max) wear two pink-family dots; with the status hues kept clear the App colours hold three families (blue, green, pink), so a fourth App repeats one.
- home-cards (0.4.1): the closed Lab and Old cards sit on their own row, a little taller than they need beside nothing; with an empty account row on ChatGPT, the first row carries some air when only some Accounts are measured.
- home-busy (0.4.1): the Work Max profile is cut to "Work M…" beside "10 sessions" at four cards a row; the tooltip has it whole, but two Claude app cards are told apart only by their dots there.
- home-cards (0.4.1): the ↻ kept-alive chip alone is less plain than the words; it needs its tooltip to be read the first time.

## 0.4.1 (E21, 2026-11-07): re-shot

What changed, each looked at: Home and the rail as they are now (D-62 App names, the Out/Low marks, kept-alive tiles); the View's Only has App, Account and Project here — Pool joins once you have a pool of your own (this fixture has none; `rail-only-pool.test.tsx` shows it). Weak, not this family's: the rail cuts App headers to "Work M… Claude Co…" at its width (the 0.4.1 session is fixing it).

## 0.5.1

Re-captured against 0.5.1: Home's cards and the rail at 1, 8 and 40 rows use tonal surfaces and soft shadows, the View menu's first row carries the only ring, and the amber marks are bars and words. Content did not change. A busy Home still shows the empty-feed card (F56).

Nothing broken (checked both themes).

## 0.5.2 (2026-11-25, AJ-E1557, AJ-E1556)

Re-captured Home's cards, typical and busy Home, the rail at 8 and 40 rows and the View, both themes. What changed: in Open now an idle row ("Port the settings…", "Fix the date picke…") leads with no dot; the gutter stays, so titles line up with the working row's, whose live dot remains (AJ-E1557). Each re-captured state was diffed against its last capture (pixel counts per region: the rail, the top bar, the content) and opened by eye, old and new side by side, both themes. Nothing broken. Scores unchanged; the rail is calmer: the eye goes to the four marked states.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** "40 sessions" (was "40 open"); Needs you flat; the first row's button is Reply… (was Open its page), naming what you'd do; Your apps' rows "12 sessions · 4 working" with Go to.

Scores stand.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Scores stand; the J33 inset framing this family's last section noted is fixed.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** `home-cards`: Home's right column is one "Your apps" card (D-192): each App's row carries its Account's runway (bar and "58% left · resets at 3:13 AM", or an "Out · resets 4:13 AM" chip), the separate "Runway by account" card is gone and the column is taller. The right column is captured scrolled, so its header "YOUR APPS 7" is off the top and the first card is cut at its edge. `home-busy` the same card in a busier state.

Scores stand except for the capture itself: the column's scroll position should be reset so the card header shows.

**Opus check (2026-12-10).** the right column is captured scrolled on purpose (the cards state); the header is above the fold.
