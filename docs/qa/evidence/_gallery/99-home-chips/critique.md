<!-- captures: 19ce43a4bf42 -->
<!-- captures: pending -->
# 99-home-chips: Home's chips

Design critique (D-57) against Home (67-home). New family (AJ-E2910).

## Checklist

| Check | Finding |
|---|---|
| Grid | A segmented row above Needs you's items, with "n more under All" beside it when narrowed. |
| Hierarchy | All first with the total, then each kind with its count. |
| Spacing | The card's rhythm. |
| Icons | None. |
| Shared controls | The shared Segmented control. |
| Disabled reasons | n/a: a kind with nothing isn't offered. |
| Plain words | "Asks you 1", "Probably stuck 1", "4 more under All". |
| Type sizes | 12 px chips. |
| Both themes | Checked dark and light. |
| 1280×800, 1024×700 and 1440×900 | All three. At 1440 (dark) also Mark all and its toast ("Marked 2 reviewed", with Undo); no chip changes the rail (checked in the run). |

## Good

- Narrowing never hides that more waits: "4 more under All" is a link back.

## Weak

- The heading's count ("5 sessions need you") and All's count can differ when agents' asks are counted separately.

## Fixed

- Nothing on first render.

## 0.4.1 re-score (2026-11-07, AJ-E3305)

The whole family was retaken on release/0.4.1 for the 14-line re-score (AJ-E3305, `docs/qa/0.4-walks/design.md`) and opened on contact sheets, both themes, 1280 and 1024. Shared with every screen since the last shoot: the header's New session is tinted (one filled button per view), the Floor button is a split control with its own menu, This Mac's line is its dot below 1120 px, and the rail's App headers put the profile first.

Unchanged in design: the chips ("All 5 · Asks you 1 · Probably stuck 1 · Limit reached 1"), a chosen chip saying what it hides ("4 more under All"), Runway by account with Out, Pick up where you left off.

## 0.5.1 design critique (2026-11-24, Opus, VALIDATION §5)

Opened at full size: narrowed-1280x800 light and marked-all-1440x900 dark (before and after the fix), beside the 0.4.1 re-score. Home is D-118's two columns in every capture: Needs you now as one card per need (the first card's primary the one filled button), the feed with its chips and Showing:, then Your apps and Runway by account on the right.

- **narrowed:** the Needs you chip chosen; "Filtered: Needs you × · Needs you now shows every need" says what's narrowed and how to undo it. In these captures (before F53, 1432a68d9) the chosen chip in light is only its bold word; F53 makes it a solid fill.
- **marked-all:** Finished chosen, "Mark all 3 reviewed" from the feed's ⋯, the toast "Marked 3 reviewed. Undo (5s)". **Before the fix** the ⋯ menu stayed open over its own toast, still offering "Mark all 3 reviewed". **Fixed** (e2544e734): a Mark all closes the menu. Re-captured (local) and checked by eye; home-review-all.test checks the menu is gone.
- **Weak:** the feed's ⋯ menu lines carry no icon (N8; `IconRead` exists for Mark all read): logged **F60**.

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 4 | Narrow the feed by kind; mark a whole kind at once with Undo. |
| 2 | Prominence | 4 | All first; the chips in one row with Showing:. |
| 3 | Default | 4 | All by default; the filtered line says how to clear it. |
| 4 | Mode | 4 | Calm. |
| 5 | Mock-up | 4 | The mock's chip row; "Everything ▾" for its Project and App filters (accepted in 67-home). |
| 6 | Areas | 4 | One row of chips, the filtered line under it. |
| 7 | Colour | 4 | Accent only on the toast's Undo and the one primary. |
| 8 | Type | 4 | Chips 13 px, the filtered line 12 px muted. |
| 9 | Actions | 5 | Open its page the one filled button. |
| 10 | Serious | 4 | Mark all has Undo (PAT-DES-1). |
| 11 | Doors | 4 | Each chip narrows in place; × clears. |
| 12 | Words | 4 | "Marks these finished sessions as looked at": says what it does. |
| 13 | States | 4 | After the fix: the menu closes once done. |
| 14 | Consistency | 4 | F60 fixed: the feed's ⋯ lines carry icons as every menu's (feed-menu). |
| 15 | Accessibility | 4 | Chips are a radio group. Not re-walked by hand this round; keyboard names and focus as the a11y gate checks them. |
| 16 | Hand walk | 4 | The PL1 walk (AJ-E2323) drove Home and the rail in Dev; not re-walked here. |
| 17 | System prompts | 5 | None. |
| 18 | Usability | 4 | No chip changes the rail (the spec checks). |

Lowest as first scored: 3 (line 14, F60 logged).

**Re-captured after F60 (2026-11-24, Opus):** the family re-rendered, with a new capture, feed-menu-1440x900-dark: the feed's ⋯ open under Finished. Each line has its icon in the menus' column: Include my actions (people), Mark all read (the read tick) over "Clears the new dots in the feed", Mark all 3 reviewed (a check) over "Marks these finished sessions as looked at". marked-all now shows the toast with the menu closed (it closes once chosen).

Lowest: 4 (line 14 was 3: F60 fixed).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Needs you's cards are tone fills with their level's mark (a stopped one in the broken tone), the most urgent first (F53, F66, F80). Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.2 (2026-11-26, AJ-E3713, Opus, both themes)

Re-captured on the host; every changed capture opened (contact sheets, four to a sheet) beside its last capture and the approved story-feed mock (`AIJuggler-design-refs/story-feed/`). Captures: home and narrowed at 1024, 1280 and 1440 (dark, light), feed-menu and marked-all at 1440 dark (All, then Finished on: "Mark all 3 reviewed" in the ⋯, then its toast).

**What changed (AJ-E3713).** Home's feed below the pinned needs is the story feed now: the tabs All · Needs you · Sessions · Tasks · Pools · Switches & limits · This Mac (the chosen one the accent's soft fill), the state chips Running / Finished / Failed in their soft tints with today's counts, Showing: Every app at that row's end, and posts in place of log rows: a tone card each with the App's own icon (or AI Juggler's mark), the calm line "**Claude Code CLI** · Work Max · 10 min", the story with its thing as an accent-soft chip, a quiet gesture bar (↑ ↓ + … Mark reviewed · ↗ Open). Nothing else on these screens moved. The chips are the story feed's tabs and state chips; narrowed shows Needs you chosen (the soft accent fill), the rail unchanged by any chip (the spec checks).

Scores unchanged but for: line 5 (Mock-up) 4: the feed follows the approved story mock (68-home-feed's 0.5.2 section lists the deviations); line 19 (Rich-mode colour) **4**: the feed's filters are choices, the chosen tab a soft accent fill, the state chips their own hues with a ✓ when on, the Showing picker's options with their icons; nothing chosen by a ring.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The lens row is All · Needs you · Sessions · Tasks · Pools · More ▾ (This Mac moved under More); the state chips Running 3 · Finished · Failed show no zero counts; all on the flat reading column.

Scores stand: fewer words in the row, the same chip pattern.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Scores stand; the J33 inset framing this family's last section noted is fixed.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** Home with its filter chips: Home's right column is one "Your apps" card (D-192): each App's row carries its Account's runway (bar and "58% left · resets at 3:13 AM", or an "Out · resets 4:13 AM" chip), the separate "Runway by account" card is gone and the column is taller.

Scores stand.
