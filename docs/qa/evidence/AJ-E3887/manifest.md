# Evidence manifest — AJ-E3887

Task: `docs/tasks/E38-chat.md` AJ-E3887, Bot memory v2 (6): the memory
screen and map, with named memories, their counts and dates, and the events
they rest on (P0, 0.5.10). Design: docs/design/bot-memory-v2.md §9.
Status: **DONE** (2026-12-14, release/0.5.10).

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | Core `memory/screen.rs` lists by the registry's listed kinds, passed as JSON params (no kind names in its SQL). Core test `the_memory_screen_never_lists_an_entity` and app test `a_told_memory_is_listed_counted_and_opened`. Vitest "lists memories, never things" checks every row's sentence. The kinds-as-data lint is OK with 8 baseline lines removed (memory_map arm 19, memory_screen arm 8 and compare 5, core screen arm 3 and table 4, MemoryList compare, map-layout compare, memory-words table). |
| R2 | PASS | `memory_screen::sentence`, by the registry's `Said`, uses `outcome_reason::pattern_line` for patterns. Patterns, Events, States and forms are said by the one memory API (`memories::sentence_of`, W4), as Bot says them. What Bot noticed is subject first by the registry's one template, "{subject} {rest}"; reflect.rs keeps only what follows the subject (test `an_insight_keeps_only_what_follows_its_subject`; vitest pins "Account “Work Max” runs out on the days …" with the sort "Bot noticed"). App test `a_pattern_row_says_what_happened_how_often_and_since_when`. Gallery `99-bot-memory/memories-{dark,light}-{1280,1024}.png`: "Account “Work Max” hit its usage limit 7 times on 5 days since 3 Nov, mostly Thursday afternoon". |
| R3 | PASS | `BotMemoryItemInfo` {sort_word, chips, events, from_words, used_ms, tier}. Each `BotMemoryEvidenceInfo` carries its date, words, kept flag and source (its session or project, while named). App test asserts 2 dated events, newest first, each opening session "web". Vitest "past a page … opens in place with the dated events" checks 7 lines, the gone one, and 6 source links. Gallery `memoryopen-*`. |
| R4 | PASS | Core ROWS_SQL is ordered by subject; `MemoryList` draws one header per subject. The sort filters come from `summary.sorts` with counts. `MemorySubjects` is the side column (`useSideColumn("bot-memory")`, SideEdge, SideFloat). `bot_memory_subjects` is paged by 12, rows by 20 with a keyset. Vitest: "groups rows by what they are about", "filters by tier, by sort … and by the thing a chip names", "the subjects' column filters the list, and hides to its edge and back, remembered", and the words search past a page. bot-page-side test: the memory tab's one toggle is its own column's. |
| R5 | PASS | `bot_memory_forget_item` removes a pattern with its `instance_of` events and refuses records and what the user stated. A watch's Forget is disabled with its reason. Correct drafts "Remember: …". Open calls `openRow` for the subject. App test `forget_one_memory_takes_its_events_with_it`. Forget everything also forgets the user's own States and says again what their settings still ask (test `forget_everything_empties_the_tiles`: a feed lean's State no setting keeps is gone). Vitest "Correct starts a note …; Forget asks or says why it can't; Open opens the thing's page". |
| R6 | PASS | Core ROWS_SQL leaves out a row whose subject has no name snapshot (core test: the unnamed `account:a-anon` with a 9-count pattern is not listed). `row_of` refuses a row with no named subject, sentence or date. App test `failed()` puts an unnamed session among named ones, and its row is never built. |
| R7 | PASS | `BotDreamInfo` gains events, waiting, rolled_up, shaped, confirmed, contradicted, retired, reflected, reflected_dropped, moved and moved_more. App test `the_upkeep_log_says_what_each_pass_did`. Vitest "lists each upkeep pass with what it did and the memories it moved". Gallery `upkeep-*`. Also fixed: dreaming's "rolled up" verb made the log refuse the whole line (`dreaming_tests` asserts "rolled_up"). |

Quality gates, run on the tree after rebasing onto W5 (AJ-E3886):
- juggler-app and juggler-core lib tests (memory_screen, screen, world::the_memory, export_bindings, memory_registry_ts, commands_ts, dev_bridge, dreaming, pack::, about, learning): 759/759.
- clippy -D warnings on both crates: clean. fmt: clean.
- vitest `src/components/bot src/lib src/preview`: 1336/1336. tsc: clean.
- Kinds-as-data, size budget, terminology and plain-words lints: OK.
- Gallery: 20 captures, axe clean at 1280, each checked by eye; critique in `docs/qa/evidence/_gallery/99-bot-memory/critique.md`.
