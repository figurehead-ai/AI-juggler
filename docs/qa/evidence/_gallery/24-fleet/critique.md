<!-- captures: cea5be0d86d0 -->
# 24-fleet: the Processes page scrolled down to Automatic cleanup and Your other Macs, with a paired Mac Studio's leftover process

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

The colour steps work here: in both dark captures the process table, the Automatic cleanup card with its three per-account panels and the Your other Macs card each stand a clear step off the near-black canvas, and in light the white cards sit on the grey page; the per-account cleanup panels read as one group of alike things, and the Work Max toggle that is on now shows the lighter dark accent. The page still arrives scrolled, though, so the table's header row is above the fold and its last row, node (astro), is sliced through the middle inside the table's own scroll area, with its status, numbers and action button cut off (all four captures). The family is named for the machine filter, yet no Machine filter control is in view in any capture; what the captures actually show is the Mac Studio row, where the disabled "Clean..." button is a faint pink outline that is hard to read next to the green "Verified owned" mark, especially in machine-filter-1440x900-light.png. The 1024x700 captures are the same images as the 1440x900 ones (1440 px wide), so the narrower width is not shown. The rail rows now read "Stopped with an error" and "Limit reached · 0% left" with nothing cut. The second pass re-spaces the wide process table: the status column (11rem after a later fix) starts a little left of the first re-spacing, still clear of the process names, ":8081" now has a clear gap after "610 MB", and the age column sits a little further from the action buttons; Clean up (1)…, Go to session, Stop… and their ⋯ menus stay whole.

## Weak

- machine-filter-1024x700-dark.png, machine-filter-1440x900-light.png (all four): the machine filter the family is named for is not in view; the page is scrolled past it.
- machine-filter-1440x900-dark.png (all four): the node (astro) row is cut in half at the bottom of the process table, hiding its state and action.
- machine-filter-1440x900-light.png: the disabled "Clean..." button on the Mac Studio row is a pale pink outline with very low contrast.
- machine-filter-1024x700-*: identical to the 1440x900 captures; the narrower width is not captured.

## AJ-E710 retake (2026-11-07)

Retaken on release/0.4.1 for the Fleet gate's screenshot set (AJ-E710), both themes, every size the family has. First pass by a Sonnet agent against a written sheet; the points marked (checked) were confirmed by eye by Opus.

Processes scrolled to Automatic cleanup and Your other Macs, Mac Studio's row view-only (Clean… disabled). Still as before: the 1024 files are 1440-wide (no narrow capture), the node (astro) row is cut at the table's foot and the top row clipped, and the disabled Clean… is a faint pink.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. Processes content is unchanged; accounts now read as apps in the card titles (Claude Code CLI · Work Max).

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The lens switch's chosen segment is a solid fill; rail rows carry a model mark where the model changed (F77). Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The Processes page's Automatic cleanup is a card per app with icon rows and switches (as 18-ports). 

Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The machine filter's Processes page has Automatic cleanup in plain sentences: "Only dev servers and watchers AI Juggler can verify, after their session ended", and each switch says what on does (causes 3 and 5), so its three app cards are taller and the page runs further down. "Your other Macs" below it is as before.

Scores stand.
