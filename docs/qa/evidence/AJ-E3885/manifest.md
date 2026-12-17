# Evidence manifest — AJ-E3885

Task: `docs/tasks/E38-chat.md` AJ-E3885, Bot memory v2 (4): the consumers
read the new memory (P0, 0.5.10). Design: `docs/design/bot-memory-v2.md`
§10a, gated by §11. It builds on W1's registry API, W2's identity
function and W3's Events and Patterns.
Status: **DONE** (2026-12-14, release/0.5.10).

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `ai/world/assemble.rs` seeds `memories::about` (3 per named record), weights entity scores by `memories::salience`, and resolves until its lines are full. `resolve.rs` gives memory sorts their sentence through `memories::line`. A node it can't read is named by `skipped_words` and kept in `WorldModel::note_skipped`; `seeded.rs` `give_skipped` makes it the `seeded_skipped` step. Tests: `ai::world::consumers_tests::{a_named_accounts_pattern_says_how_often_and_since_when, an_accounts_patterns_raise_its_rank, a_node_that_cant_be_read_is_said_as_skipped}` (Work 7 times on 5 days; Work before Personal before Lab; nothing written on the entity; a gone session is not a line and is named "Session “old-branch”"); UI `bot-three-rows.test.tsx` "words a step from its key" (the "Left out …" words). Memories seed at 0.9 × their record's weight (never the user's own node's, and no single Event); `event_family` keeps one Event line per kind and subject. W5's leftovers: `last_active`/`recency` in the rank, for reached nodes (`consumers_tests::a_session_active_now_ranks_before_an_old_one`); `unnamed_words` for the keyword search (`consumers_tests::a_named_records_words_search_for_nothing_else`); `ledger::covered` passed as the questions already given (`bot::ledger::tests::the_covered_questions_are_the_history_and_the_asked_lines`); `about::topics_meant` needs more than a half match by words alone (`bot::about::tests::a_question_about_bot_brings_its_topic_in`: "who is working in Release 3.2?" brings no Bot topic). |
| R2 | PASS | `bot/user_card.rs` `told` reads the States first, then the Note records; `app_reads.rs` `report_prefs` adds "(seen N times on D days since …)" from `memories::pattern_of_record`/`counted_words`; `about.rs` `sorts_line` counts each sort by `WorldReader::count` (gyrus `count_of_kind`, one `COUNT(*)`). Tests: `consumers_tests::{the_users_name_and_language_are_states, about_counts_each_sort}`. |
| R3 | PASS | `bot/memory.rs` `told_as_state`/`told_states_all` (State `name_is`/`language_is`, `Provenance::User`, `derived_from` the record's node); `stated.rs` migrate writes them once. Test: `consumers_tests::the_users_name_and_language_are_states` (Sam → Sammy: old closed, new current; the line says "you said"; forgetting the name takes both States, the language stays). |
| R4 | PASS | `reports/remembered.rs` reads `memories::happened` and `repeat`; `reports/notes.rs` `event_of` writes `progress_note`. Tests: `reports::remembered::tests::{a_briefing_names_the_windows_events_new_or_repeated, a_progress_note_is_not_told_twice}`, `reports::notes::tests::a_progress_note_is_a_counted_event_without_the_agents_words`. |
| R5 | PASS | `learning/behaviour.rs` (`action_observed` split by `about` through `EventKind.split_by`, bearer `user:me`, cursor `learning.events_after`). Test: `learning::tests::what_the_user_does_becomes_a_behaviour_pattern_with_its_counts`. |
| R6 | PASS | `watches/memory.rs`, `ai/world/stated.rs`, `Provenance::Setting`. Tests: `ai::world::stated_tests::{a_watch_is_a_commitment_while_it_is_asked_for, a_feed_lean_and_a_report_preference_are_states_of_the_user, the_settings_kept_before_are_written_once}`. |
| R7 | PASS | core `world_forget.rs` (`forget_world`, `gyrus:<key>` tombstones that the backup scrub and restore apply through `forget_in`); `ai/memory/mod.rs` `forget_entity`; `retrieval.rs` recall through gyrus `about` links. Tests: core `world_forget::{forgetting_an_entity_takes_its_memories_and_tombstones_them, forgetting_what_bot_learned_takes_model_and_learned_memories, recall_by_entity_goes_through_the_world_model}`; app `ai::memory::world_forget_tests::every_sort_is_really_deleted` (the canary over every sort). |
| R8 | PASS | Maintainer-shaped fixture (13 Accounts across 7 tools, 7 Claude folders on 5, 8 limit hits with a burst of 3): §11.2, §11.4, §11.5, §11.6 in `consumers_tests`. Persona bank: `consumers_tests::the_persona_banks_accounts_bring_their_patterns` (each persona's Account: "3 times on 2 days since"). Judged by facts: names, counts, days present; no limit claim about Grok. |

Quality gates (run 2026-12-14 on the branch rebased onto release/0.5.10 at f5301aa95):
- juggler-app lib: 3224 passed; juggler-core and gyrus: 534 passed;
- `cargo nextest run -p juggler-app --lib` (the targeted sets, then the full suite);
- `cargo nextest run -p juggler-core --lib`, `-p gyrus`;
- clippy `-p gyrus -p juggler-core -p juggler-app --all-targets -D warnings`;
- `check_kinds_as_data`, size budget, terminology and plain-words lints;
- the UI's vitest (`src/components/bot/bot-three-rows.test.tsx`) and `tsc --noEmit`.

Done elsewhere: AJ-E3886 (W5) passes the topic, takes `graph_meaning` off
the per-turn path and counts `about`'s records by `COUNT(*)`.
