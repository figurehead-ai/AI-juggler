<!-- captures: 2b0491e7250b -->
# 90-processes: the Processes page, what sessions and apps run and left behind, ports, cleanup history, automatic cleanup and stopping, at 1280, 1680 and 2000

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

The four count tiles (7 to clean up in amber, 1 didn't stop in red, 1 waiting, 24 running) and the process table stand as raised cards in both themes, and the table keeps a clear hierarchy: app group rows, session rows with a dimmer summary, then processes with coloured state words and marks (amber Left behind, red Didn't stop, cyan Working) and small CPU sparklines. The design fixes show here only in dark, as the lighter accent: the logo mark, the New session buttons in the top bar and the rail, the "Left running" pills on Ports, the on switch for Work Max's "Tidy left-behind dev servers" (ended-*, history-*, rules-preview) and the selected radio in the stop dialog are a brighter violet; the light captures are unchanged apart from sub-pixel shifts in the top bar, where session-tab-1680x1000 keeps "This Mac · Plenty of room" and the whole "7 to clean up" pill on one row. At 1280 the Owner column drops; after the second pass the columns are re-spaced, so group summaries are whole ("payments · 4 processes · 3.0 GB · 3 %") and Ports sits a clear gap from Memory, and with State now 11rem wide "Left behind while closed" ends with a clear gap before the CPU figure in running-* and attention-* at 1280 in both themes. At 1680 and 2000 the only change is a wider gap before Ports; at 2000 the page is a centred column with wide gutters and its 12 px type looks small. In every light capture with Automatic cleanup (ended-*, history-*, ports-*, rules-preview) the off switches are still pale grey tracks on white that nearly vanish. other-apps opens with the table scrolled so the first visible row's top half sits under the sticky column header, the filters popover ends on its "App" heading with the options below it cut, and large's group row reads "2500 %" CPU, a sum that looks like an error. The stop dialogs use a coral (dark) or red (light) destructive button that names the PID and port ("Stop vite (PID 8123) and free :5173"), readable, but their radios still sit at the dialog's right edge, far from "This process only" and the other labels. The rail's status lines show whole ("Stopped with an error", "Probably stuck"), and after the second pass the Open now row keeps its age too: "ai-j… · 3 h ago Probably asks you" where it read "ai-jugg… · 3 …".

## Weak

- history-1280x800-light.png, ended-1280x800-light.png, ports-1680x1000-light.png, rules-preview-1680x1000-light.png: the off switches in Automatic cleanup are nearly invisible on white.
- other-apps-1680x1000-dark.png, other-apps-1680x1000-light.png: a half-hidden row under the sticky table header.
- filters-1680x1000-dark.png, filters-1680x1000-light.png: the Filters popover ends on its "App" heading with the options cut.
- large-1680x1000-dark.png, large-1680x1000-light.png: "2500 %" CPU on the group row reads as a mistake.
- stop-1680x1000-dark.png, stop-1680x1000-light.png: the What to stop radios sit at the dialog's right edge, away from their labels.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The Processes table is unchanged.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Needs you's cards are tone fills with their level's mark (a stopped one in the broken tone), the most urgent first (F53, F66, F80); the lens switch's chosen segment is a solid fill; rail rows carry a model mark where the model changed (F77); on the session tab the rail holds Needs you's late rows behind its "new above" pill (nothing moves after it appears). Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The Stop dialog in the new style (as 20-kill: Checked / Stops / How rows, What to stop as icon cards, Details folded, "Stop vite and free :5173"); the process rows windowed (J20, J25).

Scores stand: the change follows the design system's patterns and opens no new weakness.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The Stop sheets say what the session is (cause 5): "In a CLI app session" (was "Started by AI Juggler"), "the same process (same start time and program)", "This process and its helpers: The ones AI Juggler can verify"; for another app's process, "In a session in ChatGPT" and "Leaves … left running: not verified safe to stop" (was "not started by AI Juggler: left running").

Scores stand.
