# Evidence manifest: AJ-E3878 (Bot's reports as per-project briefings, D-196)

Built 2026-12-11 on release/0.5.9 (Opus; step 5 and step 4 written by Opus agents, reviewed and
committed by the Opus lead). Design: docs/design/bot-briefings.md. Step 6 (the persona gate) is in
progress; its rows are added here when it lands.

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

R6: OPEN — the persona gate (step 6) and `scripts/qa/bot_real_model.sh 0.5.9`.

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
