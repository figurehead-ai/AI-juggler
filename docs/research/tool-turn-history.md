# What each tool keeps of a session's turns (AJ-E3705 Part C, 0.5.3)

**Question.** For the Home feed's stand-up posts, the turn review and the AI summary, AI Juggler reads each turn after the fact: the request, the agent's words, its tool calls with their results, its commands and whether they failed, and the lines an edit changed. Claude Code and Codex keep these in transcripts the turn reader already reads. This page says, per other tool, what it keeps on this Mac and where, and whether its reader is built.

**The maintainer's rule.** Read a tool's local history unless that is truly impossible; a missing reader is our gap. Every claim below gives its path and evidence. Real stores were read for **structure only**: table and column names, JSON key names, structural enum values (a part's `type`, a call's `status`), counts, file names, sizes and dates. No message, prompt, reply, command or file text of the maintainer's was read; content checks ran on fixtures built in the tests. Credential files were looked at by name, size and date only. Paths are written `~/…`.

| Tool | On this Mac | Where it keeps turns | Reader | What its posts get now |
|---|---|---|---|---|
| ZCode | installed, with data | `~/.zcode/cli/db/db.sqlite`: `message` and `part` | **built (0.5.3)** | request, words and first sentence, question, tools with counts, commands, failed commands, tests, files and diff stat, not-done words, undo; the review and the AI summary |
| OpenCode | installed, no store yet | `$XDG_DATA_HOME/opencode/opencode.db`: 1.x `message` and `part`; 2.x `session_message` | **built (0.5.3; 2.x in 0.5.5, AJ-E1620)**, fixture-checked | the same as ZCode (1.x stores); 2.x from its own schema, fixture only (1.19.5 installed) |
| Muse Code | installed, with data | `~/.local/share/muse/sessions/YYYY/MM/DD/<uuid>/session.jsonl` and the patch files beside it | **built (0.5.4, AJ-E1616)**, fixture-checked and on Muse 1.4.25's own log of an echo turn | request, words and first sentence, question, tools with counts, commands, files and diff stat; the review and the AI summary. A command is never called failed and a test run's result comes from the words only, until the exit's shape is read (R2, the sign-in sitting) |
| Kimi Code | binary only, no session ever run | documented: `sessions/<workDirKey>/<id>/agents/<agent>/wire.jsonl` | **not built: filed AJ-E1617 (0.5.4)**, needs the sign-in sitting | the fallback |
| Grok Build | binary only, no session ever run | documented: `~/.grok/sessions/<cwd>/<id>/updates.jsonl` | **not built: filed AJ-E1618 (0.5.4)**, needs the sign-in sitting | the fallback |
| Hermes Agent | not installed | documented: `$HERMES_HOME/state.db`, table `messages` | **not built: filed AJ-E1619 (0.5.4)**, needs the sign-in sitting | the fallback |

No tool keeps nothing: each of the six keeps its turns locally. The fallback ("<title> was busy for N minutes … Open it to see what changed") stays only where the reader isn't built yet, and each of those is filed with its evidence.

## The seam (how a store's turns reach the feed)

A transcript is read by the one turn builder (`conversation_feed::TurnLog`). A store has no lines to build from, so:

1. **The contract** (`crates/juggler-adapter/src/stored_turns.rs`): an adapter whose tool keeps its conversations in a store declares `Capabilities::STORED_TURNS` and answers `ToolTranscripts::stored_turns(link, window)` with `StoredTurns`: each turn's speaker, time, model, words, and calls (tool, line, command, file, folder, search, done, failed, files changed, lines added and removed), plus a stamp (message count and newest change) from `stored_turns_stamp`. `STORED_TURNS` backs `Observes::TURN_ENDS` for the kinds of App whose sessions the store holds (`ToolObserves::backed_by`; the conformance kit holds the declaration inside it).
2. **One reader per store family** (`crates/juggler-adapters/src/common/store_turns.rs`): the OpenCode family (OpenCode's 1.x store and ZCode's fork). It pulls only the fields a turn needs (`json_extract`, never a tool's output), in one read transaction, read-only.
3. **One conversion** (`conversation_feed::stored_feed_turns`): a store's turns become the same `FeedTurn`s a transcript gives, through the same bounds and the same redaction (D-14).
4. **The readers that take a path** (`last_messages::read`, `last_turns::stamp`, `turn_changes`) take a store's link as they take a file (`juggler_adapters::stored_turns`, the same reader the adapters answer with). So the feed's turn ends (`feed::turns`), the turn review (`review::read`), the AI summary (`feed::line::read_at`) and the diff stat (`feed::changes`) read a ZCode or OpenCode conversation with no tool check outside the adapters. The gates are unchanged: the adapter's declaration for that kind of App (`sees_turn_ends`, which now also counts `STORED_TURNS`) and Last messages on.

**Speed** (R6). A read is the newest 600 messages of one session, or every one from a turn's key on when the session grew. `feed::turns` keeps each read by its stamp, as it keeps a transcript's. The stamp is three lookups the store's own indexes answer: the session's message count, its `time_updated`, and its newest part's row. No message row is read for it.

| Measured | Where | Result |
|---|---|---|
| Full read of the window | Fixture session: 2,500 messages, 240 turns in the window (`cargo test -p juggler-adapters --test stored_turns`, debug build) | 5.0 ms |
| Stamp | Same fixture | 0.33 ms |
| The reader's two window queries, structural columns only | Real ZCode store: 175 MB, 43 sessions, the largest 9,450 messages; that session's newest 600 messages and their 1,332 parts | 6.3 ms |
| The stamp's three lookups | Same session | under the shell's 10 ms timer resolution |

- **A first stamp design was dropped.** Its `MAX(time_updated)` over the session's messages took 70.7 ms on that 9,450-message session, because it read every row.
- **Why `session.time_updated` is safe to use.** On all 43 real sessions it is at or after the newest message's and part's `time_updated` (a count; no text read).

**Safe beside the tool.** Every read goes through `common::sqlite::open_tool_store`: read-only; the write-ahead log joined while the tool runs (a reader never blocks a WAL writer, and an uncommitted write isn't read); the file opened `immutable` while the tool is closed (no `-shm` or `-wal` written beside it); a 2-second busy wait, after which the read gives up. Tests: `a_locked_store_is_read_safely_or_not_at_all`, `a_grown_session_is_stamped_anew_and_read_from_its_newest_request`, and conformance check 16 (no byte of the folder changes).

## ZCode

- **Installed:** yes. `~/.zcode/cli/db/db.sqlite` is 175,751,168 bytes, with `db.sqlite-wal` and `db.sqlite-shm` beside it (engine running).
- **Tables** (`sqlite3 -readonly 'file:…?immutable=1' .tables`): `session`, `message`, `part`, `model_usage`, `turn_usage`, `tool_usage`, `todo`, `permission`, `session_entry`, `session_input`, `session_target`, `session_task_link`, `session_runtime_presence`, `session_purge`, `input_history`, `local_setting`, workflow and `dwf_*` tables, `schema_migration`, `zcode_database_identity`.
- **`message`**: `id`, `session_id`, `time_created`, `time_updated`, `data`, `sequence`. It has indexes on `(session_id, time_created, id)` and `(session_id, sequence, …)`. Across the newest 3,000 rows, row order equals creation and `sequence` order within each session: 0 inversions.
- **`message.data` keys** (newest 3,000): `role` (user 728, assistant 2,272), `time {created, completed}`, `semantics {kind, origin, uiVisibility, transcriptVisibility, providerVisibility, source}`, `modelId`, `providerId`, `finish` (`tool-calls` 2,064, `stop` 45, `completed` 26, `length` 1, none 864), `error` (133), `synthetic` (541), `visibility`, `agent`, `mode`, `tokens`, `cost`.
- **Which user messages are the user's.** `semantics.kind` values: `user_prompt` with origin `real_user`, visible (186). Model-only notes are hidden and synthetic: `system_reminder` (several sources), `todo_reminder`, `background_notification`, `compact_summary`. Assistant messages are `assistant_response` (2,246) or `timeline_event` (26, a model switch).
- **`part`**: `id`, `message_id`, `session_id`, `time_created`, `time_updated`, `data`, `sequence`. Part types in the newest 20,000 rows: `tool` 5,230, `step-start` 4,697, `step-finish` 4,473, `reasoning` 3,158, `text` 2,401, `timeline` 30, `compaction` 10, `file` 1. A `text` part has `text`, `time` and sometimes `synthetic`.
- **`tool` parts**: keys `tool`, `callID`, `state {status, input, output, title, metadata, time {start, end}, error, attachments}`. Status: completed 5,890, error 109, running 1.
  - **Tool names:** Claude Code's (`Bash` 4,131, `Read`, `Edit`, `Write`, `WebFetch`, `WebSearch`, `TodoWrite`, `Agent`, …).
  - **Input keys:** `Bash` has `command`, `description`; `Edit` and `Write` have `file_path`; `WebSearch` has `query`; `Agent` has `subagent_type`.
- **A failed command.** Among the newest 4,000 `Bash` parts, 53 have `metadata.providerIsError = true`, and all 53 outputs begin "Exit code" (a character-class count; no text was read). 11 more have status `error`. The reader counts a call as failed for either.
- **Edit line counts:** `Edit` has `metadata.display {additions, deletions, filePath, kind, structuredPatch}` on 368 of 403 calls; `Write` has it on 21 of 237. A call without it counts as files only.
- **Not read:** `cli/rollout/model-io-sess_<id>.jsonl` (3 files). Research `zcode.md` § 126 says these can hold request headers with the sign-in, so they stay unread. The store has everything a turn needs.

## OpenCode

- **On this Mac:** `~/.local/share/opencode/` holds only `log/` and `repos/` (both empty folders, 2026-11-09): no `opencode.db` yet. So the reader was checked against fixtures in OpenCode's own shape, and against ZCode's real store, which is a fork of the same schema. A live check on a lab store is the sign-in sitting's (AJ-E1612 / the lab).
- **Shape read** (OpenCode's message types, `packages/opencode/src/session/message-v2.ts` at 1.x; research `opencode.md` § 4):
  - `message.data`: `role`, `time {created, completed}`, `modelID`, `providerID`, `finish`, `error`.
  - `part.data`: `type` (`text` with `text`, `synthetic`, `ignored`; `tool` with `tool`, `state {status, input, output, metadata, time}`).
  - Tool names are lower case (`bash`, `edit`, `write`, `read`, `glob`, `grep`, `task`, `webfetch`, …), and inputs are camel case (`filePath`).
  - A failed command is bash's `metadata.exit` other than 0, or status `error`.
  - Edit lines come from `metadata.filediff {additions, deletions}`.
- **2.x (AJ-E1620, 0.5.5):** read from OpenCode's source at f993a89d (`packages/core/src/session/sql.ts`, `packages/schema/src/session-message.ts`; no 2.x store on this Mac, 1.19.5 installed).
  - `session_message (id, session_id, type, seq, time_created, time_updated, data)`; `type` and `id` live in the columns only, the rest of the message in `data`.
  - Kinds: `user` (`data.text`), `assistant` (`agent`, `model {id, providerID}`, `content[]`, `finish`, `error`, `time {created, streamed, completed}`), and `synthetic`, `system`, `skill`, `shell` (a user-run command), `compaction`, `idle`, `agent-switched`, `model-switched`, `location-switched`: none of these is a request or an answer.
  - An answer's `content[]` items: `text`, `reasoning`, `tool {id, name, state, time {created, ran, completed}}`; a call and its result are one item. `state.status` is `streaming` (input still a JSON string), `running`, `completed` (`content[]` of text or file) or `error` (`error {type, message}`).
  - The schema gives `state.metadata` no keys: a non-zero `exit` or a `filediff {additions, deletions}` is read only where a tool writes it; else a call is failed only by `error`, and an edit is files only.
  - The reader keys a turn by its first row's `seq`, stamps a session by its rows' count, newest `time_updated` and newest `seq` (a call settling rewrites its row), and refuses an answer whose `content` isn't a list, an item without its `type`, or a request without its words.

## Muse Code

- **Installed:** yes, `~/.local/bin/muse` (build 1.4.25).
- **Where its data is:** `~/.local/share/muse/` holds `session-index.db` (WAL), `sessions/`, `tui-history.jsonl`, `runtime/`, `plugins/` and `skills/`.
- **Turns:** each session is `sessions/YYYY/MM/DD/<uuid>/session.jsonl` (113 files). Beside each are `call_<id>-tool_patch.json` (edit hunks), `call_<id>-bash.txt` (command output) and `session.peer-history.sqlite3`.
- **Record format:** every line is an envelope `{schema_version, sequence, recorded_at, record_type, payload_type, payload, stream, causation_id, durability, payload_schema_version, id}`. For `payload_type = runtime.session`, the fact is selected by `payload.event.kind`. Counts across all 113 files:
  - **Requests:** `runtime.user_intent.accepted` (25), with `model_messages[].content`, `surface`, `semantic_kind {kind}`.
  - **Replies:** `assistant_message_committed` (24), with `text`, `message_id`.
  - **Calls:** `assistant_tool_calls_committed` (953), with `tool_calls[] {id, call_id, name, args}`.
  - **Results:** `tool_result_batch_committed` (953), with `results[] {tool_call_id, tool_call_index, text}`.
  - **Edits:** `tool_output_ref` (252), with `output_ref {kind, path, byte_len, patch_summary}`. The `patch_summary` gives files, added and removed.
  - **Turn ends:** `terminal` (128), with `terminal`, `turn_duration_ms`, `reason`.
- **The open question: a command's exit.** A result's exit status is not a field: it lives inside the result's free `text`. Of 1,363 results, 523 begin with a JSON object. None has a plain "Exit code: N" line (an anchored regex count; no text was read).
- **Why not built in 0.5.3:** this is a new transcript format (an event envelope, eight event kinds, calls joined to results by id, edits in side files), and "failed command" can't be read without settling the exit status. That is more than a small reader.
- **Filed:** AJ-E1616 (0.5.4), with this evidence. The adapter reads only `session-index.db` today (`muse_sessions.rs`), and its conversation link already points at `session.jsonl`.

### Built in 0.5.4 (AJ-E1616)

- **Reader:** `crates/juggler-adapters/src/muse_turns.rs`, one more store behind the seam's `TurnStore` (`stored_turns.rs`). The link stays `<data>/session-index.db#<id>`; the index row's `session_log_path` names the log, opened only inside `<data>/sessions` and only as `session.jsonl`. Read-only: the index through `open_tool_store`, the log by `File::open`, nothing written beside either.
- **Checked on Muse's own output (2026-11-30).** Muse Code 1.4.25 (`muse-bin-1.4.25-R9361.1`) ran `muse serve --provider echo` in a throwaway home (every XDG root and `HOME` inside it, `MUSE_NO_AUTO_UPDATE=1`, `TBH_DISABLE_TELEMETRY=1`, `TBH_CREDENTIAL_BACKEND=file`) under `sandbox-exec` (outbound network to anything but localhost denied, the Keychain's services denied, no write under `/Users`), two turns sent over MSP. Its log is vendored, with the 4 lines that carried the throwaway home's path left out: `crates/juggler-adapters/tests/muse_fixture/logs/echo-two-turns-1.4.25.jsonl`. It confirms the envelope; `runtime.user_intent.accepted` as its own `payload_type` (not a `runtime.session` event), with `surface: main` and `semantic_kind.kind: chat`; `assistant_message_committed {message_id, response_id, text}` and `terminal {terminal, reason, turn_duration_ms, …}` under `runtime.session` with `payload.kind: run`; a first line that is a `retained_frame` (frame schema 1) whose children carry envelopes as `record_json`; and `payload_schema_version` 2 on records not read (`model_request_configured`, `session_start_intake_v4`), so the gate is per record kind read.
- **The tools (1.4.25's own toolset, from the lab log's `model_request_configured.toolset.active_tools`):** `read_file`, `search`, `write_file`, `edit_file`, `bash`, `bash_input`, `web_fetch`, `web_search`, `write_todos`, `request_user_input`, `workflow`, memory, goal, cron and work tools. Argument names from the binary's own structs: `ReadFileArgs`/`WriteArgs`/`EditArgs` take `path`; `SearchArgs` `pattern`, `paths`; `WebFetchInput` `url`; `WebSearchInput` `query`; Meta's SDK transcripts show `shell {command}` and `write_file {path}` with `args` as a JSON text.
- **The binary's own record types** (`strings`, no run): `ToolCall` (4 fields), `ToolResultBatchCommitted {batch_id, results, last_primary}` and `ToolResultBatchEntry {tool_call_id, tool_call_index, …}`, `ToolOutputRef {id, kind, uri, media_type, byte_len, digest, path, patch_summary}`, `ToolPatchSummary {files, added, removed}`; `tool_output_ref` is a task lifecycle event (`payload.kind: task`).
- **Not read from Muse's own output yet:** calls, results and patch refs (an echo turn makes none). A lab Muse against a local stand-in endpoint (`muse exec --base-url http://127.0.0.1:…`, a made-up key) stopped at its model catalog (`/muse-code/models`, whose answer's shape isn't public; a settings `model_catalog` row was dropped as "profile does not match session"), so no model-driven turn ran. Their records are built from the key names above, and the reader accepts `args` as a JSON text or an object, a call id as `id` or `call_id`, and `patch_summary.files` as a count or a list. A live turn with calls is the sign-in sitting's (AJ-E1612).
- **A command's exit (R2):** still not settled: the result's free text is never read, so no Muse command is called failed, and a finished call's outcome is `unknown` (`StoredCall::outcome_unknown`, the step's result kind `unknown`): a test run then says neither passed nor failed, and the tests fact comes only from the words, as for a piped run (H23).
- **Speed:** a 10,000-line, 6.5 MB fixture log (2,000 turns): the newest window (600 requests, replies and call batches; 400 turns) read in 29.6 ms and stamped in 0.4 ms (debug build, `cargo test -p juggler-adapters --test muse_turns`).

## Kimi Code

- **On this Mac:** `~/.kimi-code/` holds only `bin/kimi` and a 7-byte `region` file. There is no `session_index.jsonl`, `sessions/` or `locks/`: no session was ever run here. `~/.kimi` doesn't exist.
- **Documented storage:** research `capabilities/kimi-grok.md` § 4, from Kimi Code's MIT source (`packages/agent-core-v2/docs/wire-manifest.d.ts`, protocol 1.5).
  - `session_index.jsonl`, `sessions/<workDirKey>/<id>/state.json`, and `agents/<agent>/wire.jsonl`.
  - `wire.jsonl` is a metadata line, then `{type, …payload, time}` records of 67 types.
  - Records the repo already names: `turn.prompt`, `turn.ended` (completed, cancelled, failed, blocked), `context.append_message` and `usage.record`.
- **What the adapter reads:** `kimi_sessions/wire.rs` tail-reads `wire.jsonl` for live state and usage, and keeps no text.
- **What's missing:** the records for tool calls, their results, shell exits and file edits are not named in the repo yet.
- **Filed:** AJ-E1617 (0.5.4). Read those records' shapes from the manifest, and capture one tool-using lab session at the sign-in sitting.

## Grok Build

- **On this Mac:** `~/.grok/` holds `bin/`, `downloads/`, `docs/user-guide/`, `config.toml`, `skills/`, `logs/unified.jsonl` (5 diagnostic lines, keys `ctx, lvl, msg, pid, src, ts`) and `memtrace/`. The sign-in files `auth.json` and `agent_id` were looked at by name only. There is no `~/.grok/sessions/`: no session was ever run here.
- **Documented storage:** the vendor's own installed guide, `~/.grok/docs/user-guide/17-sessions.md`.
  - The folder is `~/.grok/sessions/<url-encoded cwd>/<session id>/`, holding `summary.json`, `updates.jsonl`, `chat_history.jsonl`, `signals.json`, `plan.json` and `rewind_points.jsonl`.
  - The guide calls `updates.jsonl` "the authoritative conversation log": ACP session updates, conversation and tool calls.
- **What the adapter reads:** `grok_sessions.rs` reads `summary.json`. Its tail check of `updates.jsonl` reads only update names: `user_message_chunk`, `agent_message_chunk`, `tool_call`, `tool_call_update`, `turn_completed`.
- **Filed:** AJ-E1618 (0.5.4). Read ACP's `tool_call` and `tool_call_update` fields (status, content, diffs) on a lab session at the sign-in sitting.

## Hermes Agent

- **On this Mac:** not installed. There is no `~/.hermes`, no binary, and nothing under `~/.config`, `~/.local/share` or `~/Library/Application Support`.
- **Documented storage:** research `hermes.md` § 4 and § 10.3, and `hermes_sessions.rs`.
  - One SQLite store, `$HERMES_HOME/state.db` (WAL).
  - `sessions` has the session's metadata.
  - `messages` has `role`, `content`, `timestamp`, and (`capabilities/hermes-muse.md`) `tool_calls` and `message_uid`.
  - The schema version is 33 in the adapter and 31 in one research note.
- **Not known:** whether a call's result, exit code or edit is stored, and the `tool_calls` JSON shape.
- **Filed:** AJ-E1619 (0.5.4), for the sign-in sitting. Install it in a lab profile, run one tool-using session, and read the `messages` structure.
