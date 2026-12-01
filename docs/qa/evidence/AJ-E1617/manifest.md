# Evidence manifest — AJ-E1617

Task: `docs/tasks/E16-more-tools.md` AJ-E1617, Kimi Code's turns from its
wire log (filed by AJ-E3705 Part C; rewritten 2026-11-30). Status:
**IN-PROGRESS**: R1, R3 and R4 pass on fixtures built from Kimi Code's
own source (2026-12-01); R2, the lab session, is the sign-in sitting's
(AJ-E1612).

## Basis

- **Kimi Code's MIT source** at e2ad1dcf (MoonshotAI/kimi-code), read for
  this task: `packages/agent-core-v2/docs/wire-manifest.d.ts` (protocol
  1.5, the 67 record types), `src/wire/record.ts` (the envelope),
  `src/agent/contextMemory/contextEvents.ts`, `loopEventFold.ts` and
  `types.ts` (the loop events, the context message), `src/human/llm/message.ts`
  (content parts), `src/tool/toolInputDisplay.ts` (a call's display).
  The record shapes are in `docs/research/tool-turn-history.md` § Kimi
  Code.
- **No Kimi session was ever run on this Mac** (`~/.kimi-code` holds only
  the binary), and Dev holds no Kimi sign-in, so every fixture is built
  in the test in those records, every value made up.

## Where it is read (read-only)

- A session's record stays its `state.json`
  (`<home>/sessions/<key>/<id>/state.json`). The turns are read from its
  main agent's log beside it, `agents/main/wire.jsonl`, opened with
  `File::open` only; a subagent's log is never read as the session's.
- The log's first line must be a known version (`wire::KNOWN_PROTOCOLS`);
  it is read back from its end in bounded steps (`common::log_back`).
- A result's output is read only for its first 2,048 characters, for the
  one parser of what a command shipped; nothing is kept.

## Requirements

| R | Claim | Verdict | Proof |
|---|---|---|---|
| R1 | The wire records for tool calls, their results, shell exits and file edits named from the source | PASS | `docs/research/tool-turn-history.md` § Kimi Code (2026-12-01): `turn.prompt`, `context.append_loop_event` (`content.part`, `tool.call`, `tool.result`), `turn.ended`; no record holds a shell's exit (it is inside the output's text) or an edit's line counts (a `diff` display's before and after text). `crates/juggler-adapters/src/kimi_sessions/turns.rs` module docs |
| R2 | Confirmed on one tool-using lab session | PENDING | The sign-in sitting (AJ-E1612): Dev holds no Kimi sign-in. Open questions for it: does a non-zero exit set `isError`; is the request also a `context.append_message`; are `content.part` texts chunks |
| R3 | Through the seam: a `TurnStore` entry, `STORED_TURNS` only for what it reads, the adapter's link, fixtures and check 16; failed only from a field that says so | PASS | `kimi_sessions::turns::TURNS` in `stored_turns::STORES` (a store whose record is a file: `TurnStore::record_is_file`); `KimiCodeAdapter` declares `STORED_TURNS` and answers `stored_turns`/`stored_turns_stamp`; `last_turns::stamp` stamps a record by its log. Tests (2026-12-01): `cargo nextest run -p juggler-adapters --test kimi_turns` 3 pass — `a_kimi_sessions_turns_come_from_its_event_log_read_only` (a hook's prompt no request, thinking not read, a step's text parts one block, a failed build by `isError`, a test run of unknown outcome, an edit files only, a commit shipped, keys at line starts, the shared reader and the stamp agree, `From`/`Before`, the log byte-for-byte unchanged, a grown log moves the stamp), `a_log_of_another_version_or_shape_is_refused_whole` (no version line, version 9.9, a call without its id: refused; a record of a kind not read passes; a subagent's log is no record); `--lib kimi_sessions::turns` 1 pass; conformance `kimi_code::reads_stored_turns_honestly` (check 16) in `--test adapter_conformance` (730 pass with the lib, 2026-12-01) |
| R4 | Excerpts declared only for what it reads, held by check 17 | PASS | `excerpt_sources` = `HISTORY` + `SHIPPED` (its results' output, by `common::shipped::parse`); not `TASK_LIST` (its `TodoList` input isn't read). Tests: `kimi_turns::kimi_declares_its_history_and_what_its_commands_shipped`; conformance `kimi_code::declares_its_excerpts_honestly` (check 17) |
| Perf | As AJ-E3705 R6: from the end, kept by the stamp | PASS | The same backward reader as Muse Code's (`common::log_back`, 600 counted records, 32 MB at most); the stamp is one `stat` of the log |
| Live | A lab session's posts | PENDING | The sign-in sitting (AJ-E1612) |
