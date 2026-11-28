# Evidence manifest: AJ-E2329

**Task:** `docs/tasks/E23-session-runtime.md`, AJ-E2329: A move to another account turns off the moved conversation's Artifact comment replies, and says what stays behind.

**Branch:** `release/0.5.3`. Real profiles were read only, by structure (key names, types, counts; no conversation text). The lab used the sanctioned `aij-test` profile and a scratch profile, and was undone and torn down.

## What changed

- The move engine has a step that adds one bookkeeping line after a moved history's last byte (`MoveStep::AppendLine`), checked before and after the apps run and undone byte for byte.
- The Claude planner reads a history's comment-watch lines the way Claude Code merges them (`claude_move/monitors.rs`). Between two accounts (or an unknown one) each moved history that still watches a page gets a line with none watched; between two profiles of one account nothing is added and the record keeps `publishedArtifacts`.
- The move screen's "Stays" row says how many Artifacts stay with the old account and that their comments are no longer answered automatically, with a link to the guide's new section ("Artifacts stay with their account").
- `known_formats.json` names the line (`comment_watch_line`, Claude Code 2.1.325 and 2.1.330); `claude_compat_check.py` checks it.

## Requirements

| Requirement | Verdict | Proof | Commit | Date |
|---|---|---|---|---|
| R1 research: `artifacts.json`, where watches live, another account, where the notices come from | PASS | `docs/research/claude-move-switch.md` § Published Artifacts and their comment replies (4 answers, structure only) | 53850ae9d (code), this commit (write-up) | 2026-11-28 |
| R2 another account: one line, nothing watched, stopped pages kept; one account: nothing added | PASS | `claude_move_matrix::e2329_watched_artifacts_are_turned_off_on_another_account`, `e2329_an_unknown_target_account_counts_as_another`, `e2329_one_account_keeps_its_watches_and_published_list`; `claude_move::monitors::tests` (7) | 53850ae9d | 2026-11-28 |
| R3 one account: history carried as it is, `publishedArtifacts` kept | PASS | `claude_move_matrix::e2329_one_account_keeps_its_watches_and_published_list` | 53850ae9d | 2026-11-28 |
| R4 a step the engine checks and undoes | PASS | `moving::tests::a_line_added_to_a_moved_history_is_checked_and_undone_byte_for_byte`, `a_moved_history_without_the_moves_line_fails_the_check_after`, `an_interrupted_line_add_is_read_back_from_the_disk`, `a_line_is_never_added_after_a_cut_short_last_line`; matrix e2329 Undo (both histories byte for byte) | 53850ae9d | 2026-11-28 |
| R5 the preview says it; nothing when nothing stays | PASS | `handover::moving::tests::what_stays_with_the_old_account_is_said_plainly`; `switch-move.test.tsx` "AJ-E2329: says what stays with the old account, with a link to the guide, and nothing when nothing does" (no internal words on screen; the link opens `switching#artifacts-stay-with-their-account`) | 53850ae9d | 2026-11-28 |
| R6 compat manifest and check | PASS | `known_formats.json` `comment_watch_line`; `claude_compat_check.py --selftest`: ok (a new format, entry key and state drift by exact key; no page id or title printed); `monitors::tests::an_unknown_format_adds_no_line` | 53850ae9d | 2026-11-28 |
| R7 tests | PASS | engine `--lib moving` 34 passed; `--test claude_move_matrix` 32 passed; `-p juggler-adapters --tests` 0 failed; `-p juggler-app --lib handover::moving` 145 passed; `--test moved_limit_hits` 4 passed; vitest switch-move, switch-move-stops, move-prompts 36 passed, plain-words/switch-notes/switch-flow 111 passed | 53850ae9d | 2026-11-28 |
| R8 lab: the real planner and engine into `aij-test` | PASS | Two lab conversations, each with 3 watched lab pages, moved into `aij-test` by `move_live` (57 of 57 cold checks each): from a scratch account folder named as aij-test's (what 0.5.2 left between two accounts), the history arrived with its line still 3 × armed and no step added; from another account, the plan had one AppendLine and the history's last watch line had no page watched. Both undone (`undone`), aij-test's records and histories then the same as before the lab (by name, size and time), except the app's own `archived-sessions.idx`, which it makes again from the records | 53850ae9d | 2026-11-28 |
| R8 lab: the notices in the app, 3 before, none after | PENDING | The Code tab starts a conversation's Claude Code only when a message is sent, so the notices need one message sent in each lab conversation in aij-test's window and the notices read there. Not done here: no screen tools in this session, and a walker's keystrokes must pass the guard. No sign-in and no real Artifact publish is needed. Recipe below | | |
| R9 the ownership check finds a conversation an older move took to another account that still watches what it watched then | PASS | `claude_move_matrix::e2329_an_older_moves_watches_are_found_and_stopped` (a 0.5.2-style move recorded by the engine: found with 2 pages; a page first watched on the new account and a fork's copied line left alone; one account on both sides: nothing); `monitors::tests::only_what_it_watched_when_it_moved_is_stopped`, `a_history_already_turned_off_has_nothing_left`; `repair::tests::an_older_moves_watched_artifacts_are_found_repaired_and_undone` (over the app's own move records) | (R9/R10 commit) | 2026-11-28 |
| R10 Repair: the same one line, by the same planner and engine step, on the repair's path; nothing before the confirm; Undo byte for byte; an unknown format adds nothing and says so | PASS | `repair::tests::an_older_moves_watched_artifacts_are_found_repaired_and_undone` (quits only the holding App by its process and starts it again; exactly the old account's 2 pages stopped, the new account's kept; the check then empty; Moves lists it as a repair; its Undo restores the history byte for byte, and it is found again); `an_unknown_watch_format_is_said_and_never_changed`; engine `a_line_added_in_place_is_checked_and_undone_byte_for_byte`; UI `moving-section.test.tsx` (the row's words, the Stays sentence and guide link, no internal words, Cancel changes nothing, Repair only on the confirm; unknown: said, no Repair) | (R9/R10 commit) | 2026-11-28 |
| R10 lab on aij-test (real planner and engine) | PASS | `move_live` on aij-test, from a scratch profile under another account id: `move052` moved a lab conversation with 3 watched lab pages as 0.5.2 did (58 of 58 cold checks, committed, no watch line added; its last watch line 3 × armed). `watches`: 1 finding, "E2329 lab", 3 Artifacts of the account it left. `stop`: a plan of 1 step (left: 3 Artifacts), its checks passed, last watch line then empty, `watches` 0 findings. `unstop`: the history's SHA-256 back to the one before the repair; `watches` 1 finding again. Then `undo` of the lab move: aij-test holds no lab history or record. The App's own quit-and-start path is the app test's (scripted system) | (R9/R10 commit) | 2026-11-28 |
| R10 in the app (the row, the sheet, the notices gone after) | PENDING | Settings › Desktop apps › Moving conversations in Dev with aij-test remembered, after the lab's `move052`; walk batch (no screen tools here). Recipe below | | |

## Lab recipe (R8)

One `claude -p` turn in the Lab CLI App in a throwaway `~/lab/<folder>` makes a template history; copy it to `<scratch code>/projects/<slug>/`. Then, with `AIJ_MOVE_FROM_HOST/CODE` the scratch profile (both paths ending `/aij-move-scratch`), `AIJ_MOVE_TO_HOST/CODE` aij-test, and `AIJ_MOVE_STATE` a folder per run, phases of `cargo test -p juggler-adapters --test move_live -- --ignored --nocapture`:

1. Before (0.5.2's carry): name the scratch's account folder `claude-code-sessions/<aij-test's account>/<org>/`; `seed`, `plant`, `move`.
2. After (the fix): rename it to any other ids; `seed`, `plant`, `move` (new state folder).
3. Start aij-test through `scripts/qa/lab_env.sh`; `link` each parent with aij-test's pid; send "Reply OK" in each "E2329 lab" conversation; read the notices: 3 "Artifact comment monitor for … didn't resume" before, none after.
4. Quit aij-test by its pid; `undo` both; delete the scratch profile, the template and the lab folder.

## Lab recipe (R10)

As R8's (one `claude -p` template in the Lab CLI App, copied to the scratch profile's Claude Code folder), with the scratch's account folder under any ids but aij-test's: `seed`, `plant`, `move052`, `watches`, `stop` (the repair), `watches` (none), `unstop`, `watches` (found again), `undo`. For the in-app look: after `move052`, open Dev with aij-test remembered; Settings › Desktop apps › Moving conversations shows the "E2329 lab" row ("Stop 3 Artifacts from asking to be published again: their comments stay with …") with the Stays sentence and the guide link; Repair… names aij-test as the App it quits; after Repair, a message sent in the conversation brings no "didn't resume" notice; Undo from Moves brings them back. Then `undo` and tear down.

## Checks run

- `cargo clippy -p juggler-adapter -p juggler-handover -p juggler-adapters -p juggler-app --all-targets --no-deps -- -D warnings`: clean.
- rustfmt on the changed files; `plain_words_lint.py`, `platform_lint.py`, `tool_literal_lint.py`, `terminology_lint.sh`, `portable_paths.py`: OK. `debt_baseline.py`: nothing on these paths. `tsc --noEmit`: clean. `check_task_counts.py`: OK.
- `claude_compat_check.py` on this Mac: drift, but only in `worktree_file` keys (`leaseCleared`, `parkedStateKey`, `pooledAt`, `uncleanSince`, `leasedBy` null), not this task's; 26 histories read, 0 watch lines in their last 4 MB.
