# Evidence manifest: AJ-E3802 (the router and the seam: jobs, engines, capabilities, hidden when no engine)

Written 2026-11-28 on release/0.5.3 (Opus), from the tests in the tree; the rewritten requirements
of 2026-11-28 (R2: the local engine is real, only the user's own server is a stub; R4: D-154).

The run: `cargo test -p juggler-app --lib -- features::ai features::watches features::notifications`,
on release/0.5.3 after 910b59b11, 2026-11-28 (an Opus run; every test below passed; two tests that
need the real Apple helper are `#[ignore]`d and run by hand). Vitest: `ui/src/lib/ai-availability.test.tsx`.

| Req | Proof (exact) | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|---|
| R1 | `features::ai::router_tests::needs_decide_which_cards_can_serve_a_job`, `the_matrix_is_the_recorded_one` (the whole table, `features/ai/fixtures/router-matrix.txt`), `every_row_keeps_the_rules`, `the_jobs_flags_are_declared_and_off_only` | jobs declare needs, engines capabilities; a new engine is one `AiEngine`, a new job one `JobSpec` | passed | PASS (test) | 2026-11-28 | Opus |
| R2 Apple's engine behind the Swift helper | `features::ai::engines::apple_tests::a_probe_reads_the_hello_and_a_job_gets_its_answer`, `turned_off_is_not_here_and_never_asked_to_write`, `a_missing_helper_says_so`, `three_crashes_in_an_hour_make_it_unhealthy` | ready only with Apple Intelligence on; unknown fails closed | passed | PASS (test) | 2026-11-28 | Opus |
| R2 the local engine for downloaded files | `features::ai::engines::local::tests::a_job_loads_the_model_once_then_generates_with_its_frame_shape_and_sampling`, `the_helper_starts_sandboxed_then_capped_and_in_its_folder`, `a_file_that_fails_its_hash_is_never_loaded`; `router_tests::the_local_engine_serves_its_installed_model_and_automatic_picks_it` (a fake helper) | runs only in its sandboxed helper; the router picks it like any engine | passed | PASS (test) | 2026-11-28 | Opus |
| R2 the user's own server, a stub | `router_tests::the_matrix_is_the_recorded_one` (engine sets with the stub: it serves nothing) | "not available" | passed | PASS (test) | 2026-11-28 | Opus |
| R2 Windows and Linux compile with the seams stubbed | CI `build-linux` and `build-windows` (`.github/workflows/ci.yml`) | builds | not run in this wave (no push) | at the release's CI run | | |
| R3 | `router_tests::a_job_with_no_engine_is_absent_from_the_query_answer`, `removing_the_system_model_mid_session_hides_only_what_it_alone_served`; `service_tests::apple_intelligence_turned_off_mid_session_hides_the_jobs_with_the_reason`, `a_remote_kill_and_a_narrowed_verdict_each_hide_a_job`; vitest `ai-availability.test.tsx` "is asked again when the backend says the answer changed, never on a timer" | one query; re-answers when an engine comes or goes | passed | PASS (test) | 2026-11-28 | Opus |
| R3 on the real Mac, Apple Intelligence on and off by hand | the available jobs change in the window | as the tests | not walked | walk batch (D-137) | | |
| R4 | `jobs.rs` (`FEED`, flag on, its verdict `not_yet` on Apple's model); `service_tests::on_a_mac_with_apple_intelligence_bot_waits_for_its_beta` ("D-154: the feed's summaries wait for their Beta") | the feed line declared on the router; its AI summary an opt-in Beta, off by default (AJ-E3831); A's excerpt the default | passed | PASS (test) | 2026-11-28 | Opus |
| R5 | `python3 scripts/tool_literal_lint.py` (AJ-E3802's engine and model names allowed only in `features/ai/engines/` and `features/ai/models/`) | no engine, tool or model name outside the engines | `tool-literal-lint: OK` | PASS (lint) | 2026-11-28 | Opus |
| Perf: no engine loaded until a job asks | `service_tests::nothing_is_started_before_a_query_asks` | nothing started before the first query | passed | PASS (test) | 2026-11-28 | Opus |
| Perf: idle CPU under 2 % | AJ-E805's idle measure | under 2 % | not measured here | walk batch (D-137) | | |
| Visual: the surfaces that show or hide a job, with an engine and without, both themes | captures | checked by eye | not captured | walk batch (D-137) | | |

Not in this task (its own note): the Swift helper in the signed .app, which the release workflow
builds as `externalBin` and checks with `scripts/build_apple_ai_helper.sh check`
(`.github/workflows/build-macos.yml`).

Left, so the task stays IN-PROGRESS: the real-Mac walk with Apple Intelligence on and off, idle
CPU and the visual checks (walk batch, D-137), and the Windows and Linux builds at the release's CI.
