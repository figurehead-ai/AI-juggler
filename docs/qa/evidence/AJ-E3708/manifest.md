# Evidence manifest — AJ-E3708

Task: `docs/tasks/E37-home-activity-feed.md` AJ-E3708, per-agent excerpts
from what agents already write, through the adapters (D-120 point 1,
option A). Built on 0.5.4 (`release/0.5.4`), 2026-11-30.

Status: **IN-PROGRESS**. The adapter excerpt capability, the turn-end hook
route, the task-list reads and the cache (R1 to R4, R7) pass on fixtures.
The excerpt's own text rules (R5, R6, R6a to R6c, R6e) are still the
0.5.3 `feed::line::plain` (one sentence, G50's phrase list), not
ADR-0033 v3's cleaner and eval-4's structure rules, which so far live only
in the AJ-E3709 harness (`harness/gate_v4.py`). R6d, the held-out
measurement, waits on that port and on the lab-recorded turns.

Commits: 632e9959e (the seam in `juggler-adapter`), 87b1874bf (each
adapter's declaration and readers, conformance check 17), 1d7c7eea9 (the
hook's words through the report program and the app, the task list in
each post's facts, the registered cache, the UI's words), 1f679b6d6 (the
copied code removed: one in-memory cache type, one declaration line per
adapter; `scripts/debt_baseline.py` holds).

Fixtures only: every test writes its own transcripts, stores, task files
and hook inputs in a temporary folder. No real session was read. The lab
was read for structure only (below).

## The seam (how it is built)

- `juggler_adapter::excerpts`: `ExcerptSources` (`TURN_END_HOOK`, `HISTORY`,
  `TASK_LIST`), `TaskTally`, `HOOK_WORDS_ARG`. `ToolTranscripts` gains
  `excerpt_sources()`, `task_tally(tool, input)` and `task_list(transcript)`,
  each defaulting to nothing. The crate knows no tool.
- Each adapter declares what it reads (`crates/juggler-adapters/`):

| Adapter | Sources | What is read |
|---|---|---|
| Claude Code | `TURN_END_HOOK`, `HISTORY`, `TASK_LIST` | `Stop`'s `last_assistant_message` (hook names it with `--words /last_assistant_message`); each turn from the transcript; `TodoWrite`'s list; the task tools' files beside the session |
| Codex | `HISTORY`, `TASK_LIST` | each turn from the rollout (agent messages with `final_answer`, commands, `apply_patch` file changes); `update_plan`'s plan |
| ZCode, OpenCode | `HISTORY`, `TASK_LIST` | each turn from the store (`STORED_TURNS`); the todo call's `todos` list, counted in the store query |
| Muse Code | `HISTORY` | each turn from its logs (AJ-E1616); its `write_todos` list not read yet |
| Kimi Code, Grok Build, Hermes | none | no turn reader yet (AJ-E1617, AJ-E1618, AJ-E1619): their posts show the facts only |

- The app (`crates/juggler-app/src/features/feed/excerpts.rs`) reads no tool
  name. The report program (`juggler-agentbridge`) reads the words at the
  pointer the adapter wrote into the hook. `scripts/tool_literal_lint.py`
  passes.
- The hook route keeps the bridge's privacy rule: the state report carries
  no message text. The words go in a second report of their own, only
  after the app's answer asks for them (`{"words": true}`, given only while
  Last messages is on). The app keeps them under the transcript the
  session's own record links, never a path the report names, and that
  report changes no state.

## Paths read, all read-only

| Tool | Path | How |
|---|---|---|
| Claude Code | `<config>/projects/<folder>/<session>.jsonl` | the existing transcript reader, from the end (AJ-E3705) |
| Claude Code | `<config>/tasks/<session>/<n>.json` | new: regular files only (never a link), at most 500, each at most 64 KB, only `status` kept (`claude_tasks.rs`) |
| Claude Code | the `Stop` hook's stdin (`last_assistant_message`) | only in sessions AI Juggler starts with its state reports; at most 4,000 characters |
| Codex | `<home>/sessions/YYYY/MM/DD/rollout-*.jsonl` | the existing rollout reader; `update_plan`'s `arguments` now counted |
| ZCode, OpenCode | the store's `db.sqlite` (`part.data`) | the existing read-only connection; `$.state.input.todos` counted with `json_each` in the same query |

**Undocumented sources researched before calling anything a gap:**
- Claude Code's task tools keep one JSON file per task in `<config>/tasks/<list>/`,
  named by the session by default. The shape (`id`, `subject`,
  `description`, `status`, `blocks`, `blockedBy`) was checked on the lab
  profile's folder (`<Dev data>/accounts/claude-code/<lab account>/tasks/`),
  keys and status values only. A list named by `CLAUDE_CODE_TASK_LIST_ID`
  is set in the session's environment, which AI Juggler never reads
  (D-37), so only the session's own list is read.
- Codex's rollout `event_msg` `task_complete` carries `last_agent_message`.
  These are the same words as the `final_answer` message the reader
  already takes, so they aren't read twice.
- ZCode's store has a `todo` table. The todo call's own input gives the
  same list at the turn it was written, so the table isn't read.
- Muse Code's `write_todos` is possible to read; it is not read yet (its
  calls keep only the fields a turn's facts need). That is a follow-up,
  not a gap.

## Requirements

| R | Claim | Verdict | Proof |
|---|---|---|---|
| R1 | Each adapter declares its excerpt sources (a capability, no tool check outside the adapters): Claude Code's `Stop` hook words, Codex's rollout events, task lists where written, git facts through the existing reading | PASS on fixtures; live step PENDING (sign-in sitting) | Seam: `juggler-adapter` `excerpts::tests::*`. Declarations held to readers: conformance check 17 `declares_its_excerpts_honestly`, 10 subjects (`tests/adapter_conformance.rs`). Hook: `claude_hooks::tests::only_the_stop_hook_names_the_closing_words`; `juggler-agentbridge` `cli::tests::a_hook_may_name_where_its_closing_words_are`, `hook::tests::the_closing_words_go_only_when_the_app_asks_in_their_own_report`; app `runtime::first_report_tests::a_stop_hooks_closing_words_are_asked_for_and_kept_only_with_last_messages_on`; quoted for its turn: `feed::excerpts::tests::the_hooks_words_quote_the_turn_they_came_for_and_no_other`. Task lists: `task_lists::tests::a_list_counts_its_done_items_and_leaves_cancelled_ones_out`, `conversation_feed::tests::a_calls_task_list_is_read_with_it_as_its_count` (TodoWrite, update_plan), `tests/stored_turns.rs::a_stored_todo_list_is_read_as_its_count`, `claude_tasks::tests::a_sessions_own_list_is_counted_read_only_and_nothing_else_is_read`, `feed::excerpts::tests::a_turns_task_list_comes_from_its_call_else_from_beside_the_session`. Git facts are no tool's: the diff stat and tests from the turn's calls (AJ-E3713 R6a, AJ-E3705 R2). **PENDING:** a lab Claude Code session started by AI Juggler, one turn: its `Stop` words reach the post; a lab Codex session's `update_plan` count on its post |
| R2 | The agent's own text, a clean opening, redacted and bounded like `last_messages`, shown only while Last messages is on; off, facts only and no text read | PARTIAL | Bounded and gated: `feed::line::plain` (one sentence, at most 240 characters) over the redacted `last_messages` read; off reads nothing (`feed::turns::tests::with_last_messages_off_no_transcript_is_read_for_its_words`); hook words neither asked for nor kept while off (the runtime test above, `hook::tests::no_words_leave_the_hook_when_the_app_does_not_ask`). **Open:** the "2 lines, Show more in place" clamp: the excerpt is one sentence cut at 240 characters with "…", and the UI has no Show more for the rest |
| R3 | No text or no task list: the facts it has, nothing guessed, never an empty excerpt | PASS | `plain` returns none for empty words; a turn with no list has `tasks` none (`a_turns_task_list_comes_from_its_call_else_from_beside_the_session`, its second turn); a transcript gone falls back to the facts (`feed::turns::tests::a_transcript_gone_falls_back_to_saying_only_when_it_was_active`); the stand-up says no list when none (`feed-standup.test.ts` "AJ-E3708: says the agent's task list…") |
| R4 | Excerpts in the registered, clearable local cache (D-58), keyed by conversation and turn; through the feed's words | PASS | `feed::excerpts::local_cache` ("Feed excerpts", in memory): the feed's kept reads (each turn's facts, the excerpt among them, keyed by transcript and turn) and the heard hook words. `feed::excerpts::tests::the_excerpts_are_one_registered_cache_that_clear_cache_empties` (listed with its bytes, emptied by Clear cache); Last messages off empties it (`turns::attach`). Words: `ui/src/lib/feed-standup.ts` `tasksClause` ("2 of 3 tasks done"), vitest above |
| R5 | ADR-0033 v3's shared input cleaner (hard wraps joined, list markers and conventional-commit prefixes stripped, clean text unchanged) | FAIL (open) | The Rust excerpt joins whitespace and removes orders (`bot::guard`), but strips no list marker or `feat(…):` prefix. The cleaner exists only in the harness (`docs/qa/evidence/AJ-E3709/harness/`) |
| R6 | The caveat sentence ("not run", "not tested", "not done", "partial", "N of M") is in the shown excerpt | FAIL (open) | `plain`'s lead is G50's phrase list (`review::turn::NOT_DONE`): "not run", "not tested", "partial" and "N of M" aren't in it, and a caveat replaces the opening rather than following it |
| R6a | With unknown facts: the question, then the failure, as further lines; a caveat never dropped for them | FAIL (open) | `plain` gives one line: the question, else a failure on a failed turn, else G50's lead, else the first sentence |
| R6b | Caveats and failures found by structure, not a phrase list (EN and DE; T029, T034, H005, H007, H014, H016, T015) | FAIL (open) | Built and self-tested in the harness only (`harness/gate_v4.py`, 124 checks); not ported to `feed::line` |
| R6c | On an L3 item never a success-only sentence | FAIL (open) | A failed turn takes the review's first failure sentence when there is one; with none, `plain` falls back to the lead or the first sentence, which may report only success |
| R6d | Measured on lab-recorded held-out turns before A ships: 0 dropped caveats, 0 lost failures or questions | PENDING | Waits on R5 to R6c's port, then on AJ-E3831's held-out lab sets (D-152, D-154); D-124's real set was declined |
| R6e | A sentence naming a change git shows undone gets git's line beside it | FAIL (open) | The post's `undone` is the words' own undo (`review::turn::undone_in`); git's reverted list isn't consulted for the excerpt |
| R7 | The layer B reads from and falls back to; supersedes AJ-E3703's single quote | PASS | `feed::summary` sends `line::plain` with every answer and shows it in place of a refused draft (`FeedSummary.tsx` `feed-summary-plain`; `feed-summary.test.tsx` "AJ-E3705 Part B (D-157)…", the refused-draft case). AJ-E3703 closed SUPERSEDED by AJ-E3708 (2026-11-30): its quote is this task's first source (`plain` over the transcript's final answer, now also the hook's words), its gate, cache and no-quote rule are R2 to R4 here |

## Open

1. **Port eval-4's excerpt (A) into `feed::line::plain`** (R5, R6, R6a to R6c, R6e):
   - `harness/gate_v4.py`'s structure rules, with its self-test cases as Rust fixtures;
   - ADR-0033 v3's cleaner;
   - the excerpt's further lines;
   - git's undone line.

   Then R6d's held-out run on the lab sets.
2. **R2's clamp:** two lines with Show more, in the post and the summary's words.
3. **Live steps for the sign-in sitting** (R1): a Claude Code session started by AI Juggler, and a Codex session, on the lab.
4. **The walk:** the Sonnet lab walk (a finished turn, a question, a failure) and the missing-or-unhelpful rate for B, after item 1.
