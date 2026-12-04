<!-- captures: b230a380f2dd -->
# 90-outside-search: searching the words of sessions started outside AI Juggler, the setting and a History result

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

history is clean in both themes: the search field is focused with a violet ring, "Words are searched in every session." under it, and the one result shows its project as a green square and its profile as a magenta dot with the matching words in a sunken strip below the title; Ended and Archived (0) sit as a segmented control at the top right. settings-on shows the setting on the Privacy page with its live line ("Index: 212 MB so far · 1180 of 3412 sessions. It builds in the background."), its ticked checkbox and hint inside the raised "Usage statistics, crash reports and search" card, readable in both themes. settings-off is now re-rendered on the same 0.3.2 screen, so the pair finally compares like for like: the checkbox is empty and the line reads "Its index would take about 684 MB on this computer, for 3412 sessions." In dark the search ring, the ticked checkbox, the Desktop apps and Switching tiles and New session use the lighter accent. The second pass changed only the rail: the Refactor the settings screen row keeps its time whole in all six captures ("ai-ju… · viewed 2 min ago" where it read "viewed 2 mi…"). Both settings captures open scrolled so the usage radios above are sliced at the top edge, and the "Off" usage radio that shows is unselected, as on 84-privacy.

## Weak

- settings-on-1280x800, settings-off-1280x800 (both themes): the "Off" usage radio is unselected while usage statistics are off.
- settings-on-1280x800, settings-off-1280x800 (both themes): the capture opens with the usage option above "Off" sliced at the top edge.

## 0.5.1 design critique (2026-11-24, Opus, VALIDATION §5, batch B3)

Re-captured (History with an outside session's result, the Privacy setting on and off, both themes); opened at full size: settings-on-1280x800-light. Only the rail's lens moved (F53). The setting is one checkbox with what it does, what it keeps ("Index: 212 MB so far · 1180 of 3412 sessions") and that turning it off deletes the index.

- **Closed since 0.3.2:** the unselected Off radio reads as intended: usage statistics are not chosen yet, and the line under the card says so.
- **Weak, kept:** the capture opens with the usage choices above sliced at the top edge (framing); the usage choice's option boxes are outlined (84-privacy's family).

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 4 | Search what was said in sessions outside AI Juggler. |
| 2 | Prominence | 4 | The setting with its size line; History's result shows the matching words. |
| 3 | Default | 4 | Off by default, said. |
| 4 | Mode | 4 | Calm settings card. |
| 5 | Mock-up | 4 | AJ-E2604's setting. |
| 6 | Areas | 4 | One card, rules between its parts. |
| 7 | Colour | 4 | Violet only for the tick and the search focus. |
| 8 | Type | 4 | Label ink, help muted. |
| 9 | Actions | 4 | A checkbox; no primary. |
| 10 | Serious | 4 | Size before turning it on; off deletes the index, said. |
| 11 | Doors | 4 | History's result opens its session. |
| 12 | Words | 4 | Plain: "read from the tools' own files, which it never changes". |
| 13 | States | 4 | Building said with its progress. |
| 14 | Consistency | 4 | Privacy's other settings. |
| 15 | Accessibility | 4 | axe clean in the capture runs (no serious or critical); keyboard and zoom not re-walked this round. |
| 16 | Hand walk | 4 | Not re-walked by hand here; captured from the fixtures, both themes. |
| 17 | System prompts | 5 | Reads the tools' folders, primed by AJ-E1547's gate at setup. |
| 18 | Usability | 4 | Re-read against PAT-USE: the size and what it reads named before the tick. Match. |

Lowest: 4 (every line 4 or 5).

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** Settings › Privacy: Crash reports and Search the words of every session are icon rows, the search one with a switch (was a checkbox). The Settings navigation's icons are one muted tone (no coloured squares).

Scores stand. The same page's testing line noted in 62-privacy applies here.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** Settings › Privacy without the tests paragraph; its claims are plain sentences (J38).

Scores stand; the testing line the last section pointed to is gone.
