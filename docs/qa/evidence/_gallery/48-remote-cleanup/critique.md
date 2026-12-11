<!-- captures: d3a1ca7b9ae9 -->
# 48-remote-cleanup: Processes with Automatic cleanup and Your other Macs, cleaning a left-behind node on Mac mini and the refusal when its identity changed

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

The three blocks (process table, Automatic cleanup with one card per account, Your other Macs) stand off the canvas, and the Mac mini card is easy to scan: node pid 4242 with a green "Verified owned" chip and a red Clean…, python3 with "Not owned — never touched". confirm's "Clean node on Mac mini?" popover is short and explains the re-check, with a red Clean on Mac mini beside Cancel. The page is still captured scrolled: the first table row (webpack at 1024, Billing webhooks at 1440) is cut under the top bar, and at 1440 the node (astro) row is cut in half by the table's bottom edge. In light the off switches in Automatic cleanup are pale grey on white and hard to see. In identity-changed the refusal "Mac mini refused: Refused — identity changed…" still repeats "refused", is plain body text with no warning colour, and sits under a row that still shows "Verified owned" and an active Clean…. The design fixes show at the edges: in dark the Work Max "Tidy left-behind dev servers" switch and the logo mark take the lighter violet, and at 1440 the rail's error row reads "Stopped with an error" and the Personal row "Limit reached · 0% left" whole. The second pass only re-spaces the process table: at 1440 State is 11rem wide and starts further left, with CPU and Memory at even gaps, and at 1024 the cut top row now shows its Stop… and ⋯ whole at the right edge. Every capture was re-rendered.

## Weak

- grouped, identity-changed, confirm at 1440: the node (astro) row is cut in half by the process table's bottom edge.
- grouped, identity-changed, confirm (both sizes): the top row of the table is cut under the top bar.
- identity-changed: "Mac mini refused: Refused — …" repeats the word, has no warning style, and the row keeps "Verified owned" and Clean… next to it.
- grouped-light, identity-changed-light: the off switches in Automatic cleanup nearly vanish on the white cards.

## AJ-E710 retake (2026-11-07)

Retaken on release/0.4.1 for the Fleet gate's screenshot set (AJ-E710), both themes, every size the family has. First pass by a Sonnet agent against a written sheet; the points marked (checked) were confirmed by eye by Opus.

Mac mini's rows: node with "✓ Verified owned" and a red Clean…; python3 "Not owned — never touched"; the confirm "Clean node on Mac mini?" with Cancel and a red Clean on Mac mini. The sweep found the confirm let Tab out and gave focus to the page body on close; fixed in 2d6df1e07 (focus returns to Clean…). Still: the node row is cut at the foot at 1440.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The cleanup dialog is unchanged; names read Claude Code CLI · Work Max.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The lens switch's chosen segment is a solid fill; rail rows carry a model mark where the model changed (F77). Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** "Clean node on Mac mini?" is in the dialog style: icon title with the app as subtitle, one plain line, Stops / Leaves / Checks first rows, Cancel · Clean on Mac mini. The Processes page behind shows the Automatic cleanup cards.

Scores stand: the change follows the design system's patterns and opens no new weakness.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The Processes page above "Your other Macs" has Automatic cleanup in plain sentences (causes 3 and 5): "Only dev servers and watchers AI Juggler can verify, after their session ended", and each switch says what on does, so the three app cards are taller. The remote rows ("Verified owned", "Refused — identity changed: pid 4242 is no longer the recorded process", "Not owned — never touched") are as before.

Scores stand: the change follows the design system's patterns and opens no new weakness.
