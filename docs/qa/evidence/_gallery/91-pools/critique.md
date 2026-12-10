<!-- captures: c7161816e4ab -->
# 91-pools: the rail's Pool grouping, Move to pool, Agent access

Design critique (D-57, AJ-E2814) against the reference screens: the row menus (77-menus), the rail's order menu, Usage and Processes. The baseline note says what changed on purpose; this says whether it is good.

## Checklist

| Check | Finding |
|---|---|
| Grid | The Pool grouping uses the rail's group rows; Move to pool is a list of pools in one bordered list. |
| Hierarchy | Sheet title, then the session ("ai-juggler · feat/read-model · Work Max"), then the pools. |
| Spacing | The rail's rhythm; the sheet's rows evenly spaced. |
| Icons | The sheet's pools have none, unlike the row menus' lines. |
| Shared controls | The grouping is the shared Segmented; Agent access uses the shared Picker. |
| Disabled reasons | The pool it's in says "It's here" instead of greying out. |
| Plain words | "ai-juggler · all sessions" names a project's own pool. |
| Type sizes | Body 14 px, hints 12 px. |
| Both themes | Checked dark and light. |
| 1280×800 and 1024×700 | Captured at 1280 only. |

## Good

- The rail's Pool grouping appears once a pool of yours exists; a pool's header opens its page.

## Weak

- The switch shows four segments in a 264 px rail; it fits only because segments size to their words.
- Move to pool's lines carry no icon or member count.

## Fixed

- Re-render: segments size by their words (Pool cut "Account" short).
- 0.3 (this branch): the old pool page's captures (pool-cards, pool-access, pool-sheet) were retired; the pool's page is the canvas, in 97-pool-canvas.

## Captures

| Capture | What is on it | What changed in 0.3 |
|---|---|---|
| rail-by-pool-1280x800 | The rail grouped by Pool: Checkout redesign with its session, then Not in a pool. | The 0.3 switch above Needs you (AJ-E2802). |
| move-to-pool-1280x800 | feat/read-model's Move to pool: Checkout redesign (It's here), Docs, ai-juggler · all sessions, New pool…. | The sheet closes with × (AJ-E2813). |
| settings-agent-access-1280x800 | Settings › Agent access: every pool's level and the rules you made. | The 0.3 header and shared Picker. |

## 0.3.2

rail-by-pool fits the four-segment switch (App, Project, Account, Pool) in the rail with Pool selected, groups the rail under "Checkout redesign 1" and "Not in a pool 1", and on Home the Your apps, Needs you and Runway by account cards stand off the canvas, with Sign in the one solid violet button. After the design fixes the dark captures carry the lighter accent on the logo mark, the New session buttons, Sign in, the Work Max progress bars and the "Measure its limits ›" link, which now read clearly against the near-black; in light only the top bar's "This Mac · Plenty of room" moved by a sub-pixel, and the bar stays one row with the whole "7 to clean up" pill. In the second pass the rail's "Refactor the settings screen" row cuts the project instead of the time ("ai-ju… · viewed 2 min ago", with a slightly wide gap after the "…"), and Home's "Personal needs its sign-in" card says its detail on two whole lines ("…AI Juggler never sees your password."), so the card is a line taller; the blurred Home behind move-to-pool shifted with it. move-to-pool still lists its three pools without icons or member counts; "It's here" is a quiet right-hand label, and New pool… and Cancel are both outlined, which is right when choosing a row is the action. settings-agent-access shows the pools as bordered rows inside a raised card, with Docs opened to its four radios (Work together selected, now the lighter violet in dark) and a "Messages put into sessions" fold; it is rows inside a card inside a card, but the names are bright, the "Work together · 1 rule ›" values a step dimmer, and nothing clips in either theme.

## 0.4.1 re-score (2026-11-07, AJ-E3305)

The whole family was retaken on release/0.4.1 for the 14-line re-score (AJ-E3305, `docs/qa/0.4-walks/design.md`) and opened on contact sheets, both themes, 1280 and 1024. Shared with every screen since the last shoot: the header's New session is tinted (one filled button per view), the Floor button is a split control with its own menu, This Mac's line is its dot below 1120 px, and the rail's App headers put the profile first.

Settings › Agent access is captured at 1024 too (it was 1280 only); the rail's Pool lens and Move to pool stay at 1280, since below 1100 px the rail folds to its icons.

## 0.4.6 (AJ-E3011 round 3): Settings › Agent access shows the pool's own controls

settings-agent-access (both widths and themes): a pool's row opens the same controls and words as its inspector — the on-their-own choice with its scope line, the wake example in view and Custom; then the folds "Allowed without asking" and "Messages into sessions", each with one plain line, closed at first. Settings' own copies ("Messages put into sessions", "Pause and ask after … replies in a row", "Stop all of them") are gone. Checked dark and light at 1024 and 1280: the radios' selected fill and the folds' chevrons read in both.

## Section titles fixed (2026-11-16)

Section titles re-rendered (6db085536): a colour token named like a type size (`--color-section` beside `--text-section`) had Tailwind build `.text-section` as a colour only, so every section title in the captures from 56f98a514 on was about 13 px regular grey. Re-captured and checked by eye against the earlier captures:

- settings-agent-access (both widths and themes): the pool headings ("Checkout redesign", "Docs") are 15 px semibold ink again; the rows under them sit a pixel off. Nothing else changed. Pass.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The move-to-pool dialog and Agent access settings are unchanged; the settings list gained AI and Models.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The Pool rail lens is unchanged; the key hint line (j k move between posts) now sits under the feed. Home behind it is in its 0.5.5 style: Needs you sits flat on the reading column with no tinted cards (D-169), the header counts sessions ("6 sessions", was "6 open"), the lens row reads All · Needs you · Sessions · Tasks · Pools · More with Running, Finished and Failed chips, Your apps' rows say Go to (was Open) over "N sessions · M working", and feed rows are narrated with the app's mark.

Only the backdrop changed; the family's own screen did not. Scores stand.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The Pool rail lens is unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** `move-to-pool`: only Home behind it (cause 2). `settings-agent-access`: the Look only hint is longer ("They see who's in the pool, what each is working on, the tasks, their own messages and shared documents. Anything more waits for your OK in Needs you."; settings copy, cause 3).

Scores stand.
