# Evidence manifest — AJ-E1619

Task: `docs/tasks/E16-more-tools.md` AJ-E1619, Hermes Agent's turns from
its store (filed by AJ-E3705 Part C; rewritten 2026-11-30). Status:
**IN-PROGRESS**: R3 and R4 pass on a fixture store in the schema of
Hermes' own source (2026-12-01); R1 (the install and a lab session) and
R2's confirmation are the sign-in sitting's, after Q1's install
(AJ-E1612).

## Basis

- **Hermes Agent's MIT source** at 422ad186 (NousResearch/hermes-agent),
  read for this task: `hermes_state_common.py` (`SCHEMA_SQL`,
  `SCHEMA_VERSION = 33`), `hermes_state_messages.py` (`append_message`,
  the content encoding), `hermes_state.py`, `hermes_state_schema.py`,
  `tools/terminal_tool_result.py` (`{output, exit_code, error}`),
  `tools/file_tools.py` and `tools/file_operations_common.py` (a patch's
  and a write's results), `tools/todo_tool.py` (`todo_list`).
- **Hermes isn't installed on this Mac.** The fixture store is
  `crates/juggler-adapters/tests/hermes_fixture` (the schema as written
  there) with rows added in the test, every value made up.

## Where it is read (read-only)

- The link stays `<HERMES_HOME>/state.db#<id>`; the store is opened by
  `common::sqlite::open_tool_store` (read-only, the log joined while
  Hermes runs, `immutable` while it doesn't), its format checked
  (`hermes_sessions::format_check`, schema 33 or later) and the
  `messages` columns read checked, in one read transaction.
- Only `active` rows that aren't compaction summaries; only the columns a
  turn needs. A result's JSON is parsed for its exit, error, success,
  files, a diff's counts and an output's head (2,048 characters); nothing
  is kept.

## Requirements

| R | Claim | Verdict | Proof |
|---|---|---|---|
| R1 | Install Hermes in a lab profile and run one tool-using session | PENDING | Q1's install, then the sign-in sitting (AJ-E1612) |
| R2 | The `messages` structure read and the schema pinned | PASS (from the source; the lab store confirms) | `docs/research/tool-turn-history.md` § Hermes Agent (2026-12-01): the columns, roles, the `"\0json:"` content, `tool_calls` as a JSON list, a tool row's result JSON; schema 33 (the "31" note superseded). `crates/juggler-adapters/src/hermes_turns.rs` module docs |
| R3 | Through the seam: a `TurnStore` entry, `STORED_TURNS` only for what it reads, fixtures and check 16; failed only from a field that says so | PASS | `hermes_turns::TURNS` in `stored_turns::STORES`; `HermesAdapter` declares `STORED_TURNS` and answers `stored_turns`/`stored_turns_stamp`. Failed by `exit_code` ≠ 0, `error` set or `success: false`; a command whose result gives no exit is of unknown outcome. Tests (2026-12-01): `cargo nextest run -p juggler-adapters --test hermes_turns` 3 pass — `a_hermes_sessions_turns_come_from_its_store_read_only` (the engine's row and a rewound one not read, exit 1 failed, a patch's 2/1 lines from its diff, exit 0 passed, the task list 1 of 2, a commit shipped, a call still running, the shared reader and the stamp agree, `From`/`Before`, the store byte-for-byte unchanged, a result moves the stamp), `a_hermes_row_or_store_in_another_shape_is_refused_whole` (`tool_calls` not a list, a call without its id, a schema-31 store: refused); `--lib hermes_turns` 1 pass; conformance `hermes_agent::reads_stored_turns_honestly` (check 16) in `--test adapter_conformance` (731 pass with the lib and `hermes_adapter`, 2026-12-01) |
| R4 | Excerpts declared only for what it reads, held by check 17 | PASS | `excerpt_sources` = `HISTORY` + `TASK_LIST` (`todo_list` replacing the list; a `merge` is part of one, not read) + `SHIPPED` (the terminal's `output` and `exit_code`, by `common::shipped::parse`). Tests: `hermes_turns::hermes_declares_its_history_task_list_and_what_it_shipped`; conformance `hermes_agent::declares_its_excerpts_honestly` (check 17, with the kit's `todo_list` call) |
| Perf | As AJ-E3705 R6 | PASS | The newest 600 rows of one session through the `(session_id, id)` index; the stamp one aggregate over the session's rows |
| Live | A lab session's posts | PENDING | After Q1's install, the sign-in sitting (AJ-E1612) |
