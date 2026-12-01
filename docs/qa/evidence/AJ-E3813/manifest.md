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

## Real lab walk, 0.5.4 (2026-11-30, Sonnet; Opus to verify)

Build: Dev debug lab-bridge .app built here from release/0.5.4 at e0880bdfc (`scripts/build_dev_app.sh lab`; the About line reads "0.5.0 · Dev", the workspace version string). Lab: `lab_scenario.sh setup FL1` in a throwaway home under /tmp (generic fixtures), the Dev app driven by its pid through the guarded `lab_drive` (Mac was in use by the maintainer at first; the driver waited for 20 s of idle before it brought Dev forward). The one approved download: Qwen3 1.7B (`qwen3-1-7b-q8`, nightly.json: size_bytes 1834426016, sha256 061b54da...cb1a), through AI Juggler's own Download button, nothing else fetched. Captures (all opened by eye, no real names or home paths): `../../AJ-E3813/captures/walk054-models-*.jpg`.

| Req | Step (exact) | Threshold | Observed (exact words) | Verdict |
|---|---|---|---|---|
| R1 size shown, no byte before the click | opened Settings > AI > Models; read the Qwen3 1.7B card before any click | size on the button, nothing fetched before the click | button "Download Qwen3 1.7B · 1.8 GB", line "Not downloaded yet · 48 GB free on this Mac", "Downloads once; Bot's answers turn on when it's ready."; the ai-models folder did not exist until the click ([capture 1](captures/walk054-models-1-offer-qwen-before.jpg)) | PASS |
| R2 free-disk line | same card and header | free disk shown | header chip "48 GB free" (df 47 GiB free; margin needed 1.83 GB + 10 GB, met) | PASS (line shown); the refusal below the margin NOT WALKED (would need a nearly full disk: not filled on a shared Mac) |
| R3 verified hash | pressed the Download button, waited for the end | file verified against the pinned sha256 before use | installed file's sha256 equals the pinned one (by hand); .part renamed to hash-named .gguf only at the end | PASS |
| R5 progress and Cancel | read the card during the download | progress, size done, Cancel, how it's checked | "Downloading 0.2 GB of 1.8 GB · about 8 min left", a progress bar, "Cancel", "Checked before it's used. Pauses by itself in Low Power Mode or on a metered network; Cancel leaves nothing behind."; the other cards' Download buttons greyed meanwhile ([capture 2](captures/walk054-models-2-downloading-dark.jpg)). Cancel not pressed | PASS (display); Cancel NOT WALKED (it would have cost the one approved download) |
| Install | read the page after it ended | model installed, in use | Recommended card now "It's on this Mac already and fits it: nothing more to download.", chip "In use", "Automatic sends every job it passes here.", Installed "1.8 GB, Nov 30" (dark [3](captures/walk054-models-3-installed-top-dark.jpg), light [6](captures/walk054-models-6-installed-top-light.jpg)) | PASS |
| Visual, both themes | captures 1-10 | checked by eye | opened every one: layout clean, no clipping, no real names | PASS (the a11y gate NOT RUN) |
| Sandboxed helper (ps under sandbox-exec) | not looked at: no job could be switched on (see AJ-E3812 note) so the helper never started | | | NOT RUN |
| Approval card for a second model | proven by test, not pressed live | the card with the size and the extra-model words; Not now leaves nothing downloaded | UI `models-pane.test.tsx` "one installed and in use: … a second model asks for approval every time" ("You already have Qwen3 1.7B", "3.9 GB", "Stays on this Mac.", "Asked for every extra model.", focus on Not now) and "Not now is remembered" (no download starts, the card closes); Rust `models::download_tests::the_second_model_needs_an_approval_every_time` (NeedsApproval with size and total, nothing fetched, approval per model and again after a Remove) and `store_tests::one_model_is_the_default_and_each_further_one_needs_its_own_approval_each_time`. The live press was not run: Claude Code's auto mode classifier refused the walker's `lab_drive press "Download Granite 4.1 3B · 2.1 GB"` ("Destructive or Unwanted Actions"); not worked around, reported to the coordinator, who is telling the maintainer | PASS by test (2026-11-30, Opus) |

Download facts: clicked 11:44:08 UTC; the .part grew about 4 MB/s (0.2 GB at 11:44:50, "about 8 min left"); installed 11:51:47 UTC, so about 7 min 40 s. Installed file 1834426016 bytes (equals size_bytes). `shasum -a 256` of the installed .gguf by hand: 061b54daade076b5d3362dac252678d17da8c68f07560be70818cace6590cb1a, equal to the pinned sha256. The app's own hash check is what let the file be renamed from .part to the hash-named .gguf and write its .json record; the screen said "Checked before it's used" while it ran, and showed no verdict line of its own once installed. Free disk (df): 46848276 KB before, 45146656 KB after install, 46843240 KB after Remove.
