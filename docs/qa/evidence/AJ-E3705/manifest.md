# Evidence manifest — AJ-E3705

Task: `docs/tasks/E37-home-activity-feed.md` AJ-E3705, other apps'
conversation state changes and a turn's end (F2: G4), built in 0.5.3 as
Part A of the P0 "a sea of 'Claude app worked on <title>'" (found by the
maintainer on 0.5.2, 2026-11-28). Part A gives the facts; Part B, the
stand-up templates that word them, is mocked and built after it.
Status: **IN-PROGRESS**: Parts A and B pass on fixtures and in the
gallery, Part C (the other tools' turns, C1–C5) on fixtures; the walk on the
lab (scenario SU1) PASS 2026-11-29 on f8a8c6338 (steps 1–7, Opus-checked;
sheet `docs/qa/0.5-walks/0.5.3-SU1.md`, captures `su1-0.5.3/`; its findings
H14, H15, H20, H21 fixed, H22 to 0.5.4); R1's live states while closed are
open.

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
| R7 | Part B: a turn told as at a stand-up: the lead its reply's own first sentence made third person only when it reports a thing done, else the facts; the facts; the status code's | PASS | 1cd8f1bae (the facts: `said`, `not_done`, `undone`, `failed_command`, `tests_count`; `author.app`; the fallback's duration), 2f7bad973 (`ui/src/lib/feed-standup.ts`). `feed-standup.test.ts` "leads with the reply's first sentence…", "lets the facts lead…", "decides the status by code…"; `feed::turns::tests::a_turn_that_broke_says_its_failed_command_and_what_isnt_done` |
| R8 | Part B: the title said once: verb first and the chip on the meta line when the lead holds its every significant word, else "<chip>: <lead>" | PASS | `feed-standup.test.ts` "says the title once…" and "else names the session as a chip…"; `feed-summary.test.tsx` (the meta chip on the template) |
| R9 | Part B: a session's turns in a period one post with its thread; many sessions of one App the rollup; the fallback honest | PASS | `feed-rollup.ts` (a conversation's coalesce key by period); `feed-standup.test.ts` "folds one session's turns in a period…", "rolls many sessions…", "says the fallback honestly…" |
| R10 | Part B (D-157): with an engine the AI line takes a single turn's lead's place, tagged AI, Show its words and This is wrong, the facts and status code's; the templates the fallback; no banned phrase in either; the avatar's profile badge; Last messages off, one note | PASS | `feed-summary.test.tsx` "AJ-E3705 Part B (D-157)…" (the post with an AI line; on the template with no engine and with a refused draft); `feed-standup.test.ts` "no story, follow-up, thread or rollup … says a banned phrase or a bare title" (was Part A's `it.fails`); `HomeFeedReadNote.tsx`; gallery `68-home-feed/standup-{template,ai,off}-1280-{dark,light}.png` (ebfea37b0), opened by eye, critique stamped |

## Part C: the other tools' turns (2026-11-28)

The brief: give the other tools' sessions real turn facts, read from each tool's own local history unless that is truly impossible. Research and per-tool evidence: [tool-turn-history.md](../../../research/tool-turn-history.md). The seam is in ADR-0024's amendment.

| C | Claim | Verdict | Proof |
|---|---|---|---|
| C1 | One seam, no tool check outside the adapters | PASS | `juggler-adapter` `stored_turns` + `Capabilities::STORED_TURNS` (backs `TURN_ENDS`, `observes::tests::a_store_whose_turns_are_read_backs_turn_ends_for_its_kinds_only`). One reader per store family (`common::store_turns`) and one conversion to the feed's turns (`conversation_feed::stored_feed_turns`). The path readers take a store's link, so the feed, the review, the summary and the diff stat need no per-tool code. Conformance check 16, `reads_stored_turns_honestly`, passes for all ten subjects. |
| C2 | ZCode's and OpenCode's 1.x sessions are turn posts with their facts, review and summary | PASS | Feed tests: `feed::turns::stored_tests` (a fixture ZCode store indexed by the real adapter). It covers two `finished` posts with their request, first sentence, tests passed (results first), tools, commands, question and diff stat (4+/1−); the turn review `shown`; the summary's reading; and Last messages off as the one fallback. Adapter tests: `juggler-adapters/tests/stored_turns.rs` (ZCode and OpenCode 1.x fixture stores). They cover a failed command (ZCode `providerIsError`, OpenCode `exit`), a hidden reminder that ends no turn, a timeline note that is no answer, edit lines, and files only. |
| C3 | Read-only, safe beside the tool, incremental, refused whole when its shape changed | PASS | `tests/stored_turns.rs`. A read changes no byte. A WAL writer's uncommitted turn isn't read and blocks nothing. A store locked whole gives up within the busy wait. A grown session's stamp moves and it is read from its newest request on. A message without its role, and a 2.x-only store, read none. |
| C4 | Speed: within R6's budget, from the end | PASS | A 2,500-message fixture session read in 5.0 ms and stamped in 0.33 ms. On the real ZCode store (structural columns only), the largest session's window queries took 6.3 ms and its stamp's lookups were under 10 ms. |
| C5 | Kimi Code, Grok Build, Muse Code and Hermes audited; nothing left on the fallback without its evidence | PASS | `docs/research/tool-turn-history.md`. Each of the four keeps its turns locally, and none is "nothing stored". Muse has data on this Mac (113 logs, key names and counts only) and is filed as AJ-E1616. Kimi and Grok are binaries only with no session run, filed as AJ-E1617 and AJ-E1618 for the sign-in sitting. Hermes is not installed, filed as AJ-E1619. AJ-E1620 covers a store's page following along, and OpenCode 2.x. Muse and the three not installed are UNPROVEN live until their readers ship. |

Fixtures only for content: every test builds its own store in a temporary folder. The real ZCode store was read for structure only (table, column and key names, enum values, counts, timings).

## The UI

`HomeFeedCard.tsx` `reviewAskOf`: a desktop app's post asks for its turn
review and AI summary when the post says its turn ends are seen
(`author.turn_ends`) and the job covers its tool. vitest:
`feed-summary.test.tsx` "AJ-E3705: a Claude app post asks for its summary
when its turn ends are seen, and one whose aren't asks nothing".

## Captures

`docs/qa/evidence/_gallery/68-home-feed/`: `standup-template-1280-{dark,light}.png` (no engine: the templates), `standup-ai-1280-{dark,light}.png` (an engine runs: the AI line in the lead's place), `standup-off-1280-{dark,light}.png` (Last messages off: the fallback and its one note). From the gallery's fixtures (`ui/tests/visual/fixtures/home-feed.ts` `standupHome`), each opened by eye; the critique is in that folder's `critique.md`.

## The lab

`docs/qa/scenarios/SU1-the-stand-up-feed.toml` (sheet `docs/qa/0.5-walks/0.5.3-SU1.md`): two signed-in lab Claude app profiles (work-max, personal) on five lab projects; `scripts/qa/lab_turns.py seed-app` writes their Code-tab sessions as the Code tab keeps them (the transcript in the profile's Claude Code folder, `entrypoint: claude-desktop`, and the app's record naming it by `cliSessionId`), generic content only.

## Usability answers

The six answers are in the task's text (2026-11-28). Checked on the
fixtures: (1)–(3) the posts carry the facts a stand-up line needs, one
card per conversation, review and summary on them; (4) Last messages off,
a transcript gone, a tool that doesn't declare: the one fallback post, no
facts; (5) no OS prompt; (6) no claim where not read, no turn at work told
as finished, AI Juggler's own sessions not told twice, the 1 GB read under
150 ms. The walk on the lab Mac with Part B's words: PASS (SU1, 2026-11-29).
