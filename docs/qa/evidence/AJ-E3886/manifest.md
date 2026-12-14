# Evidence manifest — AJ-E3886

Task: `docs/tasks/E38-chat.md` AJ-E3886, Bot memory v2 (5): the world
model's smart context fully on (P0, 0.5.10). Design:
`docs/design/bot-memory-v2.md` §13 (its "As built" note) and
`docs/design/bot-north-star.md`.
Status: **DONE** (2026-12-14, release/0.5.10).

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `ai/world/questions.rs` is one path: `attached()`, `question_line()`, `asked_questions()`; no mode, no `LIVE` table (the registry's `questions` per kind, several allowed: `pack/kinds.rs`). `assemble.rs` picks each record's first question before any second. `app_reads.rs` lists them on every engine, after the facts. `agent/vet.rs` is deleted, and `checks` is gone from the answer shape (`protocol.rs`, `answer.rs`, `ending.rs`, `mod.rs`, `seeded.rs`). Tests: `ai::world::tests::the_world_section_seeds_walks_and_reads_live_state` (the same questions on both engines, and none with the piece off) and `ai::world::tests` asked-questions loop over `on_device` false/true, with no `checks` in the shape. The ablation's Q1/Q2 rows are carried on "this computer" too. |
| R2 | PASS | `relations.rs`: `Relations` (folder → Account, memberships, tasks of sessions) and `Relations::ids` for `Field::{Account,Pools,Tasks}`; `pack/facts.rs` `from_records`; `sync.rs` (on identity, AJ-E3883) writes them and `stale()` → `Op::Unlink`. `governs` is removed from `pack.rs`/`pack/kinds.rs`. Tests `ai::world::links_tests::{the_declared_links_are_written_from_the_records, a_relation_the_records_no_longer_hold_is_unlinked}`; `ai::world::tests::the_pack_declares_adr_0038s_kinds_and_links` (no `governs`). |
| R3 | PASS | Entities are `searchable`; `sync.rs` labels each with its name snapshot (`label_for`, `name_head` for sessions and pools; profiles carry folder names), and `changed()` rewrites a node whose label isn't its name; memory nodes are labelled with their sentence (`link.rs` `record_batch`). `LINKED_SETTING` → `world.linked_v2` re-runs the one-time pass. Function words dropped in `gyrus::ops::informative`. Tests: `links_tests::each_node_is_named_in_the_keyword_index_and_renamed_once` ("how is the checkout going" seeds the renamed session; a rename is one write); `ai::world::tests` entities labels; `personas::answers_tests::memory_lines_are_labelled_by_where_they_came_from` (rosa's "What do you remember about me?" keeps its memory lines on-device); gyrus tests 46/46. |
| R4 | PASS | `AppReads::in_topic(topic, recent)` set by `run_turn.rs` from the turn's topic; `assemble` seeds the topic and its Earlier lines (`ablation::Piece::Topic`). Ablation row T1: "and the one I asked you to keep an eye on?" carries `retry-backoff` from three turns back only with the topic on. |
| R5 | PASS | `maintain::sync_if_changed` (fingerprint of ids, names, projects, apps, pools and folders, plus a spot check that the nodes it names exist) runs the sync and `graph_meaning::fill_in` only on change; `maintain::pass` gathers once and passes the world to `fill_all` and rating; `project` is no longer `rated` (only memory sorts are); `about.rs` counts with `MemoryStore::count_current` (`COUNT(*)`). Test `links_tests::a_turn_syncs_only_when_the_records_changed` (unchanged, state/time changes, a new session, a lost node). |
| R6 | PASS | `bot::personas::ablation_tests::each_piece_of_smart_context_carries_facts_the_others_dont`, Devon's fixture (`docs/qa/bot-personas/devon.md`), 8 probes judged by facts in the context lines (a record's own line, a question's record): see the table below. |
| R7 | PASS | `ai::world::budget_tests::the_context_stays_within_its_budget_on_the_maintainers_shape`: 13 Accounts over 7 tools and 20 folders, 60 projects, 80 pools, 1,500 sessions, 400 tasks, 40 things said; 8 questions on both engines. See the numbers below. |

## Ablation (R6)

`cargo nextest run -p juggler-app --lib --no-capture -E 'test(/personas::ablation_tests/)'`.
"Every piece off" is what 0.5.9 gave the on-device engine.

| Config | Engine | Carried | Probes missed |
|---|---|---|---|
| all on | other | 8/8 | none |
| all on | this computer | 8/8 | none |
| index off | other | 5/8 | I1, I2, I3 |
| index off | this computer | 5/8 | I1, I2, I3 |
| links off | other | 6/8 | L1, L2 |
| links off | this computer | 6/8 | L1, L2 |
| topic off | other | 7/8 | T1 |
| topic off | this computer | 7/8 | T1 |
| questions off | other | 6/8 | Q1, Q2 |
| questions off | this computer | 6/8 | Q1, Q2 |
| every piece off | other | 0/8 | L1, L2, I1, I2, I3, T1, Q1, Q2 |
| every piece off | this computer | 0/8 | L1, L2, I1, I2, I3, T1, Q1, Q2 |

Probes: L1 "what is running on Team B?" (its sessions), L2 "who is working
in Release 3.2?" (its member sessions), I1 "how are the tokens coming
along?" (dark-mode-tokens), I2 "is anything holding up the refresh work?"
(the session refresh task), I3 "what's left before the release?" (Release
3.2), T1 the follow-up above, Q1/Q2 a question checked about login-flow,
Team A or e2e-flake.

## Cost budget (R7)

Debug build on the shared Mac, one run (after rebasing onto identity and events):

| Measure | Before (0.5.9's per-turn path) | After |
|---|---|---|
| A turn whose records didn't change | 39.8 ms (whole-world diff) | 1.8 ms (fingerprint + spot check) |
| Context build, slowest of 16 | — | 18.8 ms (budget 400 ms) |
| Context size, largest | — | 349 tokens (share 320 + question lines; budget share + 80) |
| First full sync | — | 460 ms (upkeep, once) |

The vector fill moved off unchanged turns with the sync, so an unchanged
turn embeds nothing.

Quality gates: cargo nextest `-p juggler-app -p juggler-core -p gyrus` on release/0.5.10 with AJ-E3883 and AJ-E3884: 4688/4688 passed. clippy `-p juggler-app -p gyrus -p juggler-core --all-targets -D warnings`; fmt; size budget; terminology, plain-words and kinds-as-data lints; `just verify-static` at the end (see the report).
