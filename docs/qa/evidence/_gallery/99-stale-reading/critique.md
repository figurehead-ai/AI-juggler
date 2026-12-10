<!-- captures: 2d74c86dc7ef -->
# 99-stale-reading: an old reading never reads as current (0.5.7, D-181)

Design critique (D-57, AJ-E2814). First critique of this family, written at 0.5.7 from its captures.

## 0.5.7

Four screens, both themes, from the usage world: the Claude Max week was read from the Claude app a day ago at 71% used. Each screen comes in two states: with an estimate of the use since (100%), and with none.

**usage-estimate.** Usage's Runway card for Claude Max. The week ring is red at 0%. Its line reads "About 0% left now (estimated) · resets Tue 10:40 AM", then "in 4 days" and, in the quiet grey, "last reading 29% left, from the Claude app, 1 day ago". The estimate leads, so the number a person acts on is the current one. "About" and "(estimated)" say it isn't measured, and the reading it starts from stays one line down. The 5-hour ring shows a dash with "Not read since its reset" and "Last read 0% used, 26 h ago; it has reset since". It never shows the old window as if it were current. Codex Pro beside it, read 5 min ago, reads as before, so a fresh and an old reading are told apart by words, not colour alone.

**usage-no-estimate.** Same card with no estimate. The ring is the plain teal at 29%, and the line says "29% left 1 day ago" with "from the Claude app" under it. The age sits inside the number's own line, so it can't be read without it.

**home-estimate.** Home's Runway by account. Claude Max's row reads "About 0% left" in the headline weight, with a red bar. Under it, "Week resets Tue 10:40 AM · last reading 29% left, from the Claude app, 1 day ago" wraps to two lines in the row's grey. The other rows keep their one line.

**home-no-estimate.** The row reads "29% left" followed by "1 day ago" in the quiet grey, in the place Claude Pro's "13 h ago" uses. One pattern serves every reading that isn't fresh.

Nothing broken (checked both themes; axe 0 critical/serious on each).

## Weak

- usage-*: the card says the same age two ways, "1 day ago" on the week's line and "26 h ago" in "Limits read from the Claude app 26 h ago". One unit for both would read as one fact.
- home-estimate: the wrapped reading line makes Claude Max the one two-line row. That is right while it is the stale one, but the row is taller than its neighbours.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** Home with an estimated account: Home's right column is one "Your apps" card (D-192): each App's row carries its Account's runway (bar and "58% left · resets at 3:13 AM", or an "Out · resets 4:13 AM" chip), the separate "Runway by account" card is gone and the column is taller; the estimate reads "About 0% left (estimated)" inside each App's row.

Scores stand.
