# Evidence manifest — AJ-E3883

Task: `docs/tasks/E38-chat.md` AJ-E3883, Bot memory v2 (2): one key per
thing: Accounts re-keyed, names kept, old nodes migrated (P0, 0.5.10).
Design: `docs/design/bot-memory-v2.md` §5, §6, §12 steps 1–3; the API the
other steps call: `docs/design/bot-memory-v2-registry-api.md` §7.
Status: **DONE** (2026-12-14, release/0.5.10).

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `world::identity` (`Identity::load` from core `subscriptions().folders_ever()`, removed folders included; `Identity::key`, the one function; `canonical_for` in `WorldModel::write`/`write_counted` and the one-time linking). Lib tests `ai::world::identity::tests::{a_folder_names_its_account_and_nothing_else_moves, a_write_keyed_by_a_folder_lands_on_the_account, a_write_that_becomes_a_loop_is_dropped, the_aliases_are_read_from_every_folder_ever_kept}`, and `ai::world::migrate::tests::a_folder_key_written_later_lands_on_the_account` (a world write keyed by a folder lands on the Account; a node written past it is merged next pass). |
| R2 | PASS | Registry rows `pack::alias_kinds()` (`folder` names `account`, is `profile`, linked `uses_account`); `Identity::alias_entities`, written by `world::sync`. Tests `ai::world::pack::tests::every_alias_space_is_a_row_that_holds_together`, `identity::tests::every_folder_is_a_profile_linked_to_its_account`, and the profile asserts in `migrate::tests::the_move_on_the_maintainers_shape` (each live folder a named profile linked to its Account). |
| R3 | PASS | `world::sync::entities_batch` (names from the records, written on change; a hidden name not kept), core `memory::world_names::keep_names` in the write gate. Tests `ai::world::tests::entities_are_pointers_with_their_record_name` (replaces 0.5.9's "no words" test: no label, no untrusted node, props only `id`/`name`/`name_as_of`, a hidden name kept out, an unchanged world writes nothing, a rename writes one node with its new `name_as_of`) and `ai::world::tests::a_write_that_names_nothing_keeps_the_name`. |
| R4 | PASS | `world::lifecycle` (`Presence`, `batch`), run each idle pass by `maintain::lifecycle_into`; the sync writes a node back whole. Tests `ai::world::pack::tests::every_records_entity_has_a_lifecycle` and `ai::world::migrate::tests::an_entity_goes_missing_then_retired_or_dormant_and_comes_back` (missing, then retired with its name kept and its memory closed while the user's stays; dormant where the list is capped; each once; back in the records with every mark cleared). |
| R5 | PASS | `crates/juggler-app/src/features/reports/notes.rs` keys the note's project with `world::pack::entity_key("project", …)` (W1, AJ-E3882); checked, nothing left to change. |
| R6 | PASS | `world::migrate::step`/`run`, guarded by the app setting `world.identity_v2`, run in `maintain::pass_over` and `sync_entities`; core `MemoryStore::clear_world_outcomes`. Test `ai::world::migrate::tests::the_move_on_the_maintainers_shape`: 14 legacy account nodes (7 live under folder keys, 7 matching nothing) plus two 0.5.9 Account nodes. 7 merge (6 live, plus a removed folder still signed in), with no orphan and their links and aliases moved. Outcomes are cleared and the cursor rewound. 4 with no record left are retired; a removed folder and a removed Account keep their names; a name match is a `maybe_same` candidate, never merged. No account or profile node is read without a name. A second run, and a second pass, change nothing. |
| R7 | PASS | The tests above, one per rule. The persona bank: `ai::world::migrate::tests::the_persona_banks_accounts_still_resolve` (all five personas: each listed Account is one node by its own id, named as the screen names it, resolved live; its folders are profiles linked to it; no nameless account node). |

Quality gates: `cargo nextest run -p juggler-app -p juggler-core --lib`
(full suites, see the report); clippy `-p juggler-app -p juggler-core
--all-targets -D warnings`; `check_kinds_as_data`; size budget;
terminology and plain-words lints.
