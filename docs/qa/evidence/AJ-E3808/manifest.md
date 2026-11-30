# Evidence manifest: AJ-E3808 (Bot history: local, clearable, never off the Mac)

## Requirement verdicts (2026-11-28, release/0.5.3, Opus)

One row per requirement as the task text reads after its 2026-11-28 rewrite.

| Req | Verdict | Proof |
|---|---|---|
| R1 stored locally in the registered cache (D-58), bounded in size and age, never leaving the Mac | PASS | Registered 2026-11-28 as "Bot's conversation" (`features::bot::history_cache`, in `cache::register_defaults`). Rust `features::bot::history_cache::tests::the_conversation_is_listed_cleared_by_clear_cache_and_nothing_else`, `…::with_bot_off_it_says_so`, integration `tests/local_cache.rs` (the listed caches); the 20 MB bound is `juggler-core` `ChatHistory::append`'s prune (aca6ce824). |
| R2 Clear the conversation removes all at once and says so; Clear cache clears it too | PASS | Clear cache: `…::the_conversation_is_listed_cleared_by_clear_cache_and_nothing_else` (cleared by `cache::clear_impl` through `bot_clear_impl`, the note kept; never by the budget's trim, a nearly full disk or the cache switched off, since Bot is its own switch). Clear the conversation: `features::bot::tests::asking_keeps_turns_that_page_find_and_clear` and vitest `bot.test.tsx` "the clear sheet names what goes and what stays, with its own backup line". The Local cache row's look: walk batch (D-137). |
| R3 (as rewritten 2026-11-28: one conversation for good, read through day dividers, New topic, search and clear; topics are separate chats under AJ-E3825) | PASS (tests) | `ui/src/components/bot/bot.test.tsx`: "newtopic and long: dividers for the topic and the day, Earlier pages", "New topic shows its divider at once", "search: finds in the conversation and marks the matches", "the clear sheet names what goes and what stays"; `bot-topic-scope.test.tsx` "New topic starts empty, Earlier bringing back what came before". No list of past chats is drawn anywhere (D-136 point 2). Topics as separate chats with their own context are AJ-E3825's (ADR-0038), not this row's. Was: past chats listed, superseded by D-136 and ADR-0038 |
| R4 questions and answers with their source ids, never raw tool results or transcripts | PASS | Rust `features::bot::history_cache::tests::a_kept_turn_holds_ids_and_states_never_agent_words` (added 2026-11-28); a stopped answer keeps only its question (`features::bot::running::ask_tests::stop_ends_a_general_answer_and_keeps_only_the_question`). |

## Earlier walks, as recorded (the pre-push walk, 2026-11-20, and the second walk)

Bot history.

Build: Dev release .app from release/0.5 at 75a5aaca6, lab K2 (generic fixtures: 5 Apps, 1000 ended sessions), Sonnet walk through lab_drive (guarded accessibility driver). Walk cut short: the Mac was in use by the maintainer (Aside frontmost, BetterStage covering the lower window), and the driver correctly refused to type or click. Rows say what was and was not walked. Opus verifies. Whole list: ../0.5-prepush-walk.md.

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| New topic, search, clear | not walked | | Mac in use | NOT WALKED | |

## Second walk (2026-11-20, Sonnet; Opus to verify)

Build: Dev **debug lab-bridge** .app of release/0.5 at 9d15cc578 (`scripts/build_dev_app.sh lab`), run from `~/Library/Caches/aij-walk-05/` (copied out of /tmp: from /tmp the Apple helper's sandbox extension is refused, so no Apple model shows and Bot/Models read as "no model"; walk-kit note W-02). Lab K2 (`lab_scenario.sh setup K2`, generic fixtures), driven by `lab_drive` by pid, never the pointer. Whole list: ../0.5-prepush-walk.md, "Second walk".

| Req | Step (exact) | Threshold | Observed | Verdict | Captures |
|---|---|---|---|---|---|
| Remember, then What Bot remembers | "Remember: api is the example project for the walk", opened the page's notes tab | the note is listed, kept on this Mac | "I'll remember: …" with Edit / Undo; the tab lists it under "Your notes 1", "you said, just now"; the tab's count and the side card still read 0 / "Nothing yet" until the tab was opened (finding N-03) | WORKS with finding | captures/w2-1-what-bot-remembers.jpg |
| Forget and its notice | pressed Forget on the note | a confirmation that says what stays | "Forget “…”? … It's deleted from this Mac, and the message where you said it is cleared. You can't undo this." plus the backup notice; Cancel has focus; Forget removed it and the turn reads "Undone: I won't remember that." | WORKS | captures/w2-2-forget-confirm.jpg |
| Search | More › Search the conversation, typed "finished", Done | a match count | "1 of 1": it counts message text only, not the result rows' "Finished" marks; "Undone" gave "No matches" though that notice is in the thread (finding N-07) | WORKS with finding | captures/w2-3-search.jpg |
| New topic | pressed New topic | a new topic starts | the cursor is in the field; nothing in the thread shows a new topic began (finding N-08) | WORKS with finding | |
| Clear | More › Clear the conversation… | says what goes and what stays | "Deletes every question and answer from this Mac: 5 questions since Nov 20. You can't undo this." and "Your 0 notes and 3 watches stay" while the Watches page says 1 (finding N-02); Clear conversation returned the empty panel | WORKS with finding | captures/w2-4-clear-confirm.jpg, captures/w2-5-cleared-panel.jpg |
