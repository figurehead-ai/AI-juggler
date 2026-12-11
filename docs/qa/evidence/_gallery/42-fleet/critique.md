<!-- captures: 69921036ef0b -->
# 42-fleet: the Fleet page for pairing other Macs, in its link, trust and pairing states

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design fixes.

## 0.3.2

The Fleet page reads in clear blocks: title with a Beta chip, a brighter intro sentence, the Link card, Paired machines, This Mac, and the Figurehead "Cloud" line; in dark every card stands off the canvas, and in light they are white on grey. Status chips carry the state ("Connected · mTLS · v1.0" green, "Degraded · v1.1" amber, "Offline" grey), the connection banners in connection-banners are ringed in amber, trust-broken puts its warning in its own amber-edged card with "Reset trust…", and the unpair confirm uses a red-tinted Unpair. With Link on (unfinished) "Add a machine…" is the solid violet primary, now in the lighter dark accent along with the Link toggle, the Beta and Cloud chips and New session; with Link off it is still a pale violet that looks pressed rather than disabled. The rail at 1280 now shows "Stopped with an error" whole, where the first pass cut the age. The machine rows are unchanged: the two-column layout at 1280 is too narrow for them, so in paired and unfinished "Office iMac" wraps onto two lines and its fingerprint stacks one group per line into a tall column, and at 1024 Unpair drops to its own line. The layout also still changes between states: This Mac sits in the right column in connection-banners, paired, trust-broken and unpair-confirm but falls below everything in this-mac, and the top bar shows the Fleet item in some captures and the "This Mac · Plenty of room" line instead in this-mac and trust-broken. All captures were re-rendered.

## Weak

- paired-1280x800-*, unfinished-1280x800-*: Office iMac's name wraps and its fingerprint stacks one group per line in a tall narrow column.
- paired-1024x680-*: Office iMac wraps and its Unpair button drops to a line of its own.
- unfinished-1024x680-*: Office iMac's fingerprint is on one line while Mac mini's wraps into three, so the two rows don't line up.
- this-mac-1280x800-*: This Mac falls below the list instead of the right column used in the other states.
- this-mac-*, trust-broken-*: the top bar has no Fleet item while the other states show it as the current page.
- connection-banners-*, paired-*, this-mac-*, trust-broken-*: the disabled "Add a machine…" is a pale violet that reads as pressed, not unavailable.

## AJ-E710 retake (2026-11-07)

Retaken on release/0.4.1 for the Fleet gate's screenshot set (AJ-E710), both themes, every size the family has. First pass by a Sonnet agent against a written sheet; the points marked (checked) were confirmed by eye by Opus.

The Fleet page with its Beta chip, the Link card, Paired machines and This Mac; every chip carries words. Still as before: Office iMac's name and fingerprint stack into a tall row at 1280, and its Unpair drops to its own line at 1024; a disabled Add a machine… reads pressed rather than unavailable. The 1280 `paired` capture shows Link off beside a Connected Mac (the fixture's mix).

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. Fleet content is unchanged.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The top bar folds Fleet into More; the Macs' fingerprints sit under their names, and a Cloud bar offers finding your Macs through your Figurehead account. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The Unpair dialog: icon title "Unpair Mac mini? · View only · paired with a code", Ends / Stays / Way back icon rows, the button "Unpair Mac mini" in the destructive style.

Scores stand: the change follows the design system's patterns and opens no new weakness.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image; a Sonnet checker opened old and new for the matching gate baselines, and Opus checked the flags.

**What changed.** Fleet no longer shows the "Find your Macs through your Figurehead account" chip: Find my Macs is unshipped (#36/#37), so nothing offers it. The This Mac card moves up into the freed space. Nothing else on these screens changed.

Scores stand: one fewer promise of a feature that does not ship.
