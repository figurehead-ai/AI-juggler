# Evidence manifest: AJ-E3803 (disk rules: one downloaded model, approval for more, Settings total and Remove, free-disk margin)

Written 2026-11-28 on release/0.5.3 (Opus), from the tests in the tree. Built in eeaf3eebb (the
model store, the rules, the verified download); the Models screen is AJ-E3812's. Nothing was
downloaded: every test serves a stub file of the right size.

The run: `cargo test -p juggler-app --lib -- features::ai`, 2026-11-28 (Opus; every test below
passed). Vitest: `ui/src/screens/settings/ai/models-pane.test.tsx`, `models-bot-card.test.tsx`.

| Req | Proof (exact) | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|---|
| R1 | `features::ai::router_tests::apple_s_ready_card_comes_first_over_an_installed_download`, `the_order_picked_then_recommended_then_no_download_then_tier_then_running`; `models::recommend_tests::every_mac_in_the_matrix_gets_its_one_answer` (Apple first when on and passing) | Apple's model preferred; no download recommended where it serves | passed | PASS (test) | 2026-11-28 | Opus |
| R2 | `models::store_tests::one_model_is_the_default_and_each_further_one_needs_its_own_approval_each_time` | one downloaded model by default, shared by every job | passed | PASS (test) | 2026-11-28 | Opus |
| R3 the rule | `models::store_tests::a_decline_is_remembered_until_the_user_approves`; `models::download_tests::the_second_model_needs_an_approval_every_time`; vitest `models-pane.test.tsx` "one installed and in use: … a second model asks for approval every time", "Not now is remembered" | approval each time, the size and what it adds shown, a decline remembered | passed | PASS (test) | 2026-11-28 | Opus |
| R3 the card seen and its a11y gate | the approval card in both themes | checked by eye, a11y gate | not walked | walk batch (D-137) | | |
| R4 | `models::store_tests::the_free_disk_margin_is_the_size_plus_10_gb_to_the_byte`, `an_entry_s_own_free_disk_only_tightens_the_margin`; `models::download_tests::the_disk_margin_decides_a_start_at_the_boundary`; `models::transfer_tests::the_disk_margin_holds_at_the_boundary_and_the_low_disk_line_stops_it`, `a_disk_that_fills_up_while_it_runs_deletes_the_part`; `download_tests::a_refusal_maps_to_the_screen_s_answer`; vitest "not enough disk: the exact numbers, a way to fix it, Download held on every card" | not started, and stopped, one byte under size plus 10 GB; told why in plain words | passed | PASS (test) | 2026-11-28 | Opus |
| R5 | `models::store_tests::remove_deletes_the_file_and_its_copy_and_the_total_follows`, `the_total_comes_from_the_index_not_a_walk`; `router_tests::removing_the_system_model_mid_session_hides_only_what_it_alone_served`; vitest "withdrawn: kept with its note; Remove says what it frees and that it can't come back" | the total, each size, Remove; removal hides only the jobs it alone served | passed | PASS (test) | 2026-11-28 | Opus |
| R5 a real Remove on the real Mac | remove an installed model | the file gone, the disk back | nothing installed on the reference Mac | needs the maintainer's download yes | | |
| R6 | `models::store_tests::clear_cache_the_cache_switch_and_a_full_disk_never_remove_a_model` (`ai::models::store::local_cache` registered apart in `cache::register_defaults`) | Clear cache never removes a model | passed | PASS (test) | 2026-11-28 | Opus |
| R7 | `models::download_tests::no_request_reaches_the_network_before_the_click` | a stubbed network that fails any request before the click sees none | passed | PASS (test) | 2026-11-28 | Opus |
| Perf: Settings opens in under 150 ms | vitest `ui/src/screens/settings/ai/models-timing.test.tsx` (jsdom CPU time, 9d8ebebdb) | ≤ 150 ms from the cache | about 15 ms CPU | PASS (test) | 2026-11-28 | Opus |
| The Sonnet walk with a disk-limited fixture (refused, Remove, Clear cache) | a real Mac | verified by Opus | not walked | walk batch (D-137); Remove of a real file needs the maintainer's download yes | | |

Left, so the task stays IN-PROGRESS: the walk batch (the offer card, the Settings rows, the refusal
in both themes) and one real Remove, which needs the maintainer's yes to one download.
