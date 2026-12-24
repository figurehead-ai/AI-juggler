<!-- captures: 177f93101246 -->
# 99-keep-alive: Open starts an app that isn't running, and Keep alive (0.3.3)

Design critique (D-57, AJ-E2814). First critique of this family, written at 0.3.3 from its captures.

## 0.3.3

Five screens, both themes, on the places desktop (two Claude profiles and ChatGPT running, a Lab profile kept alive that's down, an old one).

**home-kept.** Your apps gains a fifth tile after the four session tiles: Claude with the Lab badge, a dashed border, "Not running · keep alive starts it" in the quiet grey, and Start Claude in the same outline button as the other tiles' Open. The dashed edge says "not here" without a colour of its own, and the tile keeps the row's grid width. The Work Max tile carries a small violet "kept alive" pill under its count. A first pass wrote "· kept alive" inline, which wrapped to a line starting with a dot; the pill wraps as a unit.

**home-paused.** The same tile, its line in the warning colour: "Keep alive paused: it stopped 3 times in 10 minutes", on two lines, Start Claude under it. The tile reads as the one thing in Your apps to look at, which is right for a pause.

**settings-your-apps.** Settings › Desktop apps opens on the new section, its heading framed (the jump's focus) above five rows. Each row has the app's icon, its name with the profile as Home names it ("Claude · Work Max"), a grey state line, then Start or Open, the "Keep alive" word and its switch. Kept-alive rows come first. The paused Lab row adds the amber "Open it to start it and keep it alive again." with the warning icon, as other Settings warnings do. Forget shows only on the idle closed row (Old), as a quiet ghost button. Every switch and button lines up in one right-hand column. The footer explains Start and Keep alive and their limits in three lines.

**session-open-in.** The ended session's header: Continue in AI Juggler (the one primary), then "Open in Claude" and "Copy resume command" as secondaries. The button names the app only; the profile is the Personal chip under the title, and the full "Open in Claude · Personal" is its accessible name and tooltip. A first pass printed the profile in the button and cut the title to "Add pagination to the ord…"; now it reads "…to the orders end…". Where it runs says "App · Not open now · last in Claude" above "Profile · Personal", so the card and the button agree on where the session was.

**rail-menu-keep.** A right-click on Claude · Work Max in the rail opens its menu: Open its page, Bring it forward, Keep alive with a violet ✓ at the right, Fold. The ✓ is drawn as the rail's order menu draws its own. A first pass had the item ticked for screen readers but showed no tick.

## 0.3.4

Re-taken after D-64 (the rail's App grouping is about apps) and the fix for the shell scrolling under the rail.

**home-kept, home-paused.** Your apps now gives every remembered closed app a tile, not only the kept-alive ones: Lab first (kept alive), then Old ("Not running · seen 9 days ago"). Both use the dashed border and Start. The tiles name the app as the open tiles do, "Claude app" with the profile badge under it, and "Start Claude app". The accessible name is "Start Claude app · Lab", so it still contains the visible words (axe caught the first pass, which said "Start Claude · Lab"). In the rail, the Claude app groups end with a quiet "Last 1 inactive" link and its chevron.

**settings-your-apps.** It opens with the top bar in place again. A first pass of the 0.3.4 rail had shifted the whole window up 76 px: the new inactive-app rows' screen-reader names were positioned by the rail, outside its scrolling list. The rows' buttons now hold them, and so do the place headers', which had the same latent problem far down a long list. The rows still say "Claude · Lab"; Settings' words follow D-62 in 0.4.

**session-open-in, rail-menu-keep.** Unchanged in substance. While a search hides an app's open sessions, that app isn't listed as an inactive app: the search rail shows only Ended today, as before.

## Weak

- settings-your-apps: the word "Keep alive" repeats on every row beside its switch. It names each switch, but a column heading would be quieter.
- home-kept: the closed tile shows no runway, though the session tiles do. Its account is known when its sessions ran on one.

## 0.5.1

Re-captured against 0.5.1: Home's Your apps rows, the rail menu with its ticked Keep alive, and the Settings toggles are tonal with soft shadows; the paused app's amber line is words only. Content did not change. Then F87 (523a00bb1): session-open-in-* lists the ended session once, under Ended today; Open now's Personal App, there only for that match, is gone.

Nothing broken (checked both themes).

**0.5.1 F98 (Opus, 2026-11-24):** `rail-menu-keep` (both themes): the running Claude app · Work Max's rail menu has Quit… (the stop mark, as Processes' Stop…) right under Restart…, before Keep alive, so the quit-only action is where Restart… is. Quitting it here pauses Keep alive for that App until its next Open ("Keep alive paused: you quit it in AI Juggler"), so the tick beside Keep alive and the quit don't fight. Nothing else moved.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** home-kept: Your apps' rows say "2 sessions · 1 working · kept alive" with Go to; Home's column is flat. New captures settings-moving-ready and settings-moving-after-update show Settings › Desktop apps with Moving conversations (J31: a move waits for the next update and says so). The "Your apps" heading shows the jump's focus frame, as the 0.3.3 section describes for this page.

| # | Line | Score | Note |
|---|---|---|---|
| 12 | Words | 4 | "Moves after an update" says when, not how it's built. |
| 19 | Rich-mode colour | 4 | Icon rows and switches, the accent for on; the jump's focus frame is the one outline. |

The other lines are as the sections above scored them.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs. In session-open-in the ended session's reply area is one compact row ("It ended outside AI Juggler, so nothing here can send to it." with Continue here… beside it) (J32).

| # | Line | Score | Note |
|---|---|---|---|
| 19 | Rich-mode colour | 4 | Unchanged. |

The other lines are as the sections above scored them.

## 0.5.7 round (2026-12-06)

Re-captured on release/0.5.7 after D-178 (consistent options), D-179 (moves gated on formats) and D-176 (no "started by AI Juggler" words). Every changed capture was diffed against its HEAD image (a pixel diff, the changed box per capture); Opus opened old and new side by side for the most-changed ones.

**What changed.**
- Settings › Desktop apps' Moving conversations row adds when the formats were last checked ("Formats checked just now.").
- Its footer says the formats are checked at every start, after every update of the app, whenever the page opens and before each move (D-179).
- After an update with drift, the row adds that Move anyway… on the switch screen takes a backup first.
- session-open-in's rail follows D-176's words.

Scores stand unless a table below says otherwise: the change follows the design system's patterns and opens no new weakness.

| # | Line | Score | Note |
|---|---|---|---|
| 19 | Rich-mode colour | 4 | The settings rows keep their tone and app icons; the moves row's "Not yet" pill is the neutral chip, its words plain ink. |

## The reply area without "Continue here…" (2026-12-24)

The maintainer on Nightly 0.5.15: beside Go to it, "Continue here…" read as a way to answer, and it switched accounts, which the page's own Switch account… already does. It is gone from under the conversation. What is left is one sentence and, where the session is open, Go to it. Every re-captured picture was compared with its last one, the change outlined, and opened by eye in every theme it has: Go to it stands alone at the right of its sentence (an ended session has the sentence and What does this mean? only), nothing moved over anything else, and no picture says "Continue here…" any more.

Scores stand.
