# Evidence manifest: AJ-E3870 (Bot's reports never rolled into the away digest)

Built 2026-12-11 on release/0.5.9 (Opus). Found by the maintainer on 0.5.8: Home › Bot reports showed
"While you were away · since yesterday 9:29 PM", "5 more updates." and five rows of "Something
changed."; the newest report card was the previous evening's. The coordinator read their Nightly's
`bot_reports` (read-only): the five rows were the five reports posted while away.

R1: PASS — `splitAway` keeps `bot_report` cards in the stream; the digest takes the rest.
`feed-away-reports.test.ts` › "keeps every report posted while away as a card, newest first, once
each": the maintainer's shape (last look 13 h ago, five reports, three session endings) gives six
report cards in order and a digest of the three endings only, without "more updates".

R2: PASS — on the Bot reports lens nothing is left to roll up, so no divider and no digest
("on the Bot reports lens, only reports"); `HomeFeed` no longer marks the last look from that lens.

R3: PASS — "a report reads as Bot's report, by its own first sentence" (line and story), and "every
feed kind has real words": 33 kinds, none told as "Something changed.".

R4: PASS — the tests above; UI lib tests 1171 passed; ui-lint OK; tsc clean.

R5: the gallery family `away-reports-gallery` (Bot reports lens and All, dark and light) — captured
with the baseline retake of this release; checked by eye there.

R6: the night-away walk is recorded in docs/RELEASING.md (Each release) as a gate from 0.5.9 on.

## 0.5.10 (usability review, 2026-12-14, release/0.5.10, Opus)

The digest's rows were ordered by importance, then newest, so the gallery's times read 4:13, 5:13,
3:13 AM. They are now grouped under the section-label pattern, oldest first in each.

| R | Verdict | Proof |
|---|---|---|
| R7 | PASS | `ui/src/lib/feed-away-reports.test.ts` › "the away digest groups its rows by importance, oldest first in each" (3): "Needs you" (level 2 or more) then "Also while you were away", times ascending in each; the top three keep their choice and are drawn grouped; one group has no heading. `ui/src/components/home-feed-rows.test.tsx` › R5: the drawn digest's rows read broke, a2, a1 under the two headings, and Show all lists broke, a4, a3, a2, a1. Gallery `_gallery/99-away-reports/all-1280-{dark,light}.png` re-shot and checked by eye (Needs you: 12:13 AM; Also: Yesterday 11:13 PM, 1:13 AM); the spec holds the group words. |
