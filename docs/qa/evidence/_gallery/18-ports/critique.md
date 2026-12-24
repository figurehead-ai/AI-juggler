<!-- captures: 539396073d3b -->
# 18-ports: the Processes page's Ports tab (port inventory and automatic cleanup), and the sheet warning that a port is already held

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

inventory-* are clear: four raised count cards (7 to clean up in amber, 1 didn't stop in red), tabs with counts, and a Port inventory card with the port and PID in mono, the owner below, and a status chip on the right ("Running in a session", violet "Left running", "Picked up after restart", "Not from AI Juggler"); the Automatic cleanup card lists one card per account with labelled toggles. The cards stand well off the darker canvas, and in light the white cards sit on grey. In inventory-1024x700-dark the top bar keeps one row by leaving out the cleanup pill and This Mac line (the page's own count card shows the 7), and the rail rows in the light capture now end "Stopped with an error" and "Limit reached · 0% left" with nothing cut. The port warning in warning-sheet-1440x900-dark and -light is fixed: ":5173 is already held by an orphan from claude-code (s-1a2b3c4d) (2h)." with "Free this port" and "Launch anyway" now sits on a solid sheet with a violet edge, so its text no longer runs over the page. The sheet is anchored at the top and still covers the header's Tasks, Accounts, Usage and History links and the start of the This Mac line, and its two buttons have equal weight, so neither reads as the suggested choice. In the second pass only the session page behind the sheet changed: its terminal's black now fills the card to its rounded edge (the lighter frame in dark and the white one in light are gone), so "Work Max · session" sits inside a black margin instead of flush at the edge. All captures were re-rendered.

## Weak

- warning-sheet-1440x900-dark, warning-sheet-1440x900-light: the sheet covers the header navigation from "Ta…" to "History"; "Free this port" and "Launch anyway" look the same.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The Ports tab and the Free this port popover read the same; behind the popover the session page's header gained Watch… and its body shows the conversation.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The lens switch's chosen segment is a solid fill; rail rows carry a model mark where the model changed (F77). Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** Processes' "Needs you" tab is "To look at"; Automatic cleanup is a card per app with icon rows (Tidy left-behind dev servers, Also after a crash) and switches, with Preview buttons. In the inventory the port rows' order flipped (:8000 now above :8080), a fixture ordering change review.md flags, not a design change.

Scores stand: the change follows the design system's patterns and opens no new weakness.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The port warning sheet is unchanged. Behind it, the session page's reply area is one compact row (J32).

Only the backdrop changed. Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The Ports inventory and Automatic cleanup read in plain sentences. The :8000 row now says "Not in a session" with "Shown only: not verified safe to stop" (HEAD: "Not from AI Juggler", "Not started by AI Juggler, so it is only shown"; cause 5). Automatic cleanup's heading says "Only dev servers and watchers AI Juggler can verify, after their session ended", and each switch says what on does: "When a session of this app ends normally, stops the dev servers and file watchers it left running, 1 minute later." and, for the crash switch, "5 minutes after a crash you get a notice. Its dev servers and file watchers stop 30 seconds later, unless you choose Undo." (cause 3). The right-hand cards are taller.

**Weak.** At 1440x900 the capture ends inside the crash switch's hint ("... unless you choose Undo" is cut by the bottom edge); the hint is longer than the old one and the frame did not grow. Scores stand.

**Opus check (2026-12-10).** the cut hint at the bottom is the viewport's edge, not clipping inside the card.

## The reply area without "Continue here…" (2026-12-24)

The maintainer on Nightly 0.5.15: beside Go to it, "Continue here…" read as a way to answer, and it switched accounts, which the page's own Switch account… already does. It is gone from under the conversation. What is left is one sentence and, where the session is open, Go to it. Every re-captured picture was compared with its last one, the change outlined, and opened by eye in every theme it has: Go to it stands alone at the right of its sentence (an ended session has the sentence and What does this mean? only), nothing moved over anything else, and no picture says "Continue here…" any more.

Scores stand.
