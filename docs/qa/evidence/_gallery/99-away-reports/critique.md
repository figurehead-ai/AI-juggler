<!-- captures: ce3a6d70b3a3 -->
<!-- captures: pending -->
# 99-away-reports: Home after a night away, with Bot's reports

Design critique (D-57, Opus, 2026-12-14) of All's "While you were away" digest after AJ-E3870's 0.5.10 change: the rows grouped by importance, "Needs you" over "Also while you were away", oldest first in each. Against the home-feed mock-up (`AIJuggler-design-refs/home-feed`) and the design system's group label (`.section-label`). Captured by `ui/tests/visual/away-reports-gallery.spec.ts`, both themes at 1280×900, generic fixture names only.

## Checklist

| Check | Finding |
|---|---|
| Grid | The digest card keeps its one column: count line, groups, then Show all and Mark all seen. Times right-aligned on one edge in both groups. |
| Hierarchy | The divider label, then the count sentence in ink, the group labels in the section-label small caps, the rows in ink-2, the times muted. |
| Spacing | 4 px between rows, a little more above each group label; the two groups read as two blocks without a rule. |
| Icons | None added. |
| Shared controls | `.section-label`, the feed's own row and time; no new control. |
| Plain words | "Needs you" (the rail's and the filter's word), "Also while you were away" (the divider's own words). |
| Type sizes | Group label 12 px capitals, rows 13 px, times 12 px: as before. |
| Both themes | Checked by eye; the labels in the section-label ink, AA on the card in both. |
| 1280 | No wrap; the times stay on their rows. |

## Good

- Every run of times now reads in order (Needs you: 12:13 AM; Also: Yesterday 11:13 PM, then 1:13 AM): the order no longer looks like a bug, and importance is said, not implied.
- One group alone gets no heading, so a quiet night reads as before.

## Weak

- With three rows the two headings take two lines of a small card. Kept: the order is the point, and Show all keeps the same grouping.

## Scores

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 5 | Catch up after being away: what needs you first. |
| 2 | Prominence | 4 | Quiet card under the divider; the reports stay their own posts. |
| 3 | Default | 5 | Three rows, the most important; Show all for the rest. |
| 4 | Mode | 5 | Calm. |
| 5 | Mock-up | 4 | The home-feed digest, with the kit's group labels. |
| 6 | Areas | 5 | Divider, digest, the stream. |
| 7 | Colour | 4 | Ink steps only; no status colour on a digest row. |
| 8 | Type | 5 | Three sizes, as the feed. |
| 9 | Actions | 5 | Each row opens its record; Show all; Mark all seen. |
| 10 | Serious | n/a | Nothing destructive. |
| 11 | Doors | 5 | Each row to its record. |
| 12 | Words | 5 | The app's own words. |
| 13 | States | 4 | Two groups shown; one group (no heading) is held by the unit tests, not captured. |
| 14 | Consistency | 5 | Section labels as the rail's. |
| 15 | Accessibility | 4 | Each group a list named by its label; the label itself hidden from readers so it isn't said twice. |
| 16 | Hand walk | 4 | Driven by the spec on fixture data. |
| 17 | System prompts | 5 | None. |
| 18 | Usability | 4 | AJ-E3870's six answers, (6) updated for the grouping. |

Lowest: 4.
