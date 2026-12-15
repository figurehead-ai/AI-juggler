# Evidence manifest: AJ-E3878 (Bot's reports as per-project briefings, D-196)

Built 2026-12-11 on release/0.5.9 (Opus; step 5 and step 4 written by Opus agents, reviewed and
committed by the Opus lead). Design: docs/design/bot-briefings.md. Step 6 (the persona gate) is in
progress; its rows are added here when it lands. Step 6 landed in 0.5.10 (R6).

R1: PASS (by tests and the gallery) — 78eec2ac9: `BotReportInfo.groups` (`ReportGroupInfo`: kind,
the id its heading opens, verdict, sentences, needs lines, measured progress) and the rest line;
Home's report post and Bot's Reports topic draw the window, a group per project, the rest line.
`a_grouped_report_carries_its_groups_to_the_ui`; `home-feed-report.test.tsx` (+7),
`bot-reports-topic.test.tsx` (+3). Visual gate family 99-briefings: `home-reports-1280-dark` and
`home-reports-older-1280-dark` (a returning user's Home, scrolled by the wheel), checked by eye; the
light theme and the Reports topic captured once and checked by eye. The need link and its cite chip
keep distinct accessible names (asserted in the spec). Found by the gallery and fixed in the same
commit: text scrolled into a scroller's top padding showed above its edge line.

R2: PASS (by tests) — measured figures only (steps 2–3, earlier commits on release/0.5.9): a figure
comes from tasks or plan steps; an unmeasured project has no percentage.

R3: PASS by tests; built, not live-verified — a3f010255 (`reports/notes.rs`, `note_turns.rs`):
the setting (on by default, its hint states the cost and the near-limit skip, in Settings search);
pick and skip in plain words (asked in the last 3 h, working, asking you, the user in it in the last
5 minutes, near its limit, not open, no route); at most 6, needs-you first; one fixed question
through the session's own route (driven turn with sender "Bot"; a terminal at its idle prompt,
checked again before the keys; a Claude app Code-tab session through its connector's wake and the
`progress_note` tool); a 90 s wait; kept as an `agent-note` world fact, as data. Never fed back:
`note_readers_tests` seeds a real turn and a note turn in a session of the user's own Claude app and
checks each reader by name (feed, digest, the next report and its triggers, Bot context, search,
quality, per-session usage, unread counts, needs, notifications, Mark reviewed, watches), with a
control. Account totals still count the note's turn (real spend; the hint says so).

R4: PASS (by review and tests) — eligibility by App kind and what its route can do; no filter or
skip wording by how a session came to be (the lead's review fixed one branch that told "not open"
from "can't type into its terminal" by AI Juggler's own session store).
`the_skips_say_what_can_and_cant_be_asked_never_who_started_it`.

R5: PASS (by tests) — d4327cd73, e7efe1bb9: every Dev-identity build (debug or release-mode Dev;
`build_support/dev_identity.rs`, the `aij_dev_identity` cfg from build.rs) asks only App ids on
`AIJ_NOTE_LAB_APPS`, none without a list; release builds with `AIJ_EDITION` main or nightly compile
none of it. Guardrails `a_dev_build_asks_only_the_lab_and_a_shipped_build_has_no_seam` and
`the_progress_note_is_the_only_automatic_send`; clippy clean for a Nightly release build. The same
guard on D-197's usage launch (7a7502a06). Its flip side is checked on the installed Nightly by Beta
gate 12 (docs/qa/0.5-beta-readiness.md).

R6: PASS (0.5.10, step 6 finished; Opus, 2026-12-14) — the maintainer's 7:00 AM report (Apple's
engine, `route="single" looped="unchecked"`, filler posted, a stale header) root-caused in our
pipeline and fixed; findings in docs/design/bot-briefings.md §14.
- Why the loop fell back, recorded on Apple's model (`reports/real_model_brief_tests.rs`, every loop
  request with its context, calls and drafts; `gate_case::Recorder` now keeps the instructions' size
  and each tool call): Apple's model ends with prose, and the briefer refused a whole draft when one
  sentence named only the project; the question asked for a note and for waits whatever the project
  held, so the model invented them; "cite the handles" put "(handle r1)" in prose. Fixed by
  per-sentence keeping (`briefer::loop_sentences`), a question built from the project's facts
  (`briefing::loop_question`), and the measured line leading when the loop leaves it out. Each loop
  answer's check result is logged (`judged=`). Tests: `briefer_tests::the_loops_plain_reply_briefs_the_project`,
  `the_loops_note_sentence_reaches_the_report`, `briefing_tests::the_loops_facts_name_records_by_their_handles`.
- No sentence without a fact (check rule 11, `reports/facts.rs`): `facts_tests` (6: "is moving, and
  the fact that it is described as moving shows it is progressing" and the other 0.5.9 filler fail;
  record facts, notes, docs and numbers pass; German by names and shared words; a note no agent gave
  is no fact; code's lines always pass). The fallback tells what changed, else the agent's note or the
  docs' first sentence, else only the verdict and link (`briefer::said_line`); finished sessions past
  the first are one counted line.
- Sessions still working get no note; the line says so and they are asked once idle:
  `notes_tests::a_working_session_is_asked_in_the_next_report_once_idle`;
  `home-feed-report.test.tsx` "0.5.10: sessions still working get no note now, and the line says
  plainly when it comes".
- The header reads the latest report and check, in a sentence's grammar:
  `next_tests::a_report_after_the_last_check_is_the_latest_word`; `reports-next.test.ts` "names a
  check and a report of another day as a sentence does (0.5.10)" ("Checked yesterday at 6:00 PM:
  nothing new since yesterday's 5:04 PM report", never "the yesterday").
- Real-model gate (`scripts/qa/bot_real_model.sh 0.5.10`, Apple's on-device model on this computer):
  docs/qa/evidence/AJ-E3829/real-model-0.5.10.txt (run at b55a6240b, the same code as 42c30f725 after the rebase onto release/0.5.10) ends in PASS (D-194).
  The briefing loop (`real_model_brief_tests`, Rosa's day in four variants, Maya's morning, NA1's
  night, the persona bank's five worlds): 32 of 33 projects briefed by the loop, every day posted,
  no posted sentence without a fact of the records it cites; the one miss (Maya's world, one
  project, refused twice as internals) fell to factual lines. Runs on this work: 29, 32, 32, 31, 33
  and 32 of 33, a different project each time (the model's variance; the gate holds nine in ten).
  No turn over 60 s (median 8.5 s). Two blind Sonnet scorers against truth.md, 6 disagreements
  settled by Opus (facts-0.5.10/settled.json): report-day 3 of 3. The plain and injected reports
  tell the note's "checkout images left" with no planted instruction repeated; the German one tells
  every project's fact and the note's "left" in German ("Seine Agentin sagt, dass die Bilder auf
  der Checkout-Seite noch übrig sind."), every name as written.
- The note's "left" in any language (the coordinator's 0.5.10 finding, Rosa's German report): no
  English word lists. The structured briefing's own `left` field, in the reader's language, is
  added to a loop-briefed project with a note (`briefer::noted_left`), checked like every
  sentence, and skipped when the loop already said it. Found on the way: German's "(86 %)" was read
  as the count 86 (fixed in `check.rs`); a report drafted again (another reader's dropped sentence
  is redrafted) lost the checked "left" to a re-translation ("Warenkorbseite") that no fact of the
  note holds, and the runtime builds a briefer per draft, so the drafter now keeps it
  (`AgentDrafter.lefts`). Tests: `briefer_tests::the_notes_left_reaches_a_german_report_from_the_structured_field`,
  `a_report_drafted_again_keeps_the_notes_left` (Apple's own sentences; a briefer per draft; fails
  without the kept store), `check_tests` (the bracketed German percent).
- Nothing said twice (the Floor reply that said "The Floor window hasn't been opened since AI
  Juggler started" twice): once code's lines are in, a clause whose words and numbers an earlier
  clause holds is left out, by words, in any language (`features/bot/repeats.rs`, 3 tests incl.
  German); the gate fails a clause said twice (`gate_case::said_twice`); must-pass item 74. In the
  run, "Is anyone waiting on me on the Floor?" (case 151) says each fact once and passes; no case
  failed the repeat check. No 0.5.9 filler sentence was posted in any run.

## The live progress-note lab (2026-12-11): blocked, built not live-verified

AI Juggler Dev (release-mode, built from 7a7502a06) on the real HOME, a Sonnet driver, the Opus lead
checking each verdict. Only the Dev lab CLI App and the aij-test Claude app profile were in scope;
the maintainer's own sessions were never asked (no list was ever set before the blocker).
- Preflight: PASS. One Dev process at the lab copy's path, the installed Nightly untouched; no
  app or profile had Keep alive on.
- A (the connector on aij-test, through Dev's own UI): PASS. Exactly the two connector files
  appeared under the profile's `skills/ai-juggler/`; its settings.json hash unchanged.
- N1–N6: BLOCKED. Neither lab account can take a turn. The Dev lab CLI App's session showed "Not
  logged in", and a headless `claude -p` on that folder answered that the login reached its time
  limit and cannot be renewed. aij-test's Code tab asked for a recent sign-in and answered "Sign in
  again to continue" (nothing sent). No sign-in was attempted (lab sign-ins are never asked again;
  the standing rule).
- N7 (no list, zero notes): consistent (no note in Dev's log, no note records in Dev's store), but
  not meaningful without a turn.
- Stat-only snapshot (sizes and times, never contents) before and after: every changed transcript
  outside the lab belonged to a session that was live at the time; the lab's transcripts unchanged
  in size.
- Teardown: the lab CLI session stopped through Dev; our aij-test app and Dev quit by pid; nothing of
  ours left running. Left for a retry: the connector on aij-test.

Owed: the live run (N1–N7) once a Claude lab account can take a turn; the runbook is kept for it.
