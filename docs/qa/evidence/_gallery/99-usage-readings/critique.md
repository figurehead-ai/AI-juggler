<!-- captures: 39bee0e5aa32 -->
<!-- captures: pending -->
# 99-usage-readings: Usage readings' switch when it can't act

Design critique (D-57, Opus, 2026-12-14) of AJ-E3876's 0.5.10 disabled state (D-127 amended): Settings › Accounts › Usage readings' "Open a closed Claude app profile to read its usage" with no Claude app profile among the user's apps (reason and Add apps), and with Keep alive on for every profile (reason alone). Against the d126 kit's setting rows and the design system's row note (L1, quiet info glyph). Captured by `ui/tests/visual/usage-readings-gallery.spec.ts`, both themes at 1280×800; axe 0 critical or serious on each.

## Checklist

| Check | Finding |
|---|---|
| Grid | The row as before: icon, title, hint, the switch on the right; the reason one line under the hint, aligned with it. |
| Hierarchy | Title in ink, hint in ink-2, the reason in the row note's label size with the info glyph. |
| Spacing | The row note's own spacing (as Keep alive's paused note). |
| Icons | The row note's info glyph only. |
| Shared controls | `SwitchRow`, `RowNote` (note tone), the inline accent button the cache rows use for "its own switch". |
| Disabled reasons | Disabled with the reason and, where there is one, the step: "Nothing to open yet: none of your apps is a Claude app profile." Add apps; "Nothing to open: Keep alive keeps each of your Claude app profiles open, and an open profile reads its own usage." |
| Plain words | No internal term; the hint still says what on does. |
| Both themes | Checked by eye; the greyed switch keeps its on position, the reason AA on the card. |
| 1280 | The kept-alive reason wraps to two lines within the row; nothing cut. |

## Good

- A switch that can do nothing no longer reads as a choice, and the one step that changes that is beside the reason.
- The stored value is kept (on, greyed), so adding a profile later finds it as left.

## Weak

- The landing ring on the "Usage readings" heading shows because the capture opens Settings at that section; it fades as in use.

## Scores

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 5 | Say why the switch can't act, and how to change that. |
| 2 | Prominence | 4 | One quiet line under the row. |
| 3 | Default | 5 | On by default, kept. |
| 4 | Mode | 4 | Settings' rich rows; the reason calm. |
| 5 | Mock-up | 4 | The kit's setting row and row note. |
| 6 | Areas | 5 | One row in its section. |
| 7 | Colour | 4 | Ink steps; the accent only on Add apps. |
| 8 | Type | 5 | Settings' sizes. |
| 9 | Actions | 5 | Add apps where it helps; none where nothing should change. |
| 10 | Serious | n/a | Nothing destructive. |
| 11 | Doors | 5 | Add apps opens Settings › Desktop apps › Add apps. |
| 12 | Words | 4 | Plain; "an open profile reads its own usage" is the one line a reader may need twice. |
| 13 | States | 5 | Both reasons, both themes; able and loading held by unit tests. |
| 14 | Consistency | 5 | The same row in Bot's setup walk. |
| 15 | Accessibility | 5 | axe clean; the reason is text beside the disabled switch. |
| 16 | Hand walk | 4 | Driven by the spec on fixture data. |
| 17 | System prompts | 5 | None. |
| 18 | Usability | 4 | AJ-E3876's (4) and (6), and the switch's own PAT-USE notes. |

Lowest: 4.
