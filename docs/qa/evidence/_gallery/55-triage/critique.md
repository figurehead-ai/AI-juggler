<!-- captures: 6805c9fc5515 -->
# 55-triage: Home as a triage view: what needs you, what is parked, runway per account and what to pick up, plus the empty first-run Home

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design fixes.

## 0.3.2

On the populated Home the Needs you, Parked until a reset, Runway by account and Pick up where you left off cards stand off both canvases. "Open its page" on the top Personal row is the only solid violet button in the main area, so the next step is obvious. The amber "Asks you" and "0% left" and the violet runway bar give the right column some colour. In dark the design fixes show as the lighter violet on Open its page, the Work Max runway bar, the Measure its limits links and the bar's New session. In the comfortable 1440 rail (both themes) the status lines now show their age whole or not at all: "Stopped with an error" and "Parked 2h 13m · 0% left" no longer end in a cut "· 2…". Comfortable and compact differ only in the rail. In the compact captures the rail's first rows are still cut to "Fa…" and "Fake D…", and their app badges and ages don't line up. The empty Home is clear: "Ready when you are", a Start your first session card with a solid violet New session, and the Jump to a session's own window prompt with a small solid Allow. But Runway by account still sits alone in the right column with an empty left half beside it, and the rail's project rows cut their meta ("1 min ago · 17 conversations · …", "1 h ago · 11 conversations · Pe…").

## Weak

- home-populated-1440x900-compact-dark/light: in the rail, the first Fake Desk rows are cut to "Fa…" and "Fake D…", and their badges and ages sit at different x positions.
- home-empty-1440x900-dark/light and home-empty-1024x680: Runway by account sits in the right column with nothing beside it, which leaves a large empty block on the left.
- home-empty (all four): three New session buttons compete (the bar, the card and the rail).
- home-empty-1440x900-dark/light: the rail's project rows cut their meta mid-word ("1 h ago · 11 conversations · Pe…" under storefront).

## 0.5.1 design critique (2026-11-24, Opus, VALIDATION §5)

Opened at full size: home-empty-1440x900 light and home-finished-1024x680-compact dark, beside the 0.3.2 ones. Home is D-118's two columns in every capture: Needs you now as one card per need (the first card's primary the one filled button), the feed with its chips and Showing:, then Your apps and Runway by account on the right.

- **home-empty:** "Ready when you are", the feed's empty state "Quiet so far. When your apps start, finish or ask you something, it shows here." with New session (filled) and Open an app, the permission card ("Jump to a session's own window … Not now · Allow"), Your apps' three not running with Start, Runway "Not measured yet · How it's measured ›" for each.
- **home-finished:** at 1024 compact, the Finished chip chosen with Parked until a reset and Needs you above.
- **Since 0.3.2:** the empty Home no longer leaves Runway alone in the right column (Your apps sits over it); the three New session buttons remain (the top bar's, the rail's, the empty card's), each in its place; the cut project meta stays as truncation.
- **Weak:** the empty feed shows its five chips, Showing: and ⋯ over "Quiet so far…": filters with nothing to filter (D-127). Hiding them also hides "Include my actions", so where that switch lives needs a call: logged **F56**.

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 4 | What needs you, what's parked, runway, the activity; on day one, how to start. |
| 2 | Prominence | 4 | Needs you first; the empty state's New session the one filled. |
| 3 | Default | 4 | New session filled when nothing waits (quiet). |
| 4 | Mode | 4 | Calm. |
| 5 | Mock-up | 4 | Matches the home-feed mock; its empty state is ours (R8). |
| 6 | Areas | 4 | Two columns, the permission card one card. |
| 7 | Colour | 4 | Amber and red only on needs; the empty Home has none. |
| 8 | Type | 4 | As Home. |
| 9 | Actions | 4 | One filled; three New session doors in three places (the global ones quiet). |
| 10 | Serious | n/a | Nothing destructive. |
| 11 | Doors | 4 | Open an app, Start, How it's measured each open their thing. |
| 12 | Words | 4 | F56 fixed: an empty feed shows no filters; its card offers Include my actions. |
| 13 | States | 4 | One empty state for the feed; Runway says "Not measured yet" once per account. |
| 14 | Consistency | 4 | Home's cards. |
| 15 | Accessibility | 4 | Not re-walked by hand this round; keyboard names and focus as the a11y gate checks them. |
| 16 | Hand walk | 4 | The PL1 walk (AJ-E2323) drove Home and the rail in Dev; not re-walked here. |
| 17 | System prompts | 4 | The permission card primes Accessibility and Automation before any prompt (PAT-OSP). |
| 18 | Usability | 4 | A newcomer sees how to start, with no filters before there's anything to filter. |

Lowest as first scored: 3 (line 12, F56 logged).

**Re-captured after F56 (2026-11-24, Opus):** the family re-rendered; opened home-empty (1024 and 1440, both themes) and a populated one. The empty feed is its card alone: "Quiet so far…", New session and Open an app, then a muted line "Your own actions aren't shown. Include my actions" (the switch the hidden ⋯ held, the one thing that can change an empty feed). The chips, Showing: and ⋯ are gone above it; with anything in the feed, or a filter on, they are as before. The chosen segment is F53's solid fill.

Lowest: 4 (line 12 was 3: F56 fixed).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Needs you's cards are tone fills with their level's mark (a stopped one in the broken tone), the most urgent first (F53, F66, F80). Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.2 (2026-11-26, AJ-E3713, Opus, both themes)

Re-captured on the host; every changed capture opened (contact sheets, four to a sheet) beside its last capture and the approved story-feed mock (`AIJuggler-design-refs/story-feed/`). Captures: home-populated and home-finished at 1024 and 1440, comfortable and compact (dark, light).

**What changed (AJ-E3713).** Home's feed below the pinned needs is the story feed now: the tabs All · Needs you · Sessions · Tasks · Pools · Switches & limits · This Mac (the chosen one the accent's soft fill), the state chips Running / Finished / Failed in their soft tints with today's counts, Showing: Every app at that row's end, and posts in place of log rows: a tone card each with the App's own icon (or AI Juggler's mark), the calm line "**Claude Code CLI** · Work Max · 10 min", the story with its thing as an accent-soft chip, a quiet gesture bar (↑ ↓ + … Mark reviewed · ↗ Open). Nothing else on these screens moved. home-finished shows the Finished state chip on (✓ Finished, the other chips without their count): the finished posts by day.

Scores unchanged but for: line 5 (Mock-up) 4: the feed follows the approved story mock (68-home-feed's 0.5.2 section lists the deviations); line 19 (Rich-mode colour) **4**: the feed's filters are choices, the chosen tab a soft accent fill, the state chips their own hues with a ✓ when on, the Showing picker's options with their icons; nothing chosen by a ring.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The same Home changes as 53-parked: Needs you flat, the Parked row, Your apps with Go to.

Scores stand (J33 applies).

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Scores stand; the J33 inset framing this family's last section noted is fixed.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** Home behind the screen has one "Your apps" card in its right column (D-192): each App's row carries its Account's runway (a bar with "58% left · resets at 3:13 AM", or an "Out · resets 4:13 AM" chip that wraps inside the row), and the separate "Runway by account" card is gone, so the column is taller. The finished and populated lists, in compact and comfortable at 1024 and 1440, keep their rows, "Parked until a reset" and feed; the feed rows' action strip also shows a fifth, comment-bubble icon (flagged with 01-rail).

Scores stand.
