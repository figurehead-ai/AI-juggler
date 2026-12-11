<!-- captures: 5c3c222c06bd -->
# 67-home: Home in its states (welcome, no sessions, all clear, sessions that need you) with the legend, the account menu and the rail's View menu

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

The Needs you, Runway by account and Pick up where you left off cards stand off the canvas, and "Open its page" is the one solid violet button in the Needs you card. The welcome and no-accounts screens have a strong headline and a solid "Find my accounts", but with the header's New session and the solid Allow there are still three violet fills competing on one screen. After the design fixes the dark accent is lighter on the logo mark, the welcome icon, the rail's New session outline and the Work Max runway bar; the 1280 and 1440 top bars stay one row in both themes. The biggest change is at 390 px: the cleanup pill is now a broom with "7", so the header drops from three rows to two (tabs, then Usage and History beside the broom, New session, bell and avatar), and the page starts about 35 px higher. After the second pass the first need's detail at 390 takes two lines ("storefront · AI Juggler · / Personal") where it was cut to "storefront · AI Juggler · …", pushing the card down about 16 px; the Needs you rows below still cut their status to "Limit reach…" and "Stopped wi…", because each row's button takes half the card. The legend popover and the account menu (more-menu) read well in both themes. In rail-filters-open the View menu still covers the lower half of the "5 sessions need you" heading and gives no on/off mark for its Show items. welcome-how still opens with the first card's title cut under the top bar. In the rail's Open now group the third row's meta now cuts the project instead of the time: "ai-j… · 3 h ago" where it read "ai-jugg… · 3 …" (legend, legend-home, more-menu, needs-you and rail-filters-open at 1280).

## Weak

- rail-filters-open-1280x800-dark/light: the View menu covers the lower half of the "5 sessions need you" heading; it shows no checked state for its Show items.
- no-accounts-*, welcome-*: three solid violet buttons (header New session, Find my accounts, Allow) on one screen.
- needs-you-390x844-*: the Needs you rows cut their status to a few letters ("Limit reach…", "Stopped wi…"). (Capture retired in the 0.5.5 fix round, J39.)
- all-clear-390x844-*: the permission card's title wraps word by word ("Jump to a / session's own / window"). (Capture retired in the 0.5.5 fix round, J39.)
- welcome-how-1280x800-*: the first card's title ("Jump to a session's own window") is cut under the top bar.

## 0.4, AJ-E3103: the one row on Home

Recaptured: needs-you at 1280, in both themes. The other states were left as they were (their changes since the last shoot aren't this task's).

**needs-you.** "Pick up where you left off" uses the one session row:
- the app's icon with a grey dot, where the project's mark was;
- the title;
- "◆ ai-juggler · 5 h ago" on line 2, ending in "Ended";
- "Mark reviewed" at the end of the title line.

Before, the row read "where · account · N ago" with the action in a column. The rail's Open now rows now say why a session needs you in the rows' one vocabulary: "Limit reached" where they said "Asks you", "Probably stuck" where they said "Probably asks you".

### Weak

- Two sessions with the same first words ("Keep the old shortcuts w…") truncate before the suffix that told them apart. Their projects on line 2 still do.

## 0.5, AJ-E3602/E3603: Home rounds 1-3 against D-118's mock

The Visual-gate baselines of Home (`ui/tests/visual/__baselines__/linux/`: home-*, home-scrolled-*, loading-home-*, each in both themes, comfortable and compact, 1024 and 1280) were re-rendered in the pinned container. The Playwright fixture is generic (p…@example.com, "Fake Desk", storefront). The approved side-by-sides with the mock were checked first; every image was opened by eye.

What changed in each screenshot:
- **home-\* (1280):** the top bar shows the current page, Home, in bold with no box beside regular muted tabs; the Floor is a borderless icon and arrow; "Plenty of room" is in words; the title is one count, "5 need you · 6 open"; Needs you now is one card per need, longest waiting first (2 h, 3 h, 4 h), with the question inline ("asks you — open it to see what it asks") and one filled button on the first card only; Your apps lists each running app with its count, a needs mark and Open; Runway by account has a disc, a figure ("58% left", "Out"), a thin meter and one facts line ("Resets at 7:13 AM · 3 sessions on it"); "How it's measured ›" sits under the account that isn't measured yet; the rail groups are named account then app, Open now rows are one line, and the rail's foot fades its last 20 px while more is below.
- **home-\* (1024):** the rail as icons, the same cards and columns, the room words hidden.
- **home-scrolled-\*:** the left column scrolled to its end (parked "storefront" with Resume, the feed's Today and Yesterday, the permission card, the keyboard line); the columns scroll, the page does not.
- **loading-home-\*:** the skeleton behind the new top bar and rail.

**The feed is not done; it waits for E3708/E3703/E3706.** The filter row, the item lines and the review meta shown under Today and Yesterday are the build as it stands, not the finished design: the review meta and the Open and Mark reviewed actions are missing. Do not read the feed region as finished.

Accepted deviations from the mock, with reasons:
- "Everything ▾" in place of Project and App filters: one combined filter (E37 R7).
- A "Needs you" tab in the feed's chips: the feed's one filter row carries it.
- "Claude Code CLI" and "Codex CLI" as names, not the mock's short names (D-100).
- "How it's measured ›" under an unmeasured account (D-103.4).
- "↺ 1" beside the room words (D-87), the runway count of accounts running low; it shows only when one is low, so these captures omit it.
- The Floor keeps its menu, so its arrow stays (D-68, D-78).
- A session need whose app doesn't say what it asks reads "— open it to see what it asks" (E3703: no adapter reports the ask yet).

Not re-baselined, left as they were: chrome-nav-button-* (the top bar's History button crop) and loading-accounts-*, which the re-render also changes; they belong to other screens and wait for their own review.

## 0.5.1 design critique (2026-11-24, Opus, VALIDATION §5)

Opened at full size: welcome-1440x900 light, no-sessions-1280x800 dark, apps-out-1192x800 light and more-menu-1280x800 dark (52d7fa7b2's and d86510acc's renders), beside the calm references (`calm-ui/shots/67-home_*`, `home-feed/mock-home-feed-*`) and the 0.5 rounds above. The approved target is the home-feed design (2026-11-14): pinned needs over a narrated, chronological, paged feed on the left; Your apps then Runway by account on the right, each column scrolling on its own.

- **Since 0.5:** the calm surfaces (cards by tone, no borders), F22's rail head, AJ-E1554's rows; Your apps lists running Apps then "Not running" with Start; Runway's out account has a red "Out" chip over a full red bar with its reset said once under it (F43: at 1192 the name shows whole, "w…@example.com"); the feed's Showing: picker under its chips.
- **welcome:** "Let's get you set up" with what AI Juggler does, "We found Claude Code on this computer.", Get started (filled) and Add a fresh app, then the What it does for you cards (Bot first); the rail says "No apps open yet" and how to start one (F20, F49's re-render).
- **more-menu:** the account menu with an icon on every line, Appearance as a segmented Light · Dark · Auto, the version and channel at its foot.
- **Weak:** no-sessions shows the feed's chips, Showing: and ⋯ over "Quiet so far…" with nothing to filter: **F56** (logged in 55-triage). The feed's "Needs you" chip and "Everything ▾" stay the accepted deviations listed above.
- These captures predate F53 (1432a68d9); the chosen lens and chip are a solid neutral fill since, re-rendered with F53's round.

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 5 | What needs you, what happened, what runs and how much room is left, in one place (the approved design). |
| 2 | Prominence | 4 | Pinned needs first, the feed under them; apps and runway on the right. |
| 3 | Default | 4 | The first need's primary is Enter; the feed's All chip by default. |
| 4 | Mode | 4 | Calm dashboard (D-117): cards by tone, one accent. |
| 5 | Mock-up | 4 | Matches the home-feed mock; deviations reasoned in the 0.5 section above. |
| 6 | Areas | 4 | Two columns, each scrolling on its own; areas obvious when blurred. |
| 7 | Colour | 4 | Status hues only on needs; runway bars by meaning (green, amber low, red out). |
| 8 | Type | 4 | Heading 22 px, card titles 13 px semibold, facts 12 px muted; tabular percentages. |
| 9 | Actions | 5 | One filled button per state (Open its page, Get started, New session when quiet). |
| 10 | Serious | n/a | Nothing destructive on Home. |
| 11 | Doors | 4 | Every card, App and account opens its page; How it's measured › explains. |
| 12 | Words | 4 | F56 fixed: the empty feed's card stands alone, with Include my actions in it. |
| 13 | States | 4 | Welcome, no sessions, all clear, needs: each said once; skeleton aside (F64, 75-feedback). |
| 14 | Consistency | 4 | Home's cards are the kit's; the menus carry icons. |
| 15 | Accessibility | 4 | Not re-walked by hand this round; keyboard names and focus as the a11y gate checks them. |
| 16 | Hand walk | 4 | The PL1 walk (AJ-E2323) drove Home and the rail in Dev; not re-walked here. |
| 17 | System prompts | 4 | The permission card primes Accessibility and Automation (PAT-OSP); Welcome asks nothing of the OS. |
| 18 | Usability | 4 | A newcomer starts from Get started; a busy user sees the one thing to do first. |

Lowest as first scored: 3 (line 12, F56 logged).

**Re-captured after F56 (2026-11-24, Opus):** the family re-rendered; opened no-sessions (1280 and 390, both themes) and a populated one. The empty feed is its card alone: "Quiet so far…", New session and Open an app, then a muted line "Your own actions aren't shown. Include my actions" (the switch the hidden ⋯ held, the one thing that can change an empty feed). The chips, Showing: and ⋯ are gone above it; with anything in the feed, or a filter on, they are as before. The chosen segment is F53's solid fill.

Lowest: 4 (line 12 was 3: F56 fixed).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Needs you's cards are tone fills with their level's mark (a stopped one in the broken tone), the most urgent first (F53, F66, F80); at 390 px the words wrap cleanly. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.2 PR #257's Happo review: the feed's tabs on one row, and the frames since 0.5.1 (Opus, 2026-11-27)

All twelve changed frames re-captured from a clean export of 0fd6b8528 (`home-gallery.spec.ts`), both themes; every one opened. They were last taken on 2026-11-24, so they now also show what 0.5.2 changed on Home since: the story feed's posts and gesture bar (AJ-E3713), its tabs, state chips and Showing picker, the Needs you rows in the rail without the App's colour dot (AJ-E1558, the maintainer's "no bullet-like dots"; each need keeps its level's mark beside why), and the chosen tab in the selected look (PR #257).

**What changed in this round.** The feed's tab row is one row, always: the tabs that don't fit go into its ⋯, from the end (This Mac first, as the story-feed mock orders them), and the chosen one always stays in the row. At 1280 all seven fit; at 390 the row holds All, Needs you and Sessions, the rest in ⋯. Nothing wraps under the row.

**Weak.** A tab in ⋯ is a press further away; This Mac, the one most often there, is the narrowest need of the seven.

| # | Line | Score | Note |
|---|---|---|---|
| 6 | Areas | 5 | Tabs one row, chips one row, the feed under them; no stray line. |
| 9 | Actions | 4 | Every tab reachable: in the row, or first in ⋯ with its icon. |
| 13 | States | 4 | Wide, narrow and the phone width each keep one row (fits-its-room.spec). |
| 14 | Consistency | 4 | The overflow uses the toolbar's own ⋯ menu, its lines with icons (F60). |
| 19 | Rich-mode colour | 4 | Not a create or settings surface; calm Home, the accent kept for actions. |

The other lines are as the sections above scored them (lowest 4).

## 0.5.3 H12: counts say sessions, the button says Go to (Opus, 2026-11-28)

Re-captured at 1280, both themes, with `home-gallery.spec.ts`. Opened all eight: needs-you, all-clear, no-sessions and no-accounts, light and dark.

**What changed.**
- Your apps' rows read "Work Max · 4 sessions · 2 working", "Personal · 2 sessions", "Fake Desk · 1 session working", "Personal · No sessions". They used to read "2 open". The needs mark stays on its own at the row's top right ("2 need you").
- The button is "Go to" on a running App and "Start" on one that isn't. There is no "Open" beside a count any more.
- The heading's count reads "6 sessions", not "6 open".
- The rail's empty state reads "No sessions yet".
- The count wraps as one unit: "Work Max ·" on the first line, "4 sessions · 2 working" on the second. Before this fix, "working" sat alone on a line.

**Weak.** At 1280 a row with a needs mark takes two lines for the profile and the count. It's readable, but taller than the one-line "2 open" was.

| # | Line | Score | Note |
|---|---|---|---|
| 3 | Words | 5 | Each count says what it counts, in the rail's words; one rule on every row (H12). |
| 9 | Actions | 5 | Go to and Start say what happens; nothing named Open beside a number. |
| 13 | States | 4 | Running with sessions, running with none, not running, all worded; the two-line row is the one cost. |
| 19 | Rich-mode colour | 4 | Unchanged: calm Home, the accent kept for actions. |

The other lines are as the sections above scored them (lowest 4).

## 0.5.3 H12, round 2: the separator never ends a line (Opus, 2026-11-28)

Re-captured: the whole family, both themes, all 28. A Sonnet checker opened every one; Opus opened needs-you at 1280, the 1024 and 1280 Your apps crops, and the flagged ones.

**What changed.**
- Your apps' second line is made of parts (the profile, the count, kept alive). Each part draws its own "·", and a part that wraps drops its dot.
- At 1280, "Work Max" now sits alone on its line, with "4 sessions · 2 working" below it. It used to end the line with "Work Max ·".
- "Personal · 2 sessions" stays on one line where it fits.

**Weak.**
- At 390 px, the first post's header ("Claude Code CLI") overlaps its time ("Yesterday 8:23 PM"). It predates this change: H18 on the 0.5.3 findings list.
- A row with a needs mark at 1024 puts the mark under the name. That's unchanged, and readable.

| # | Line | Score | Note |
|---|---|---|---|
| 3 | Words | 5 | As round 1. |
| 13 | States | 5 | No separator ends or starts a line, at 1024, 1280 or 1440 (checked geometrically too). |

The other lines are as the sections above scored them (lowest 4).

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** Needs you sits flat on the reading column (D-169); the header counts sessions; the lens row is All · Needs you · Sessions · Tasks · Pools · More with Running/Finished/Failed chips; Your apps says Go to with "N sessions · M working"; feed rows are narrated with the app's mark. At 1024 and up the right column folds to an "Apps and runway" strip when narrow.

**Weak.**
- needs-you-390x844: the folded right strip plus the column's inset leave about 280 px. Titles wrap to three lines ("Rename the photo / exports × stopped / with an error"), the app line cuts to "fake-desktop CLI · …", and "See what happened" wraps onto two lines inside its button. 390 is below §3.8's 1024 minimum, but the family captures it, so it counts.
- At 390 the lens row is All · More ▾ and the Running/Finished/Failed chips wrap to a second line.
- The reading column is framed as an inset, not edge-to-edge as the mock draws it (J33, open).

| # | Line | Score | Note |
|---|---|---|---|
| 6 | Areas | 4 | Was 5: at 1024 and up one flat column and its strip; at 390 the strip and inset squeeze the column until a button label wraps. |
| 5 | Mock-up | 4 | The flat column is the mock's; its inset framing is not (J33). |
| 19 | Rich-mode colour | 4 | Unchanged: calm Home, the accent kept for actions. |

The other lines are as the sections above scored them.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs. The 390×844 captures retire (J39: the window's minimum is 1024×680, so no one gets that layout); all-clear, needs-you, no-accounts and no-sessions are captured at 1024×680 and 1280×800 instead. At 1024 the two columns hold: Needs you, the lens row and the feed in the column, Your apps and Runway beside it. The apps-out crop changed size (316×220 to 280×237) with the column.

| # | Line | Score | Note |
|---|---|---|---|
| 5 | Mock-up | 5 | Was 4: the column is edge to edge, title inside, as the mock (J33 fixed). |
| 6 | Areas | 5 | Back to 5: the 390 squeeze is gone with its captures; at 1024 and 1280 one column and its side. |
| 19 | Rich-mode colour | 4 | Unchanged. |

The other lines are as the sections above scored them.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** `welcome-how` is the empty Home's tour, scrolled a little differently (the rail has its collapse toggle, cause 1). `apps-out` (element capture, 280×254 to 280×853) is now the Your apps list with each App's runway chip ("Out · resets about 10:00 AM tomorrow", "Low · 7% left, resets at 10:00 AM tomorrow"); the facts wrap instead of being cut off (cause 7). Other states: Home's right column is one "Your apps" card (D-192): each App's row carries its Account's runway (bar and "58% left · resets at 3:13 AM", or an "Out · resets 4:13 AM" chip), the separate "Runway by account" card is gone and the column is taller.

Scores stand. Flag: the tour's small embedded This Mac picture still reads "1 window · not started by AI Juggler" and "Other apps and macros: not AI tools" (both old and new); it is a screenshot asset, so it needs re-making for the no-"started by" rule.

**Opus check (2026-12-10).** long runway facts (“resets at 10:00 AM tomorrow”) wrap instead of being cut off, and a wrapped not-measured line no longer starts with a stray “·”. Open: the welcome tour's This Mac picture still reads “not started by AI Juggler”; it is a picture asset, listed for re-making.

## 0.5.8 Your apps rows (2026-12-10)

Re-captured after the coordinator's eye check of the 0.5.8 round. The gate's Home-showing baselines were retaken with a filter (`-g`, 95 tests), not a full pass.

**What changed.** Each Your apps row now reads as one record, top to bottom (`needs-you`, `all-clear`, `apps-out`, `no-sessions` and the other Home captures):
- The title names the App and its profile, "Claude Code CLI · Work Max", as the feed rows do. In the narrow column the profile drops to its own line, and no "·" is left at the end of a line.
- Below it is one account line with the row's only dot, the Account's. The profile's own coloured dot is gone.
- Then the bar, then one fact line: "58% left · resets at 3:13 AM".
- Out is that same fact line, "Out · resets 4:13 AM", under the full red bar. The word is red only while work runs on the Account (H35); there is no pill.
- "from its latest session" is gone. An old reading still says "as of 4 h ago".
- The account names are the Accounts page's own: "Claude Max 20x" where the plan is known, "p…@example.com" where it isn't (`68-accounts` shows the same two).

`welcome-how`: the tour's This Mac picture is re-recorded from the current UI (`ui/public/clips/what-mac-*`). It reads "Claude app · 1 window", with no started-by words.

Correction to the 0.5.8 round above: `welcome-how` didn't move because of a rail collapse toggle. The rail doesn't change visibly.

| # | Line | Score | Note |
|---|---|---|---|
| 2 | Prominence | 4 | Unchanged score; within the right column each row now reads App and profile, Account, bar, fact, in that order. |
| 7 | Colour | 5 | Was 4: one dot per row, the Account's; red only for Out (and only under live work). |
| 12 | Words | 5 | Was 4: no "from its latest session" jargon; names as the Accounts page's. |
| 19 | Rich-mode colour | 4 | Unchanged: calm Home, the accent kept for actions. |

The other lines are as the sections above scored them. Open: in the 280 px element capture a long Out fact ("Out · resets about 10:00 AM tomorrow") wraps onto two lines as plain words.
