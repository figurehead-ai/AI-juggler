# Evidence manifest: AJ-E3814 (the watch model: a typed rule over the event stream, evaluated deterministically)

Written 2026-11-28 on release/0.5.3 (Opus), from the tests already in the tree. Built in aa4323821
and dd7385a0a; the watches code last changed in 7127c21df (2026-11-27).

The run: `cargo test -p juggler-app --lib features::watches`, 114 passed on HEAD, 2026-11-28 (an
Opus run). Every test named below is in that run: `crates/juggler-app/src/features/watches/tests.rs`,
`tests/store_tests.rs` and `tests/durable_tests.rs`, and the UI test in
`ui/src/components/watches/watches.test.tsx` (vitest).

| Req | Proof (exact) | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|---|
| R1 | `watches::tests::every_shipped_condition_is_tested`, `watches::tests::a_watch_outside_the_closed_set_or_its_bounds_is_refused` | every condition of the closed set has a case; a watch outside the set or its bounds is refused | passed | PASS (test) | 2026-11-28 | Opus |
| R2 | `watches::tests::the_replay_gives_the_same_fires_every_time`, `watches::tests::a_condition_added_by_registering_a_rule_needs_no_engine_change`, `watches::tests::the_engine_names_no_condition`, `watches::tests::durable_tests::a_deadline_armed_before_a_restart_fires_once_at_its_time_after_it` | the same events give the same fires twice; a new condition needs no engine change; a timed condition runs on the one scheduler and survives a restart (D-151) | passed | PASS (test) | 2026-11-28 | Opus |
| R3 | `watches::tests::a_removed_target_ends_its_watch_with_a_reason`; vitest `watches.test.tsx` "New watch: the picker orders Open now, then Recent, then All with counts" | suggested targets first, then all; a removed target ends its watch with a plain reason | passed | PASS (test) | 2026-11-28 | Opus |
| R4 | `watches::tests::until_ends_at_its_time_at_once`, `watches::tests::until_it_ends_ends_when_every_session_has`, `watches::tests::once_ends_at_its_first_fire` | expiry honoured at once; an "until it finishes" watch ends after alerting | passed | PASS (test) | 2026-11-28 | Opus |
| R5 | `watches::tests::store_tests::at_most_fifty_watches_are_active`, `watches::tests::store_tests::the_list_is_paged`, `watches::tests::store_tests::no_evaluator_path_writes_a_watch`; the id check in `a_watch_outside_the_closed_set_or_its_bounds_is_refused` (`WatchError::BadId`) | stored locally, bounded at 50 active, paged, addressed by its id; nothing but the store's commands writes one | passed | PASS (test) | 2026-11-28 | Opus |
| R6 | `watches::tests::a_watch_outside_the_closed_set_or_its_bounds_is_refused`, `watches::tests::store_tests::the_store_refuses_what_the_model_refuses` | a condition outside the closed set is refused before any watch exists; the evaluator never sees it | passed | PASS (test) | 2026-11-28 | Opus |
| Perf: evaluation | `watches::tests::fifty_watches_hear_an_event_in_under_a_millisecond` | under 1 ms per event with 50 watches (a debug build) | passed | PASS (test) | 2026-11-28 | Opus |
| Perf: idle CPU with 50 watches | not run | under 2 % | not measured yet | walk batch (D-137) | | |
| Sonnet lab walk (finish, stuck, expiry) | not run | generic agents in a lab, verified by Opus | not walked yet | walk batch (D-137) | | |

R6's refusal at the draft lives in AJ-E3830's fail-closed code (`watches/fail_closed.rs`,
`watches/draft.rs`); the rows above prove the model and the store refuse the same things.

Left, in the walk batch (D-137), so the task stays IN-PROGRESS: idle CPU with 50 watches, and the
Sonnet lab walk (finish, stuck, expiry) verified by Opus.
