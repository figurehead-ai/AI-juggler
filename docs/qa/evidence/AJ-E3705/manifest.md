# Evidence manifest — AJ-E3705

Task: `docs/tasks/E37-home-activity-feed.md` AJ-E3705, other apps'
conversation state changes and a turn's end (F2: G4), built in 0.5.3 as
Part A of the P0 "a sea of 'Claude app worked on <title>'" (found by the
maintainer on 0.5.2, 2026-11-28). Part A gives the facts; Part B, the
stand-up templates that word them, is mocked and built after it.
Status: **IN-PROGRESS**: Part A passes on fixtures; Part B, R1's live
states while closed, and the walk on the lab Mac are open.

Commits: 9fade7990 (the adapter contract: `Capabilities::APP_TRANSCRIPTS`
backs a desktop app's `Observes::TURN_ENDS`; Claude Code and Codex declare
it), 39b387913 (the feed: each turn a post with `facts.turn`, the shared
reading, the gates, the paging), 2b0a06354 (a desktop app's post
asks for its review and summary when its turn ends are seen; the "worked
on" guard).

Fixtures only: every test writes its own lab files in a temporary folder
(a Claude Code setup brought in where it is, the Code tab's transcript,
the Claude app's record naming it by `cliSessionId`). No real transcript
or profile was read.

## Requirements

| R | Claim | Verdict | Proof |
|---|---|---|---|
| R1 | Live states reached while AI Juggler was closed (asking, working) kept as history | UNPROVEN | Refined: a turn's end needs no copy, the transcript is the durable record (R2). A live state isn't in any file; it stays the rail's live word. Not built: open |
| R2 | Each turn another app's conversation ended is a post at its transcript's time, with what the turn was; AI Juggler's own sessions' turn posts get the same facts; one card per conversation | PASS | `features/feed/turns.rs` (one reading through `review::turn::ends_in`/`read_in` and `feed::line::assemble`), `features/feed/conversations.rs` (`finished` items `c:<account>:<id>:<offset>`, coalesce `c:<account>:<id>`, rollup `v:finished:<account>:<project>:L1`). Tests: `feed::turns::tests::a_claude_app_conversation_is_its_turns_each_with_what_the_turn_was` (two turns: request, excerpt, tools, commands, tests passed, the diff stat; the second's question leads), `a_sessions_turn_post_gets_the_same_facts_from_its_transcript`, `a_turn_still_at_work_is_not_told_and_one_that_grows_is_read_from_its_request_on`, `every_turn_comes_once_however_the_feed_is_paged` |
| R3 | Through the adapters, no tool check outside them; never claimed where not read | PASS | `juggler-adapter` `Capabilities::APP_TRANSCRIPTS`, `ToolObserves::backed_by` (desktop `TURN_ENDS` only with it); Claude Code and Codex declare it, no other adapter. Tests: `observes::tests::a_desktop_app_sees_turn_ends_only_when_its_conversations_are_transcripts_read`, conformance `declares_what_it_observes_honestly` (10 adapters), `review::tests::only_a_turn_whose_end_is_seen_is_reviewed`, `feed::turns::tests::an_adapter_that_does_not_declare_desktop_turn_ends_claims_none` |
| R4 | Times from the tool's own files; a transcript that can't be read falls back honestly | PASS | Each item's time is the turn's last answer's line time. `feed::turns::tests::a_transcript_gone_falls_back_to_saying_only_when_it_was_active` (one `worked` item at the last activity, no facts) |
| R5 | Last messages gates every read of a transcript's words | PASS | `conversations::read` reads turns only while `last_messages::enabled`; `turns::attach` drops what was kept when off. `feed::turns::tests::with_last_messages_off_no_transcript_is_read_for_its_words` (the fallback only, no facts, nothing kept) |
| R6 | Read from the end, kept by the file's stamp, read again only where it grew, never in full; a page's time capped | PASS | Debug build on the shared build Mac, 2026-11-28 (`feed::turns::tests`): a 48 MB history: first read 61 ms, kept 0.02 ms, grown by one turn 16 ms; a 1 GB history (`a_one_gigabyte_history_measured`, ignored, run by hand): first read 146 ms, kept 0.7 ms, grown 6 ms. A page spends at most 250 ms on transcripts it hasn't read (`turns::PAGE_BUDGET`); the feed's command runs off the main thread (`ipc::blocking`) |
| B | No post says "worked on" (Part B's templates) | FAIL | `ui/src/lib/feed-standup.test.ts`, `it.fails` until Part B: every kind's template and follow-up, for the Claude app and a CLI App; today the fallback says "Claude app worked on Calculator in shop." |

## The UI

`HomeFeedCard.tsx` `reviewAskOf`: a desktop app's post asks for its turn
review and AI summary when the post says its turn ends are seen
(`author.turn_ends`) and the job covers its tool. vitest:
`feed-summary.test.tsx` "AJ-E3705: a Claude app post asks for its summary
when its turn ends are seen, and one whose aren't asks nothing".

## Usability answers

The six answers are in the task's text (2026-11-28). Checked on the
fixtures: (1)–(3) the posts carry the facts a stand-up line needs, one
card per conversation, review and summary on them; (4) Last messages off,
a transcript gone, a tool that doesn't declare: the one fallback post, no
facts; (5) no OS prompt; (6) no claim where not read, no turn at work told
as finished, AI Juggler's own sessions not told twice, the 1 GB read under
150 ms. The walk on the lab Mac with Part B's words is open.
