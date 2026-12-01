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

## Real lab walk, 0.5.4 (2026-11-30, Sonnet; Opus to verify)

Build: Dev debug lab-bridge .app built here from release/0.5.4 at e0880bdfc (`scripts/build_dev_app.sh lab`; the About line reads "0.5.0 · Dev", the workspace version string). Lab: `lab_scenario.sh setup FL1` in a throwaway home under /tmp (generic fixtures), the Dev app driven by its pid through the guarded `lab_drive` (Mac was in use by the maintainer at first; the driver waited for 20 s of idle before it brought Dev forward). The one approved download: Qwen3 1.7B (`qwen3-1-7b-q8`, nightly.json: size_bytes 1834426016, sha256 061b54da...cb1a), through AI Juggler's own Download button, nothing else fetched. Captures (all opened by eye, no real names or home paths): `../../AJ-E3813/captures/walk054-models-*.jpg`.

| Req | Step (exact) | Threshold | Observed (exact words) | Verdict |
|---|---|---|---|---|
| R5 Settings total and size | read Installed after the download | total and each size, Remove per model | "Installed 1 downloaded", "AI models use 1.8 GB on this Mac", "45.2 GB free", row "Qwen3 1.7B · Downloaded Nov 30 · used by nothing now · 1.8 GB" with a Remove button, "One downloaded model covers every job it passes. Clear cache never removes it." (dark [4](../AJ-E3813/captures/walk054-models-4-installed-rows-dark.jpg), light [5](../AJ-E3813/captures/walk054-models-5-installed-rows-light.jpg)) | PASS |
| R5 Remove asks first | pressed Remove | says what it frees and that it can be undone | "Remove Qwen3 1.7B? Frees 1.8 GB. Jobs only it could do go back to their plain version. You can download it again from Other tested models." with "Keep it" and "Remove · 1.8 GB" ([7](../AJ-E3813/captures/walk054-models-7-remove-confirm-light.jpg)) | PASS |
| R5 Keep it | pressed Keep it | nothing removed | the .gguf and .json still in ai-models; the row still read "Downloaded Nov 30 · used by nothing now" | PASS |
| R5 a real Remove on the real Mac | pressed Remove, then "Remove · 1.8 GB" at 11:55:50 UTC | file gone, disk back | ai-models folder listing empty at once ("total 0"); Installed "Nothing downloaded yet", "AI models use 0 GB", "47 GB free", "No models yet. Every job keeps its plain version until you download one."; df 45146656 KB to 46843240 KB (within 5 MB of the 46848276 KB before the download); Qwen offer back with "Download Qwen3 1.7B · 1.8 GB" (dark [8](../AJ-E3813/captures/walk054-models-8-after-remove-installed-empty-dark.jpg), light [9](../AJ-E3813/captures/walk054-models-9-after-remove-offer-light.jpg), dark [10](../AJ-E3813/captures/walk054-models-10-after-remove-offer-dark.jpg)) | PASS |
| R3 the approval card seen, both themes | needs a second model's Download pressed | | not pressed (blocked, a second model is a second download beyond the one approved) | PENDING (needs the maintainer's yes) |
| R4 refusal below size plus 10 GB | needs a nearly full disk | | not walked: no disk-limited fixture, the shared Mac's disk was not filled | PENDING (needs a disk-limited volume) |
| Clear cache leaves the model | not pressed | | the page says "Clear cache never removes it."; button not pressed | NOT WALKED |
| Offer card seen, both themes | read the Qwen card before the download | size, what it adds, stays on the Mac | card text "A small AI from the Qwen team, 1.8 GB, runs only on this Mac", "Private: nothing you ask leaves this Mac", "Remove it any time" (dark 1, light 9, dark 10) | PASS (the a11y gate NOT RUN) |
