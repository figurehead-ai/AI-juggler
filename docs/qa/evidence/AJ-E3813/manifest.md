# Evidence manifest: AJ-E3813 (downloads: one click, the size shown, a free-disk check, a verified hash, approval for each extra model)

Rows by requirement written 2026-11-28 on release/0.5.3 (Opus). Built in eeaf3eebb, 860df2f13 and
69fb1df26. **Nothing was downloaded:** the tests run the real transfer against a local stub server
serving stub files of the right size (`models/transfer_tests.rs`'s bench, `models/download_tests.rs`);
that is the stub-sized fixture walk, in code. The pre-push walk of 2026-11-20 follows under
"Earlier walks".

The run: `cargo test -p juggler-app --lib -- features::ai`, 2026-11-28 (Opus; every test below
passed). Vitest: `ui/src/screens/settings/ai/models-pane.test.tsx`, `models-bot-card.test.tsx`.

| Req | Proof (exact) | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|---|
| R1 | `models::download_tests::no_request_reaches_the_network_before_the_click`; vitest `models-pane.test.tsx` "a download recommended where Apple's AI can't run: Download names it, its size and what it needs" | no byte before the click; the size on or beside the button | passed | PASS (test) | 2026-11-28 | Opus |
| R2 | `models::download_tests::the_disk_margin_decides_a_start_at_the_boundary`; `models::transfer_tests::the_disk_margin_holds_at_the_boundary_and_the_low_disk_line_stops_it`, `a_disk_that_fills_up_while_it_runs_deletes_the_part`; `download_tests::a_refusal_maps_to_the_screen_s_answer`; vitest "not enough disk: the exact numbers, a way to fix it, Download held on every card" | not started, and stopped, one byte under size plus 10 GB; told why in plain words | passed | PASS (test) | 2026-11-28 | Opus |
| R3 | `models::transfer_tests::a_file_arrives_verified_through_a_listed_redirect_and_is_named_by_its_hash`, `a_hash_mismatch_deletes_the_file_and_says_so`, `a_host_off_the_list_is_never_asked`, `a_redirect_off_the_list_ends_it_unfollowed`, `a_dropped_connection_resumes_from_the_pinned_url_with_a_range`, `a_size_that_differs_in_the_header_stops_it_before_a_byte`; `engines::local::tests::a_file_that_fails_its_hash_is_never_loaded` | pinned URL on the allow-list, resumable, SHA-256 checked before use, deleted and told on a mismatch, never loaded | passed | PASS (test) | 2026-11-28 | Opus |
| R4 | `models::download_tests::the_second_model_needs_an_approval_every_time`; `models::store_tests::one_model_is_the_default_and_each_further_one_needs_its_own_approval_each_time`, `a_decline_is_remembered_until_the_user_approves`; vitest "one installed and in use: … a second model asks for approval every time", "Not now is remembered", `models-bot-card.test.tsx` "the second-model approval names only the jobs this version has" | approval each time with the size and the new total; a decline remembered; the total always shown | passed | PASS (test) | 2026-11-28 | Opus |
| R4 the approval card's a11y gate | the a11y gallery | no violation | not run in this wave | walk batch (D-137) | | |
| R5 | `models::transfer_tests::a_pause_waits_without_spinning_then_goes_on_by_itself` (Low Power Mode: no request, at most ~14 waits in 500 ms, then on by itself), `a_metered_link_pauses_it_too`, `cancel_stops_it_and_leaves_no_partial_file`, `the_rate_cap_holds_only_while_the_mac_is_busy`; `models::download_tests::cancel_leaves_no_partial_file_and_frees_the_slot_at_once`, `a_failed_download_says_why_and_leaves_nothing`; vitest "downloading: progress, the size done, Cancel, how it's checked" | pauses on battery saver, a metered link or low disk; progress; Cancel; no partial file | passed | PASS (test) | 2026-11-28 | Opus |
| R6 | `models::store_tests::clear_cache_the_cache_switch_and_a_full_disk_never_remove_a_model` | in the registered cache, apart from Clear cache | passed | PASS (test) | 2026-11-28 | Opus |
| Perf: lowest-priority I/O; idle under 2 % while paused | `download.rs` sets the thread's lowest priority and background I/O; the pause waits on its bell (the R5 test counts the waits) | no busy loop | at most ~14 waits in 500 ms | PASS (test) for the wait; CPU on the real Mac: needs the maintainer's download yes | 2026-11-28 | Opus |
| A real download walked: progress, hash check, install, the sandboxed helper, Remove | a real model from the published nightly list | verified by Opus | not run: no download in this wave | needs the maintainer's download yes | | |
| Visual: the button with its size, progress, the refusal, the approval card, both themes | captures | checked by eye | not captured | walk batch (D-137) | | |

Left, so the task stays IN-PROGRESS: one real download, which needs the maintainer's yes in chat
(the nightly list is published now, serial 3), and the walk batch's captures and a11y gate.

## Earlier walks

### The first pre-push walk (2026-11-20)

Model download (Qwen3-1.7B, the maintainer's one approved download).

Build: Dev release .app from release/0.5 at 75a5aaca6, lab K2 (generic fixtures: 5 Apps, 1000 ended sessions), Sonnet walk through lab_drive (guarded accessibility driver). Walk cut short: the Mac was in use by the maintainer (Aside frontmost, BetterStage covering the lower window), and the driver correctly refused to type or click. Rows say what was and was not walked. Opus verifies. Whole list: ../0.5-prepush-walk.md.

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| Download, progress, hash check, install | the card is not offered | | No Download button exists: the tested-model list is unread (F-01). No bytes were fetched; no download attempted | NOT RUN (blocked) | |
| Helper sandboxed (ps under sandbox-exec, hello says sandboxed) | needs a running local helper | | not started: no downloaded model | NOT RUN | |
| Remove, file gone, disk back | nothing installed | | Models screen: "Installed: nothing downloaded yet", 0 GB; lab folder has no .gguf; free disk 136 GB before and after | NOT RUN (nothing to remove) | |
