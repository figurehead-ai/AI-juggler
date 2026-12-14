# Evidence manifest — AJ-E3882

Task: `docs/tasks/E38-chat.md` AJ-E3882, Bot memory v2 (1): the registry,
every kind a pack row (P0, 0.5.10). Design: `docs/design/bot-memory-v2.md`
§3–§4; the API the later steps code against:
`docs/design/bot-memory-v2-registry-api.md`.
Status: **DONE** (2026-12-14, release/0.5.10).

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | Rows in `crates/juggler-app/src/features/ai/world/pack/{kinds,events,facts}.rs`, types in `pack/types.rs`; `pack()` builds gyrus's pack from them. Lib tests `ai::world::pack::tests::{every_name_means_one_thing, every_node_kind_is_valid, every_event_kind_is_valid, every_predicate_quality_and_form_is_valid, the_records_kinds_are_registered}` (each row's fields, link ends, roles, placeholders, scales, every core `EntityKind` and Bot row kind registered); `ai::world::tests::the_pack_declares_adr_0038s_kinds_and_links` unchanged and passing. |
| R2 | PASS | `pack::entity_key_in` (strong key, aliases, core's one encoding) and `rekey`. Tests `entity_keys_round_trip` (every entity kind: plain, spaced, hash-like and 300-char ids; read back by core's `entity_matches`; equal to the stored encoding), `aliases_resolve_to_the_strong_key` (folder → Account, a hashed legacy key with its id), `an_unknown_kind_is_refused` (unknown kind, non-entity kind, empty id, unknown event, predicate or form), and `memory_keys_are_one_per_bucket_subject_and_fact`. |
| R3 | PASS | Lookups in `pack/lookup.rs`, written down in `docs/design/bot-memory-v2-registry-api.md` with an example per sort. Tests `buckets_follow_the_users_clock`, `lookups_answer_for_every_table`, `sentences_are_whole_or_not_said`, and `the_ui_gets_every_kind`. ts-rs exports `MemorySort`, `MemoryFamily`, `MemoryBucket` and `Registry*Info`/`MemoryRegistryInfo`; `pack::ui::tests::memory_registry_ts_is_written` writes `ui/src/types/generated/memoryRegistry.ts`. |
| R4 | PASS | `memory_screen.rs` `OUTCOME_KINDS` → the registry's `listed_when_kept`. `pack::ENTITY_KINDS` → `entity_kinds()`/`is_entity`. `graph_meaning::EMBEDDED`/`ENTITIES` → `embedded_kinds()`/`embedded_entity_kinds()`. `resolve.rs`'s `match kind` → the `NAME_FROM` table (test `every_name_from_has_its_resolver`), and `row_of`'s match → `ROWS`. `outcomes::outcome`/`ends` → the event kinds' notice sources, importance, outcome and role shares. `link.rs` `entities_batch`/`turn_batch` → `entity_of_row`, `record_links` and `cited_by_turns`. `reports/notes.rs` → `pack::entity_key("project", …)`. Behaviour kept: `cargo nextest run -p juggler-app --lib -E 'test(/ai::world\|memory_screen\|graph_meaning\|reports::notes\|bot::world\|personas\|learning/)'` passes 132/132, including `outcomes::tests::the_table_weighs_failures_and_successes_by_their_strength` and `every_session_is_reinforced_alike_however_it_started` unchanged. The full juggler-app suite runs at the end (see the report). |
| R5 | PASS | `python3 -I scripts/check_kinds_as_data.py --selftest`: OK (arms, `matches!`, comparisons, tables, SQL `IN`, TS `case`/`===`/object tables, comments and out-of-scope files skipped, baseline over, under and missing). `python3 -I scripts/check_kinds_as_data.py`: OK against `scripts/check_kinds_as_data.baseline` (51 lines, each naming the step that removes it). Wired into `justfile` `verify-static` and `.github/workflows/ci.yml`'s static job. |

Quality gates: clippy `-p juggler-app --all-targets -D warnings`;
size_budget; terminology, plain-words and task-count lints; verify-static
at the release's preflight.
