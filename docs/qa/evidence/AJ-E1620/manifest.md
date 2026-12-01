# Evidence manifest — AJ-E1620

Task: `docs/tasks/E16-more-tools.md` AJ-E1620, a store's conversation page
follows along, and OpenCode 2.x's turns (filed by AJ-E3705 Part C).
Status: **IN-PROGRESS** (2026-12-01): R1 and R2 pass on fixtures; only
the capture of a ZCode conversation's page is left, for the overnight
walk (no new UI: the page is every tool's).

## Basis

- ADR-0024 (the followed feed) and its 2026-11-28 amendment (a store's
  conversation reached through `juggler_adapters::stored_turns`).
- **OpenCode 2.x's MIT source** at f993a89d, read for this task:
  `packages/core/src/session/sql.ts` (`session_message`'s table and its
  `data`), `packages/schema/src/session-message.ts` (the message kinds, an
  answer's `content` items, a call's `state`), `tool.ts`, `prompt.ts`,
  `session-error.ts`, `model.ts`, `llm.ts`, `shell.ts`,
  `token-usage.ts`, `packages/core/src/session/stored.ts`. OpenCode
  1.19.5 is what is installed, so no 2.x store exists on this Mac: every
  2.x store is a fixture built in the test, every value made up.

## Where it is read (read-only)

- The followed page reads a store's link through `stored_turns` (the
  reader each adapter answers with): its newest turns once, then, each
  time `TurnStore::stamp` moves (one small query, or a log's `stat`), the
  turns from the last one held on. Nothing is written; the turns are held
  in memory only, redacted as a transcript's are (D-14, D-37).
- A 2.x store through `common::sqlite::open_tool_store` (read-only), one
  read transaction; only the fields a turn needs (`json_extract`), a
  command's output only for one that may ship, its head only.

## Requirements

| R | Claim | Verdict | Proof |
|---|---|---|---|
| R1 | The followed feed opens a store's link through `stored_turns` and follows it by its stamp (was: the one-shot read) | PASS | `crates/juggler-app/src/features/conversations/feed/mod.rs`: `Source::Store` beside `Source::File`; `refresh_store` reads nothing while the stamp is the same, else the turns from the last one held on (new or grown sent under the same ids, revision + 1), a read that no longer starts there a `reset`, a session gone `gone`; earlier turns by their keys; `stored_page` is the one store read the page, `last_messages` and find share; `watch::watched_names` wakes on the store and its `-wal`. Find on a store's page searches its turns (`find::find_in_store`, `conversation_find::find_in_turns`). Tests (`cargo nextest run -p juggler-app --lib -E 'test(/conversations::/)'`, 2026-12-01): `feed::store_tests::a_stores_conversation_is_shown_then_followed_by_its_stamp`, `a_stores_earlier_turns_page_back_by_their_keys`, `a_store_rewritten_is_read_again_and_one_gone_says_so`, `a_key_in_a_stores_turn_is_shown_redacted`, `a_store_link_wakes_on_its_store_and_log_by_name`, `find_on_a_stores_page_finds_in_its_turns_newest_first`; the existing feed, last-messages and Home feed store tests unchanged |
| R2 | OpenCode 2.x's `session_message` turns read from its source and added to the family's reader (was: refused, the fallback) | PASS | `crates/juggler-adapters/src/common/store_turns.rs` (`Line::V2`, `messages_v2`, `PARTS_V2`, `stamp_v2`); `opencode_store::TURNS.v2`; ZCode's fork stays 1.x. Tests (`cargo nextest run -p juggler-adapters --test stored_turns`, 10 pass, 2026-12-01): `an_opencode_sessions_turns_come_from_its_2x_store_read_only` (the engine's notes, the idle mark and reasoning no turn's words; an error state failed; an edit's `filediff` 4/1; a written exit 0 passed; the task list 1 of 2; a commit shipped; a call still streaming not done; keys are `seq`; the shared reader and the stamp agree; `From`/`Before`; the file byte-for-byte unchanged; a call settling in its row moves the stamp, the count the same), `a_2x_row_in_another_shape_is_refused_whole`; OpenCode's declared `HISTORY`, `TASK_LIST` and `SHIPPED` hold on both lines (conformance `opencode_v1`/`opencode_v2` checks 16 and 17, 77 pass with `opencode_adapter`) |
| Perf | As ADR-0024's | PASS | A stamp that hasn't moved costs one query (or one `stat`) a second while the page shows; a moved one reads only from the last turn on (at most 600 messages); a store's held turns are capped as a transcript's log is (`STORE_TURNS_HELD` = 300) |
| Visual | The conversation page of a ZCode session, both themes | PENDING | No new UI. The capture is the overnight walk's (a ZCode lab session's page) |
