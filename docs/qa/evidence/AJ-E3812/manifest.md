# Evidence manifest: AJ-E3812 (Settings › AI › Models: Bot's AI, Recommended, Other tested models, Installed, Each job uses)

Rows by requirement written 2026-11-28 on release/0.5.3 (Opus), on the rewritten requirements
(AJ-E3826's Bot's AI card first; one pick for Bot). The two pre-push walks of 2026-11-20 follow
unchanged under "Earlier walks". Nothing was downloaded.

The run: `cargo test -p juggler-app --lib -- features::ai`, 2026-11-28 (Opus; every Rust test below
passed); vitest `ui/src/screens/settings/ai/` (models-pane, models-bot-card, models-loading,
models-timing), 2026-11-28.

| Req | Proof (exact) | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|---|
| R1 | vitest `models-bot-card.test.tsx` "opens the page once a model is in use: the choice in the accent's soft fill, running…", "failed: why and the fix in one line…"; `models-pane.test.tsx` "none installed: …" (the groups in order) | Bot's AI first, then Recommended, Other tested models, Installed, Each job uses, in D-126's rich mode | passed | PASS (test) | 2026-11-28 | Opus |
| R2 | vitest `models-bot-card.test.tsx` "nothing in use: Recommended leads with its one primary, no Bot's AI card"; `models-pane.test.tsx` "a download recommended where Apple's AI can't run: Download names it, its size and what it needs", "Use it turns on the Beta jobs the model passed"; the first walk, Use it on Apple's model ([models-2-use-apple.jpg](captures/models-2-use-apple.jpg)) | only while no model is set up; one model, its reason, one click; never a bare Download | passed; walked 2026-11-20 | PASS (test) | 2026-11-28 | Opus |
| R3 the cards | `models::catalog_tests::a_model_this_mac_cant_run_is_never_shown_but_short_disk_is`; vitest `models-pane.test.tsx` "none installed: … four tested models", "fix 2: each card's memory is the list's own minimum…" | 3 to 5 cards with size, memory, speed, verdicts, licence; what this Mac can't run hidden (D-127) | passed | PASS (test) | 2026-11-28 | Opus |
| R3 on the published list | the nightly config is published (serial 3, 2026-11-28; F-01 was the unpublished file): Other tested models read on a nightly build | the list's cards on the real Mac | not walked | walk batch (D-137) | | |
| R4 | `models::store_tests::remove_deletes_the_file_and_its_copy_and_the_total_follows`, `the_total_comes_from_the_index_not_a_walk`; vitest `models-pane.test.tsx` "a job's picker: Automatic first, then only installed models that passed it…", `models-bot-card.test.tsx` "several models: Automatic first, the pick chosen, and choosing another writes the chat job's pick" | disk use, Remove, the total, per job Automatic by default; Bot's pick only in its card | passed | PASS (test) | 2026-11-28 | Opus |
| R4 a per-job override to a downloaded model, by hand | needs an installed model | | not walked | needs the maintainer's download yes | | |
| R5 | `models::catalog_tests::an_installed_model_the_list_dropped_still_shows_and_offline_shows_only_apple`; `models::tests::withdrawn_models_stay_usable_with_a_note`; `router_tests::removing_the_system_model_mid_session_hides_only_what_it_alone_served`; vitest "withdrawn: kept with its note; Remove says what it frees…" | a withdrawn model stays with its note, usable; Remove hides only what it alone served | passed | PASS (test) | 2026-11-28 | Opus |
| R6 | `python3 scripts/plain_words_lint.py`; vitest `models-loading.test.tsx` (loading, error with Retry), `models-pane.test.tsx` "paints the last answer at once when opened again" | words from the words file; lazy; cached at once | `plain-words-lint: OK`; passed | PASS (test) | 2026-11-28 | Opus |
| Perf: opens in under 150 ms from the cache | vitest `models-timing.test.tsx` (jsdom CPU time, as `home-timing.test.tsx`; 9d8ebebdb) | ≤ 150 ms | about 15 ms CPU, best of three | PASS (test) | 2026-11-28 | Opus |
| Gates: the a11y gate, the design-quality review, stamped captures in both themes at three widths | the gallery (`models-gallery.spec.ts`) and the walk | checked by eye | not run in this wave | walk batch (D-137) | | |
| The Sonnet walk (open, recommend, remove, per-job override) | a real Mac | verified by Opus | open and recommend walked 2026-11-20; remove and override need an installed model | walk batch (D-137); needs the maintainer's download yes for Remove and override | | |

Left, so the task stays IN-PROGRESS: the walk batch (R3 on the published nightly list, the gates
and captures) and one approved download for Remove and the per-job override.

## Earlier walks

### The first pre-push walk (2026-11-20)

Settings > AI > Models.

Build: Dev release .app from release/0.5 at 75a5aaca6, lab K2 (generic fixtures: 5 Apps, 1000 ended sessions), Sonnet walk through lab_drive (guarded accessibility driver). Walk cut short: the Mac was in use by the maintainer (Aside frontmost, BetterStage covering the lower window), and the driver correctly refused to type or click. Rows say what was and was not walked. Opus verifies. Whole list: ../0.5-prepush-walk.md.

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| R1-R2 Recommended for this Mac | opened Settings > AI > Models | one pick with reason | Apple's on-device model: Apple Intelligence On, memory 96 GB needs 8 GB, no download; clear, calm, rich design | WORKS / clear / layout good | captures/models-1.jpg |
| R3 Other tested models | read the group | 3-5 cards | "Can't read the list of tested models": the list never loads (finding F-01: config.figurehead.ai/v1/<channel>.json answers 404 on every channel) | BLOCKER for the model check | captures/models-1.jpg |
| R4 Installed, per-job pick | pressed Use it | Beta on for turn reviews and Bot answers on Apple's model | Both switches on, rows say "On · Beta with Apple's on-device model", Apple row "used by Turn reviews and Bot answers"; per-job pickers read Automatic | WORKS | captures/models-2-use-apple.jpg |
| "3 not yet" fold | pressed it | lists feed, digest, watches with reasons | Opens; plain words | WORKS | captures/models-2-use-apple.jpg |
| Per-job override to a downloaded model | needs a downloaded model | | no model could be installed | NOT WALKED | |
| Low-disk messaging | skipped on purpose (do not fill the disk) | | 136 GB free on this Mac | SKIPPED | |

## Second walk (2026-11-20, Sonnet; Opus to verify)

Build: Dev **debug lab-bridge** .app of release/0.5 at 9d15cc578 (`scripts/build_dev_app.sh lab`), run from `~/Library/Caches/aij-walk-05/` (copied out of /tmp: from /tmp the Apple helper's sandbox extension is refused, so no Apple model shows and Bot/Models read as "no model"; walk-kit note W-02). Lab K2 (`lab_scenario.sh setup K2`, generic fixtures), driven by `lab_drive` by pid, never the pointer. Whole list: ../0.5-prepush-walk.md, "Second walk".

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| F-02 Turn reviews | Models with Apple's model, Use it; Jobs | "Not yet"; no card lists "Turn reviews · Beta" | the Apple card lists only "Bot answers · Beta" and "4 not yet"; Each job uses shows Turn reviews "Not yet", with no switch | FIXED, confirmed | captures/w2-1-models-apple-f02.jpg, captures/w2-2-jobs-turn-reviews-not-yet.jpg |
| Apple's model absent when the app runs from /tmp | first launch from /tmp/aij-lab-dev | the card as in the first walk | "Nothing to recommend", no Installed row: dev.log said the sandbox extension was refused; copied to ~/Library/Caches it is offered (walk kit W-02, not an app bug) | NOTE | |

## Real lab walk, 0.5.4 (2026-11-30, Sonnet; Opus to verify)

Build: Dev debug lab-bridge .app built here from release/0.5.4 at e0880bdfc (`scripts/build_dev_app.sh lab`; the About line reads "0.5.0 · Dev", the workspace version string). Lab: `lab_scenario.sh setup FL1` in a throwaway home under /tmp (generic fixtures), the Dev app driven by its pid through the guarded `lab_drive` (Mac was in use by the maintainer at first; the driver waited for 20 s of idle before it brought Dev forward). The one approved download: Qwen3 1.7B (`qwen3-1-7b-q8`, nightly.json: size_bytes 1834426016, sha256 061b54da...cb1a), through AI Juggler's own Download button, nothing else fetched. Captures (all opened by eye, no real names or home paths): `../../AJ-E3813/captures/walk054-models-*.jpg`.

| Req | Step (exact) | Threshold | Observed (exact words) | Verdict |
|---|---|---|---|---|
| R3 on the published nightly list | opened Models before any download | the list's cards on the real Mac | four cards read: Qwen3 1.7B (1.8 GB, 8 GB, Quick), Granite 4.1 3B (2.1 GB), Nemotron 3 Nano 4B (2.8 GB), Gemma 4 E2B (3.3 GB, 16 GB); each with licence link, "Tested" notes, "Stays on this Mac" (capture 1) | PASS |
| R4 Remove | see AJ-E3803: Keep it, then Remove, file gone | | as AJ-E3803 | PASS |
| R1 order | read the page top to bottom | Recommended, Other tested models, Installed, Each job uses | that order on screen (4, 5) | PASS |
| R4 per-job override to a downloaded model | looked for a job picker with the model installed | an Automatic picker per job | NO PICKER AND NO SWITCH shown: with Qwen3 installed every job row reads "Turn reviews: Off · Its state couldn't be read", "Bot's AI: Off · Its state couldn't be read", "AI summaries in the feed: Off · Its state couldn't be read", "Digest: Off · Its state couldn't be read", "Watches: Off · Uses Bot's AI: turn it on above"; only "Attention hints: On · Built from the facts, so it needs no model". Same wording while Apple's card read "Not checked yet" (the lab never pressed "Check this Mac", which may bring a macOS prompt, so not pressed). Meanwhile the Recommended card says "In use · Automatic sends every job it passes here." and the Installed row says "used by nothing now" | PENDING: re-walk with the helper set up. Opus: the cause was the unset helper (AJ-E1547's gate: no engine is asked until the check), not an unreadable state; the words and the Recommended card's "In use" fixed as 0.5.4 H42 (9d50d55c8), the card's sub-line during the download as H43 (28bd934a8). The picker stays hidden until the check (H42's decision), so the override can only be walked after it. Re-walk steps, same lab and build with H42: (1) with Qwen3 1.7B installed, open Settings › AI › Models and read each job row: "Waiting · Starts once AI Juggler checks this Mac: click Check this Mac above", and the Recommended card "Downloaded and ready…" with Check this Mac, no "In use"; (2) press H22's announced check: Home's one-time card "Use this Mac's built-in AI" › Turn on (or Check this Mac on the Recommended card; both prime Bot's helper and check), answering the macOS prompt only if it is the lab's own; (3) back in Models, each job row reads On (or a real reason) and the routed jobs other than Bot's show a picker reading Automatic; (4) set Digest's picker to Qwen3 1.7B: its row reads "On · your pick: Qwen3 1.7B" and the Installed row names Digest; (5) set it back to Automatic |
| Gates (captures in both themes) | captures 1-10 | checked by eye | both themes opened and checked; a11y gate NOT RUN, widths other than the window's one NOT TAKEN | PARTIAL |
| Odd wording | during the download the card still read "Not downloaded yet · 47.9 GB free on this Mac" beside "Downloading 0.2 GB of 1.8 GB" | consistent state | both lines at once (capture 2) | NOTE (minor); fixed as 0.5.4 H43 (28bd934a8): the line reads "Downloading · … free on this Mac" while it downloads (vitest), to confirm on the re-walk |
