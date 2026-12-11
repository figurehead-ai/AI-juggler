<!-- captures: 21ec1dbf6180 -->
# 26-quota: a session's Usage tab: token counts, the account's 5-hour and weekly windows, and the live How it's going cards, in blocked, measured, no-data and stale states

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design fixes.

## 0.3.2

The colour steps read well: in dark the No token counts banner, Model card, account-window card and the How it's going cards all lift off the canvas, and in light the white cards sit cleanly on the grey page. The account window is the strongest element: a heading with the account name, each window's percentage in bold on the right, a thin bar, and a coloured reset line (red "Used up until 5:13 AM" in usage-blocked, amber "resets at 5:13 AM" in usage-measured), and usage-no-data swaps the bars for dashed lines with "Not measured yet" and "Measuring — shows after a little use". In dark the weekly bar and the Tokens / min sparkline now carry the lighter violet accent and read more clearly against the card. usage-stale now differs from usage-measured: both reset lines end "· as of 22 min ago", though that is the only stale cue, in the same small text and colour as the reset time. The rail status line now reads "Stopped with an error" whole instead of a cut age. Still off: the Model card is short beside the tall window card, leaving a large empty block under it; at 1280x800 the How it's going row is cut by the window edge; and "1 errors / 12 turns" is still ungrammatical.

## Weak

- usage-stale-1280x800-dark.png, usage-stale-1440x900-light.png (all four): the only stale cue is "· as of 22 min ago" appended to the reset lines in the same small text; no icon or colour marks the reading as old.
- usage-blocked-1440x900-dark.png (all captures): the Model card is much shorter than the account-window card beside it, leaving an empty block.
- usage-measured-1280x800-light.png (all captures): "1 errors / 12 turns" in the Errors card.
- usage-*-1280x800-*.png: the How it's going cards are cut by the window bottom, the Tokens / min sparkline sliced mid-bar.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The Usage tab keeps its cards; the window bars now take the runway's state colours (red out of room, green with room) and the session header gained Watch… and Resume.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The top bar folds what doesn't fit into More; the lens switch's chosen segment is a solid fill; rail rows carry a model mark where the model changed (F77); the Usage page's content is the same. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The session page's header gains a pane toggle at its right end, the state chip carries its mark ("× Stopped with an error"), and the conversation box has a find icon. The quota card and its words are unchanged.

Only the backdrop changed; the family's own screen did not. Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** Only the session header's actions differ: a disabled "Run in AI Juggler" button now sits beside Resume ("Out of room"), and the app chip shortens to "Work Max" (HEAD: "Claude Code CLI · Work Max") to make room. The Usage tab below (its account's window, "Used up until 5:13 AM") is unchanged. The new button is not one of 0.5.8's named causes (flagged for Opus: unattributed).

Scores stand, but the chip no longer names the app on this capture.
