# Evidence manifest — AJ-E3884

Task: `docs/tasks/E38-chat.md` AJ-E3884, Bot memory v2 (3): what happened
is an Event; repeats become one Pattern with counts and dates (P0, 0.5.10).
Design: `docs/design/bot-memory-v2.md` §7, §8, and §3's Event, Pattern and
Quality rows. It builds on W1's registry API
(`docs/design/bot-memory-v2-registry-api.md`) and W2's identity function.
Status: **DONE** (2026-12-14, release/0.5.10).

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `world::gate::Writer` is the one write path, with `world::event::occur`. Its rules: declared source, roles, qualities on their scale, fields; untrusted words refused; a subject keyed through `entity_key_in`; an unknown subject waits; one node per bucket; a repeat counts with deduplicated dated evidence. Unit tests: `ai::world::gate_tests::*` (8, one per rule: undeclared, no subject, undeclared source, untrusted words, live predicate, waiting, repeat counted and record known with qualities on the event, functional State superseded) and `ai::world::event::tests::*`. Keys go through W2's `Identity`: `maintain::aliases` loads `Identity` from the records. The waiting list is `outcomes::tests::{a_folder_lands_on_its_account_and_an_unknown_subject_waits, the_waiting_list_is_small_and_drops_after_a_day}`, plus `migrate::tests::the_replayed_notices_are_events_on_the_account_a_folder_names` (two folders' limit hits make one Pattern on the Account). |
| R2 | PASS | `world::pattern::occur` and `shape`. Tests: `ai::world::pattern::tests::{a_burst_counts_one_day, the_shape_says_the_usual_day_and_time, the_trend_compares_the_last_fortnight_with_the_one_before}`. |
| R3 | PASS | `world::outcomes` writes Events and Patterns only; the old `Reinforce`-on-entity path is removed. In gyrus, `KindSpec::pointer` marks every entity kind (`pack::spec`), and `Refusal::Pointer`, `Op::Settle`, `Op::Remove`, `score::intensity_now` and the per-node `half_life` carry the rules; dreaming settles and never tiers, scores or rates a pointer. gyrus tests: `score::{a_pointer_carries_no_outcome_of_its_own, an_outcome_fades_by_the_nodes_own_half_life, remove_deletes_a_node_with_its_links_but_never_what_the_user_said}`, with the updated fading curves. juggler-app: `ai::world::tests::{the_upkeep_writes_what_happened_as_events_never_on_the_entity, the_first_pass_after_an_upgrade_counts_by_real_time}`. |
| R4 | PASS | `world::dreaming::plan` (roll-up, shape, probation), run by `maintain::pass_over` after gyrus's dream. The `memory.maintained` log adds `events`, `waiting`, `settled`, `rolled_up`, `shaped`, `reflections`, and `moved` (key and verb, at most 50). Test: `ai::world::dreaming_tests::old_events_roll_up_into_their_pattern_with_its_dates_and_shape` (4 old events rolled up; count 5 on 4 days kept; first_seen kept; shape Thursday afternoon; each move logged). |
| R5 | PASS | `world::reflect::pass` runs on the background lane through `maintain::reflect_new` (only when Bot has AI), with `checked` and `request`. Reflections are `insight` States with authority=model, `derived_from`, `cites` and `cite_counts`, and probation (`gate::on_probation`). Tests: `ai::world::reflect::tests::{an_insight_is_kept_only_when_its_names_and_numbers_are_cited, the_request_numbers_each_pattern}` and `ai::world::dreaming_tests::a_reflection_is_promoted_when_its_pattern_agrees_and_retired_when_it_is_gone`. |
| R6 | PASS | The maintainer's example is `ai::world::outcomes::tests::seven_limit_hits_on_five_days_are_one_pattern_with_its_dates` together with `outcome_reason::tests::a_pattern_says_what_how_often_and_since_when` ("Account “Work” hit its usage limit 7 times on 5 days since 1 Dec, mostly Thursday afternoon"). The NA1 shape (`docs/qa/scenarios/NA1-back-after-a-night-away.toml`) is `outcomes::tests::na1_shaped_notices_become_events_and_patterns_with_their_counts`: 5 patterns and 5 events; 2 errors on one day count 2; Desktop and CLI sessions alike; alerts and digests write nothing. |

Quality gates:
- `cargo nextest run -p gyrus`;
- `cargo nextest run -p juggler-app --lib` (the targeted world and memory-screen sets, then the full suite: see the report);
- juggler-core lib tests;
- clippy `-p gyrus -p juggler-core -p juggler-app --all-targets -D warnings`;
- `check_kinds_as_data` (the baseline loses `outcome_reason.rs`'s two lines);
- size budget, terminology and plain-words lints.

Consumers changed with the smallest change:
- `bot/memory_screen.rs`'s reason now comes from `outcome_reason::entity_reason`;
- `rate::facts_of` has no outcome words;
- W2's `identity.rs` maps `Op::Settle`/`Op::Remove`;
- `migrate_tests.rs` seeds 0.5.9's folded outcomes by SQL.
The rest is listed for W4 and W6 in the task's handover note.
