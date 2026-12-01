# Evidence manifest — AJ-E1616

Task: `docs/tasks/E16-more-tools.md` AJ-E1616, Muse Code's turns from its
session logs, for Home's feed, the turn review and the AI summary (filed
by AJ-E3705 Part C). Status: **IN-PROGRESS**: R1 and R3 pass on fixtures
and on Muse 1.4.25's own log of an echo session; R2 (a command's exit) is
PENDING, so no Muse command is called failed and a test run's result is
unknown; the live check and the screen capture wait on the sign-in
sitting (AJ-E1612) and a walk.

## Basis

- Research: `docs/research/tool-turn-history.md` § Muse Code (key names
  and counts of 113 real logs, from AJ-E3705 Part C) and its new
  subsection "Built in 0.5.4 (AJ-E1616)".
- **Muse's own output.** Muse Code 1.4.25 (`~/.local/bin/muse-bin-1.4.25-R9361.1`)
  ran `muse serve --provider echo` (no account, no model, no prompt to
  Meta) in a throwaway home inside this session's scratch folder: `HOME`
  and `XDG_CONFIG/DATA/STATE/CACHE_HOME` inside it, `MUSE_NO_AUTO_UPDATE=1`,
  `TBH_DISABLE_TELEMETRY=1`, `TBH_CREDENTIAL_BACKEND=file`, under
  `sandbox-exec` (outbound network to anything but localhost denied, the
  Keychain's mach services denied, no file write under `/Users`). Two
  turns were sent over MSP. Its `session.jsonl` is vendored with the 4
  lines that carried the throwaway home's path left out:
  `crates/juggler-adapters/tests/muse_fixture/logs/echo-two-turns-1.4.25.jsonl`
  (scanned: no path, user or host value in it). The throwaway home was
  deleted after; nothing was left running (`pgrep -fl muse-bin` empty).
- **The installed binary, read only.** `strings` of `muse-bin-1.4.25-R9361.1`
  for its record and argument types (`ToolCall`, `ToolResultBatchEntry`,
  `ToolOutputRef`, `ToolPatchSummary`, `ReadFileArgs`, `WriteArgs`,
  `EditArgs`, `SearchArgs`, `WebFetchInput`, `WebSearchInput`); the lab
  log's own toolset for 1.4.25's tool names; Meta's MIT SDK transcripts
  (`tests/muse_fixture/transcripts/`) for `shell {command}` and `args` as
  a JSON text.
- **No real Muse log was read** in this task: not the maintainer's
  `~/.local/share/muse/sessions/`, not its index (the brief's rule).
- **What isn't from Muse's own output.** Calls, results and patch refs:
  an echo turn makes none, and a lab Muse pointed at a local stand-in
  endpoint (`muse exec --base-url http://127.0.0.1:…`, a made-up key, the
  same sandbox) stopped at its model catalog (`GET /muse-code/models`,
  answer shape not public; a settings `model_catalog` row was dropped as
  "profile does not match session"). Their fixtures follow the research's
  key names and the binary's record types, with every value made up, and
  the reader accepts the variants those leave open (`args` as text or an
  object, a call id as `id` or `call_id`, `patch_summary.files` a count
  or a list).

## Where it is read (read-only)

- The link stays `<data>/session-index.db#<id>` (`muse_sessions::session_ref`),
  `<data>` = `$XDG_DATA_HOME/muse` of the account (`~/.local/share/muse`
  for the user's own).
- The index: `common::sqlite::open_tool_store` (read-only, the WAL joined
  while Muse runs, `immutable` while it doesn't), its format checked
  (`muse_sessions::format_check`), one row's `session_log_path`.
- The log: `<data>/sessions/YYYY/MM/DD/<id>/session.jsonl`, opened by
  `File::open` only when its canonical path is inside `<data>/sessions`
  and named `session.jsonl`; read from its end. The side files beside it
  (`call_<id>-tool_patch.json`, `call_<id>-bash.txt`,
  `session.peer-history.sqlite3`) are not opened: a patch file's name is
  used only to join its summary to its call.
- A result's free text is never read.

## Requirements

| R | Claim | Verdict | Proof |
|---|---|---|---|
| R1 | Read `session.jsonl` read-only from the end: requests (`runtime.user_intent.accepted`), replies (`assistant_message_committed`), calls (`assistant_tool_calls_committed`) joined to results (`tool_result_batch_committed`) by id, edits' lines (`tool_output_ref.output_ref.patch_summary`), turn ends (`terminal`); gated on `schema_version` and `payload_schema_version`, another shape refused whole | PASS | `crates/juggler-adapters/src/muse_turns.rs`. Tests (`cargo test -p juggler-adapters --test muse_turns`, 8 pass; `--lib muse_turns`, 2 pass): `muses_own_log_of_two_echo_turns_is_two_requests_and_two_replies` (Muse's own log: the frame read through, keys at line starts, the answer ending at its `terminal`); `each_record_kind_becomes_the_turns_words_calls_and_changes` (a request, three calls joined to their results, an edit's 4/1 lines from its patch summary joined by its patch file's name, the reply; a reminder on another surface no request; the diff stat by the record's path); `another_shape_is_refused_whole_and_records_not_read_pass` (a read kind in schema 2, an envelope in schema 2, a non-JSON line: refused; `model_request_configured` in schema 2, as 1.4.25 writes it: passes; a line still being written waits); `a_log_outside_muses_sessions_folder_is_never_opened`; `a_read_is_stamped_and_a_grown_log_is_read_from_its_newest_request` (`From`/`Before` windows keep the keys); `lines_are_read_back_whole_and_a_line_being_written_waits` |
| R2 | A command's exit settled before "failed" is claimed; until then no command is called failed | PENDING (the claim's own fallback holds: PASS) | The exit's shape needs a lab log with a model-driven `bash` call (the sign-in sitting, AJ-E1612, or a lab provider); the real logs weren't read (the brief). Meanwhile no Muse call is failed and each finished one's outcome is `unknown` (`StoredCall::outcome_unknown` → step result kind `unknown`), so a test run says neither passed nor failed: `review::turn::runs_of` treats it as a piped run's (H23), the words decide. Tests: `muse_turns::each_record_kind…` (`!failed && outcome_unknown`); app `feed::turns::muse_tests::a_muse_sessions_turns_have_their_facts_as_a_transcripts_do` (commands 1, failed 0, test runs 1, tests `None` when the words don't say) |
| R3 | Through the seam: `stored_turns`, the turn ends declared only for what it reads; conformance check 16; a fixture of each record kind | PASS | `stored_turns::TurnStore` (the seam now takes a store of any shape; the `OpenCode` family and Muse's logs behind it, no tool check outside the adapters); `MuseAdapter` declares `Capabilities::STORED_TURNS` and answers `stored_turns`/`stored_turns_stamp`; its `observes` stays `TERMINAL_TURNS` (inside `ToolObserves::backed_by`). Tests: conformance `muse_code::reads_stored_turns_honestly` (check 16: read-only, stamped, the shared reader agrees) and the rest of Muse's kit; `muse_turns::the_adapter_declares_the_turns_it_reads`; fixture records of each kind in `tests/muse_fixture/mod.rs` (`request`, `reply`, `calls`, `results`, `patch_ref`, `terminal`, `request_as`, `run_event_v`) beside Muse's own log |
| Feed | Muse sessions' finished turns give the facts the Claude Code reader gives (request, what it said, commands, tests, tools, failure) | PASS (on fixtures) | App tests (`cargo test -p juggler-app --lib feed::turns::muse_tests`): `a_muse_sessions_turns_have_their_facts_as_a_transcripts_do` (request, said, tools `edit_file`×1 `bash`×1, commands, the question), `a_muse_session_is_turn_posts_with_their_facts_and_diff_stat` (two `finished` posts, `turn_ends`, provider `muse-code`, diff stat `src/cart.rs` +4 −1), `the_review_and_the_summary_read_a_muse_turn_too` (the review shown, the summary's reading) |
| Perf | As AJ-E3705 R6: from the end, kept by the stamp, 250 ms a page | PASS | `muse_turns::a_long_log_is_read_from_its_end_within_the_budget`: a 10,000-line 6.5 MB log (2,000 turns), newest window (600 counted records, 400 turns) read in 29.6 ms, stamp (one `stat` and one index row) 0.4 ms, debug build, 2026-11-30. The stamp is the log's length and change time, so `feed::turns` keeps a read until the log grows |
| Live | A lab session's posts | PENDING | Muse has no lab sign-in; the live turn with calls waits on AJ-E1612's sitting |
| Visual | The feed with a Muse post, both themes | PENDING | No new UI: a Muse post renders as every tool's. The capture (a gallery fixture or the lab walk) is the walk batch's, after the live check |

## Gates

- `just keep-going verify-static`: see the hand-back of this task's commit.
- No real Muse log, index or sign-in was read; the lab's throwaway home
  was deleted.
