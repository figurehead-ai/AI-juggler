<!-- captures: c9ff7a475cc2 -->
# 49-fleet-sync: Fleet with a paired Mac mini synced, offline with queued changes, with clock skew, and Home filtered to the offline Mac

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design fixes.

## 0.3.2

Fleet reads as two clear columns of raised cards (Link on and Paired machines on the left, This Mac on the right), with Add a machine… as the solid violet primary in the header; in dark it, the Link on switch and the Beta and Cloud chips now carry the lighter violet. synced shows Mac mini's state as a row of chips (green Connected · mTLS · v1.0, Synced, View only, Access…) and its sessions with Working and Asks you, and offline-queued swaps in Offline and an amber "↑ 12 changes queued" plus "was working" history, which tells the story at a glance. In the offline captures the extra strip above ("Mac mini — offline, last seen…" with Retry and Unpair…) still repeats the Last seen line and the Unpair… button that the card shows again just below. clock-skew adds its "⚠ Mac mini's clock is 12 min ahead…" warning as plain grey text, easy to miss. offline-board opens the View menu filtered to Mac mini, but the page is scrolled a few pixels so the "5 sessions need you" heading is still cut by the top bar. The rail fix shows in clock-skew, offline-queued and synced: the error rows read "Stopped with an error" whole, and the top bar stays on one row with "7 to clean up" and New session. Every capture was re-rendered.

## Weak

- offline-board: the "5 sessions need you" heading is cut along its top by the top bar.
- offline-queued, clock-skew: Unpair… and the last-seen time appear twice, in the offline strip and again in the Mac mini card.
- clock-skew: the clock warning has no warning colour and reads like ordinary help text.

## AJ-E710 retake (2026-11-07)

Retaken on release/0.4.1 for the Fleet gate's screenshot set (AJ-E710), both themes, every size the family has. First pass by a Sonnet agent against a written sheet; the points marked (checked) were confirmed by eye by Opus.

Offline and queued: an Offline chip, "↑ 12 changes queued" in amber, "was working". Still: the offline strip and the card both say Last seen and Unpair…; the clock-skew warning has its ⚠ but no warning colour.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. Fleet content is unchanged.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The View menu is unchanged; Needs you's cards are tone fills with their level's mark (a stopped one in the broken tone), the most urgent first (F53, F66, F80) behind it. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The rail's View menu is unchanged. Home behind it is in its 0.5.5 style: Needs you sits flat on the reading column with no tinted cards (D-169), the header counts sessions ("6 sessions", was "6 open"), the lens row reads All · Needs you · Sessions · Tasks · Pools · More with Running, Finished and Failed chips, Your apps' rows say Go to (was Open) over "N sessions · M working", and feed rows are narrated with the app's mark.

Only the backdrop changed; the family's own screen did not. Scores stand.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The rail's View menu is unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The View menu with its Mac submenu (Mac mini offline · last known) is unchanged; Home behind it has the Your apps card (D-192).

Only the backdrop changed; the family's own screen did not. Scores stand.
