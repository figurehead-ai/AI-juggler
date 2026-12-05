# Evidence manifest — AJ-E1618

Task: `docs/tasks/E16-more-tools.md` AJ-E1618, Grok Build's turns from its
session updates (filed by AJ-E3705 Part C; rewritten 2026-11-30). Status:
**IN-PROGRESS**: R1, R3 and R4 pass on fixtures built from Grok Build's
own source and the Agent Client Protocol (2026-12-01); R2, the lab
session, is the sign-in sitting's (AJ-E1612).

## Basis

- **Grok Build's Apache-2.0 source** (xai-org/grok-build, `main`, synced
  from monorepo 559751fd), read for this task:
  `crates/codegen/xai-grok-shell/src/session/storage/mod.rs`
  (`SessionUpdateEnvelope`, `UPDATES_FILE`), `session/persistence.rs`
  (what is written, chunks merged), `session/acp_conversion.rs` (a shell
  call's and an edit's `tool_call_update`), `session/wire_tags.rs`;
  `xai-grok-tools/src/types/output.rs` (`BashOutput`'s `exit_code`).
- **The Agent Client Protocol's tool calls**
  (agentclientprotocol.com/protocol/tool-calls): `tool_call`,
  `tool_call_update`, their `kind`, `status` and `content` (`content`,
  `diff`, `terminal`).
- **The vendor's guide installed here**, `~/.grok/docs/user-guide/17-sessions.md`
  ("the authoritative conversation log"), and the adapter's tail check
  seen on 1.0.77 in throwaway homes (`grok_sessions::tail_turn`).
- **No session with a real model ever ran on this Mac** (no
  `~/.grok/sessions/`), and Dev's Grok App's sign-in is empty, so every
  fixture is built in the test, every value made up.

## Where it is read (read-only)

- A session's record stays its `summary.json`
  (`<home>/sessions/<folder>/<id>/summary.json`); the turns are read from
  `updates.jsonl` beside it, opened with `File::open` only, read back from
  its end in bounded steps (`common::log_back`).
- Of a call's `rawOutput` only its `type` and `exit_code` are kept (a
  shell's output bytes are never kept); of its text contents the first
  2,048 characters go to the one parser of what a command shipped.

## Requirements

| R | Claim | Verdict | Proof |
|---|---|---|---|
| R1 | Read the ACP updates of a turn (`user_message_chunk`, `agent_message_chunk`, `tool_call`, `tool_call_update` with status and content, `turn_completed`) | PASS | `crates/juggler-adapters/src/grok_turns.rs`; the shapes in `docs/research/tool-turn-history.md` § Grok Build (2026-12-01) |
| R2 | Their fields confirmed on one tool-using lab session (status values, a diff's and an exit's shape) | PENDING | The sign-in sitting (AJ-E1612) |
| R3 | Through the seam: a `TurnStore` entry, `STORED_TURNS` only for what it reads, fixtures and check 16; failed only from a field that says so | PASS | `grok_turns::TURNS` in `stored_turns::STORES` (a record that is a file); `GrokBuildAdapter` declares `STORED_TURNS` and answers `stored_turns`/`stored_turns_stamp`. Failed by `status: failed` or `rawOutput.exit_code` other than 0; a command with no exit is of unknown outcome. Tests (2026-12-01): `cargo nextest run -p juggler-adapters --test grok_turns` 3 pass — `a_grok_sessions_turns_come_from_its_updates_read_only` (request chunks joined, thinking and a host's turn mark not read, exit 101 failed, exit 0 passed, an edit's diff path files only, a commit shipped, a call still running, the turn's end from `turn_completed`, the shared reader and the stamp agree, `From`/`Before`, the file unchanged), `a_command_without_its_exit_is_unknown_and_a_bad_line_refuses_the_read` (no exit: unknown; a call without its id or a non-JSON line: refused); `--lib grok_turns` 1 pass; conformance `grok_build::reads_stored_turns_honestly` (check 16) in `--test adapter_conformance` |
| R4 | Excerpts declared only for what it reads, held by check 17; `SHIPPED` only if `tool_call_update` carries output | PASS | It does: a shell call's update carries its output as a text content block (`acp_conversion.rs`). `excerpt_sources` = `HISTORY` + `SHIPPED`; not `TASK_LIST` (its todo call's `plan` update isn't read). Tests: `grok_turns::grok_declares_its_history_and_what_its_commands_shipped`; conformance `grok_build::declares_its_excerpts_honestly` (check 17) |
| Perf | As AJ-E3705 R6 | PASS | `common::log_back` from the end (600 counted lines, 32 MB at most); the stamp is one `stat` |
| Live | A lab session's posts | PENDING | The sign-in sitting (AJ-E1612) |
