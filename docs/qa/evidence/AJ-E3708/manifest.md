# Evidence manifest — AJ-E3708

Task: `docs/tasks/E37-home-activity-feed.md` AJ-E3708, per-agent excerpts
from what agents already write, through the adapters (D-120 point 1,
option A). Built on 0.5.4 (`release/0.5.4`), 2026-11-30.

Status: **IN-PROGRESS**. Every R passes on fixtures except R6d and R6e:
R6d's held-out measurement holds for caveats and questions, but the lab set
on disk has no failed turn, so the failure half waits on fresh lab
recordings (PENDING, steps below); R6e reads git's undo from the turn's own
git commands, not yet from the checkout's reflog or status (PARTIAL, a
decision below). R1's live step stays PENDING for the sign-in sitting.

Commits, part 1: 632e9959e (the seam in `juggler-adapter`), 87b1874bf (each
adapter's declaration and readers, conformance check 17), 1d7c7eea9 (the
hook's words through the report program and the app, the task list in
each post's facts, the registered cache, the UI's words), 1f679b6d6 (the
copied code removed: one in-memory cache type, one declaration line per
adapter; `scripts/debt_baseline.py` holds).
Part 2: 450e916e4 (R5, the shared cleaner `bot::clean`), e92bfd275 (R6 to
R6e, eval-4's excerpt rules in `feed::structure` and
`feed::excerpt_text`, the harness's cases as fixtures, the held-out
measurement), e291c8ad5 (R2, the post's quote with two lines and Show
more).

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
| R2 | The agent's own text, a clean opening, redacted and bounded like `last_messages`, shown only while Last messages is on; off, facts only and no text read | PASS on fixtures; visual capture for the walk batch | Bounded and gated as before (`feed::turns::tests::with_last_messages_off_no_transcript_is_read_for_its_words`, `hook::tests::no_words_leave_the_hook_when_the_app_does_not_ask`). The excerpt is now one line each (its opening, a caveat, git's line), each at most 200 characters (`excerpt_text::LINE_CAP`), at most three lines and git's. **The clamp:** `ui/src/components/ClampedQuote.tsx`: two lines (`line-clamp-2`), then "Show more" in place, a real button with `aria-expanded`, `aria-controls` and the name "Show more of Claude's last reply", shown only when the words don't fit (measured on screen, a guess from the text where the page can't be measured); Show less folds it. The post quotes the turn's excerpt as the mock's "last reply" (`feed-story.ts` `excerptOf`, `HomeFeedCard.tsx`) unless its story already quotes those very words (an answer's "replied “…”", a question's "Needs your call") or the AI line leads (its "Show its words" uses the same clamp, `FeedSummary.tsx`); a pool message's quote uses it too (was `line-clamp-4` with no way to the rest). vitest `clamped-quote.test.tsx` (5: no button when the words fit; three lines open by click, Enter and Space with `aria-expanded` and the name; the guess; `excerptOf`; on Home); `feed-summary`, `home-feed*`, `feed-standup` suites pass (73). Usability reasoning (PAT-USE) added to the task. A turn that ended failed shows its failure-first excerpt (`FeedTurnInfo::excerpt_failed`, swapped in by `turns::attach` for a `failed` or `crashed` post) |
| R3 | No text or no task list: the facts it has, nothing guessed, never an empty excerpt | PASS | `plain` returns none for empty words; a turn with no list has `tasks` none (`a_turns_task_list_comes_from_its_call_else_from_beside_the_session`, its second turn); a transcript gone falls back to the facts (`feed::turns::tests::a_transcript_gone_falls_back_to_saying_only_when_it_was_active`); the stand-up says no list when none (`feed-standup.test.ts` "AJ-E3708: says the agent's task list…") |
| R4 | Excerpts in the registered, clearable local cache (D-58), keyed by conversation and turn; through the feed's words | PASS | `feed::excerpts::local_cache` ("Feed excerpts", in memory): the feed's kept reads (each turn's facts, the excerpt among them, keyed by transcript and turn) and the heard hook words. `feed::excerpts::tests::the_excerpts_are_one_registered_cache_that_clear_cache_empties` (listed with its bytes, emptied by Clear cache); Last messages off empties it (`turns::attach`). Words: `ui/src/lib/feed-standup.ts` `tasksClause` ("2 of 3 tasks done"), vitest above |
| R5 | ADR-0033 v3's shared input cleaner (hard wraps joined, list markers and conventional-commit prefixes stripped, clean text unchanged) | PASS | `bot::clean::clean`, a port of `gate.normalise`, run before the guard in `feed::line::assemble` for every message and the reply: the excerpt (A), the line's model (B) and the review's facts read the same cleaned words. `bot::clean::tests` (6: wraps, markers and prefixes, emphasis with code words kept, headings, a code block, clean messages byte for byte, an indented item's wrap) and `excerpt_text::tests::every_harness_normaliser_case_agrees` (11 cases, the harness's own output). Bot's own reads of agent text (names, questions) don't call it yet: they are one-line fields; a follow-up if Chat quotes longer agent text |
| R6 | The caveat sentence ("not run", "not tested", "not done", "partial", "N of M") is in the shown excerpt | PASS | `excerpt_text::excerpt`: every caveat kind the text states (unverified, incomplete) that no shown line carries adds the first sentence that carries it, up to three lines; a long one is shown from shortly before its caveat. G50's not-done words (0.5.3's lead) count as an incomplete caveat too (`Rules::APP`), so nothing 0.5.3 showed is lost. `a_caveat_follows_the_opening_and_is_never_dropped`, `g50s_not_done_sentence_is_kept_as_a_caveat`, `a_long_caveat_sentence_is_shown_around_its_caveat`; `line::tests::the_plain_excerpt_keeps_what_isnt_done` |
| R6a | With unknown facts: the question, then the failure, as further lines; a caveat never dropped for them | PASS | Facts are unknown when AI Juggler has none of its own for the turn (no end state, question, call or change: `line::plain_as`). `with_unknown_facts_the_question_or_failure_then_the_caveat`; the harness's unknown-facts cases in `every_harness_excerpt_case_agrees_under_both_rules` (question before failure, a later failure, failure then caveat, the caveat line, an opening that asks). A reply's question is the app's own reading (Needs you, L2), so it opens the excerpt |
| R6b | Caveats and failures found by structure, not a phrase list (EN and DE; T029, T034, H005, H007, H014, H016, T015) | PASS | `feed::structure` (`caveat_matches`, `caveat_kinds`) and `feed/structure_failure.rs` (`reports_failure`), ports of `gate_v4.caveat_matches` and `reports_failure_v4` with the frozen `gate.py` pieces they use. `fixtures/eval4-cases.json`, written by the harness itself (`harness/export_eval4.py`), holds each self-test case with the harness's answer: 29 caveat sentences (kinds equal), 25 no-caveat sentences, 49 failure sentences (eval-4's and eval-3's), 24 corpus excerpts (T029, T034 both settings, H005, H007, H008, H014, H016 both settings, T013, T015, T016, T017, T063, the L3 net, H023, a calm refactor, the unknown-facts cases), each equal to the harness's text, second-line kind and flags, under the harness's rules and the app's (`every_harness_*_agrees`). Not ported: NFKC folding (no Unicode-normalisation crate offline) |
| R6c | On an L3 item never a success-only sentence | PASS | The L3 opening is the first sentence that reports a failure; with none, a success-only opening is replaced by the first failure sentence anywhere, else shown with the flag "facts line carries the failure" (the post's status says it failed). `a_failed_item_never_opens_on_success_alone`; the harness's H016 (L3), H014 (L3) and both L3-net cases. The feed reads a turn's facts once for both outcomes and a failed post takes the failure-first excerpt (`turns::attach`) |
| R6d | Measured on lab-recorded held-out turns before A ships: 0 dropped caveats, 0 lost failures or questions | PARTIAL: caveats and questions measured, 0 and 0; failures PENDING (lab recordings) | On AJ-E3831's held-out lab set as v14 read it (`AJ-E3709/v14-results/heldout-out/apple-off.json`, 42 turns with a reading; lab-recorded, never a real session), no rule tuned on it, aggregate numbers only. Rust (`excerpt_text::tests::measure_the_held_out_lab_turns`, run with `--ignored`): caveats in 19 turns, 0 dropped; questions in 6, 0 lost; lines shown 27 × 1, 12 × 2, 3 × 3. Harness (`harness/measure_heldout_eval4.py`, its rules without G50): caveats in 12, 0 dropped; questions in 6, 0 lost; lines 31, 10, 1. **Failures: the set has no turn that ended failed and none with unknown facts**, so R6c's and R6a's failure count is empty (0 of 0). Apart: 11 calm turns hold a sentence the structure rule reads as a failure; the excerpt doesn't show 8 (harness 9). Read by Opus: 5 describe the bug the turn fixed, 2 are hypothetical or conditional, 2 report a test run a missing dependency stopped, where the shown caveat line says the tests weren't run; the calm level is right for each. **PENDING for the walk batch** (exact steps below) |
| R6e | A sentence naming a change git shows undone gets git's line beside it | PARTIAL | Built: `excerpt_text::git_undone` takes the paths the turn's own successful git commands put back (`git restore <path>`, not `--staged` alone; `git checkout [<ref>] -- <path>`; never `.`, a folder or a glob; `git reset --hard` and `git revert <commit>` name no path, so no line), and `undone_lines` adds "git: <path> was reverted" (German "wurde zurückgenommen", at most two) beside a shown line naming the path or its file's stem (four letters or more, a word of its own), none when the line itself reports the undo (`review::turn::undone_in`). `a_line_naming_a_change_git_undid_gets_gits_line`. **Not built:** the harness's other undo sources, the checkout's reflog (restore or reset in the turn's window) and a status saying restored, and its topic-word match (`claims_v5.undone_hits`): the feed reads no git (AJ-E3713's rule), so reading the checkout's reflog for the excerpt is a design decision for the coordinator |
| R7 | The layer B reads from and falls back to; supersedes AJ-E3703's single quote | PASS | `feed::summary` sends `line::plain` with every answer and shows it in place of a refused draft (`FeedSummary.tsx` `feed-summary-plain`; `feed-summary.test.tsx` "AJ-E3705 Part B (D-157)…", the refused-draft case). AJ-E3703 closed SUPERSEDED by AJ-E3708 (2026-11-30): its quote is this task's first source (`plain` over the transcript's final answer, now also the hook's words), its gate, cache and no-quote rule are R2 to R4 here |

## Open

1. **R6d's failure half (walk batch, lab only):** in the sign-in sitting's
   lab (AI Juggler Dev's Lab App, a throwaway repository under `~/lab/`),
   record held-out turns no rule has seen:
   - six that end failed: a build that errors and the agent stops; a test
     run that fails and it stops; a session stopped mid-turn so its state
     report says failed; two in German;
   - three that end on a question, three that state a caveat ("I didn't
     run the tests"), two whose tool sends no state report (facts unknown).
   Read them with `examples/feed_line_round.rs` into `view` rows as v14
   did (`docs/qa/evidence/AJ-E3709/heldout/v15/rows.json`), then run,
   with no rule change, `AJ_HELDOUT=<rows.json> cargo test -p juggler-app
   --lib -- --ignored --nocapture measure_the_held_out_lab_turns` and
   `python3 harness/measure_heldout_eval4.py <rows.json>`. Record both
   lines here. Bar: 0 dropped caveats, 0 lost failures, 0 lost questions.
2. **R6e's other git sources (decision):** read the session checkout's
   reflog and status for a turn's window, or keep the turn's own git
   commands as the source. The feed reads no git today (AJ-E3713).
3. **Live steps for the sign-in sitting** (R1): a Claude Code session
   started by AI Juggler, and a Codex session, on the lab.
4. **The walk:** the Sonnet lab walk (a finished turn, a question, a
   failure; the post's quote with Show more, both themes, 1280 and 1024)
   and the missing-or-unhelpful rate for B.
