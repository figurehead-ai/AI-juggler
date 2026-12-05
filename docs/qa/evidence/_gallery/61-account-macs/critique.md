<!-- captures: c03186fab928 -->
# 61-account-macs: Fleet: your other Macs found through your Figurehead account, and comparing fingerprints to pair one

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design fixes.

## 0.3.2

On Fleet, the Link off, Paired machines, Your Macs on Figurehead and This Mac cards stand off both canvases. The two-column layout puts this Mac's identity on the right and the other machines on the left. The Studio row in Paired machines is crowded: its fingerprint is squeezed into a narrow four-line column beside the green "Connected · mTLS · v1.0" and "✓ Synced" chips. In light, the disabled "Add a machine…" is still a pale violet block with white text that is hard to read. The compare dialog lays out the two fingerprints in side-by-side boxes. Each fingerprint still wraps in the middle of a group ("8C3 / E 0D91", "9C7 / E 2D40"), which makes them harder to compare by eye, the one job of this dialog. "Pair (View only)" is still a violet-edged outline, not solid violet. The design fixes show only as the lighter dark accent (the Beta chip, the ticked checkbox, Pair's edge, the bar's New session) and the rail's ai-juggler row, which now reads "Stopped with an error" whole.

## Weak

- compare-1280x800-dark/light: both fingerprints wrap in the middle of a four-character group, so they are hard to compare group by group.
- list-1280x800-dark/light: the Studio fingerprint is squeezed into a narrow four-line column inside the Paired machines row.
- list-1280x800-light: the disabled "Add a machine…" is pale violet with white text, low contrast.
- compare-1280x800-dark/light: "Pair (View only)" is an outline, not the solid primary.

## AJ-E710 retake (2026-11-07)

Retaken on release/0.4.1 for the Fleet gate's screenshot set (AJ-E710), both themes, every size the family has. First pass by a Sonnet agent against a written sheet; the points marked (checked) were confirmed by eye by Opus.

Your Macs on Figurehead with Compare and pair…; the fingerprints still break inside a group ("8C3 / E 0D91") and the Studio row is crowded.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The pairing dialog and Fleet page are unchanged.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** "Pair with Mac mini": icon title with "Found through your Figurehead account; your Macs still connect directly", the two fingerprints in two boxes, the don't-match warning as a marked note, the confirmation as a check row ("It starts at View only; you can allow more later in Fleet."), the button "Pair with Mac mini" (was "Pair (View only)").

Scores stand: the change follows the design system's patterns and opens no new weakness.
