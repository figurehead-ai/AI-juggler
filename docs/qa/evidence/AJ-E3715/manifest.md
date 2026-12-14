# Evidence manifest — AJ-E3715

Task: `docs/tasks/E37-home-activity-feed.md` AJ-E3715, a day of notices
never pushes the overnight reports off Home's first page: repeats fold on
the server, across the paging cursor (P1, 0.5.10). Found on the 0.5.9 NA1
lab (2026-12-13): after a day on the lab, All's first page (30) was about
ten "Over now: your Mac is under memory pressure" notices, crash pick-ups
and digests, and the 7 overnight Bot reports were all on page 2.
Status: **DONE** (2026-12-14, release/0.5.10).

The gate is NA1's shape (`docs/qa/scenarios/NA1-back-after-a-night-away.toml`):
`feed::folds_tests::na1_day` seeds a local day of the memory-pressure alert
over 9 times overnight and the swap alert once, 7 Bot reports two hours
apart (01:01–13:01), then a day of Dev on the lab: the alert over every 15
minutes (13:15–22:30, 38 more), keep alive starting the Work App again 9
times, and two crash pick-ups with their crashes. Without the server's
fold (`fold_of` forced to none) the gate fails as the lab did: page one is
30 notices and no report.

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `features/feed/folds.rs` (`Folding::tell`): a notice whose rollup is a day's (This Mac's `tm:<alert>:L<level>`, keep alive's `as:<app>:L<level>`) folds per local day into its newest, with `facts.times` (how many) and `facts.first_ms`; the notices read scans on past folded rows until it has a page of things (`page.rs` `Notices::read`), through `FeedRepo::notice_run` (one day of one kind, the read's own scope). Tests `a_report_is_on_page_one_of_all_after_a_day_of_notices` (47 alerts → one item, 47 times, at the newest, since 00:40; 9 keep-alive starts → one item; the whole day is one page of 14 things), `a_fold_is_one_local_day`. |
| R2 | PASS | The cursor carries the walk's `as_of` (the newest notice id of its first page, `page::cursor_of`/`start_of`); a fold counts no notice written after it, and a page leaves out a fold whose newest notice sat at or above its start. Tests `a_fold_straddling_a_page_is_told_once_and_nothing_is_skipped` (pages of 1, 2, 3, 5 and 7: the same items in the same order as one read, none twice, every repeat counted once), `a_new_notice_joining_a_fold_already_read_repeats_and_skips_nothing`, `a_new_notice_joining_a_fold_not_yet_read_skips_nothing`, `a_cursor_from_before_still_reads` (a 0.5.9 cursor reads on); the existing `a_cursor_never_repeats_or_skips_even_when_items_arrive_between_pages` passes unchanged. The window: a fold's key is its `coalesce`, so an older read of it is the same post, its newest (vitest `home-feed-fold.test.tsx`). |
| R3 | PASS | `fold_of` folds only below level 3 and only a day's rollup: `nothing_broken_folds`; in the gate the two crash pick-ups (level 3) and their crashes stand alone with no count, and every report is its own item with no count (`a_report_is_on_page_one_of_all_after_a_day_of_notices`). Reports are their own source, never a notice. |
| R4 | PASS | The gate above: every overnight report on page one of All after a day of notices. NA1's own check grew: the scenario's night now ends with a day's burst of the alert (40 in the last 45 minutes, after the night's reports), and `tests/qa_night_away.rs` asserts `reports_on_page_one` (every report since the last look on page one of All) and `one_card_per_alert` by the server's counts (every alert told over counted once, one item per alert a day). The walk sheet's next generation gains the step "All lens, without scrolling or Load more" from the scenario. Run on the lab (`scripts/qa/lab_scenario.sh setup NA1`, 2026-12-14, this branch, then torn down): "50 This Mac alerts over, 3 on Home: … memory pressure ×47, … memory pressure ×2 (the night's part before midnight), … swapping hard ×1" and "page one of All holds 6 of the 6 reports since the last look, among 23 items"; every other NA1 check of the replay passed with it. |
| UI | PASS | `HomeFeedCard.tsx`: a folded post says `foldedSentence` ("Over now: your Mac is under memory pressure (9 times)") and its time from the first to the newest; never a follow-up of itself. The away digest's list says the count too (`HomeFeedAway.tsx`). Vitest `home-feed-fold.test.tsx` 3/3; `feed-rollup.test.ts`, `feed-words.test.ts`, `home-feed*.test.tsx` pass. No gallery capture holds a repeated notice, so no baseline moves. |

Quality gates: `cargo nextest run -p juggler-app --lib feed::` 154/154;
vitest of the feed's files (11 files) 190/190; `tsc --noEmit`; static as in the
report.
