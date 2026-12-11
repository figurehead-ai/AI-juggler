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
