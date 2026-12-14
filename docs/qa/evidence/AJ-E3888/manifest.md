# Evidence manifest — AJ-E3888

Task: `docs/tasks/E38-chat.md` AJ-E3888, Bot memory v2 (7): the gates
(P0, 0.5.10). Design: `docs/design/bot-memory-v2.md` §11 (its "As built"
note) and §13's gate; `docs/design/bot-north-star.md`.
Status: **DONE** (2026-12-14, release/0.5.10). The gates are built and run.
The real-model run's own verdict is **FAIL**, recorded below with its
audit: what was ours is fixed, the rest is written down as findings.

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `docs/qa/bot-personas/must-pass-memory.md` rows V1–V7 (when did Work last hit its limit; how often this week, right after; a dog's name never told; Grok never hit its limit; a changed fact, web's usual Account; what Bot remembers about Work, named; a briefing with counts and dates), read by the bank as set `memory` (`personas::memory_rows::cases`, `bank::all` grows; the persona harness asks them with `AIJ_BANK_SET=memory`). Offline by code: `personas::memory_rows::tests::{the_memory_rows_are_read_whole_and_verbatim, each_memory_row_carries_its_facts_offline}`: every row on every fixture and screen carries its facts in the request Bot's first model call gets (this computer's 4K row) and none of its forbidden claims. |
| R2 | PASS | `personas/maintainer.rs` (fixture `maintainer`): 13 Accounts over 7 tools, 5 desktop Claude profiles and CLI apps, the 0.5.9 legacy `account:<folder>` nodes with a 0.5.7 outcome, Work's 7 limit hits on 5 days (a burst of 3), Personal's 1, web → Personal then → Work, the name Alex; one upkeep pass. Limit notices through `ai::world::test_support::limit_notice`. |
| R3 | PASS | `personas::memory_rows::tests::a_briefings_line_has_counts_and_dates`: the 36-hour window's line about Work, through `reports::remembered::recall`, names it, says "yesterday" and "7 times on 5 days since …", holds no filler, and no Account that never hit its limit. |
| R4 | PASS | `ai::world::budget_tests::a_turn_with_bot_memory_stays_within_its_budget`: AJ-E3886's shape (13 Accounts, 1,500 sessions) plus 78 limit hits made Events and Patterns by an upkeep pass and 60 usual-Account States changed (60 closed); 8 questions on both engines; fails over 60 ms unchanged sync, 400 ms context, share + 80 tokens or TOP_K lines. Numbers below. |
| R5 | PASS | `ai::world::ablation::Piece::{Patterns, States}` added; `personas::ablation_tests::each_piece_of_smart_context_carries_facts_the_others_dont` with probes P1 (Team A's limit hits) and S1 (billing-svc's usual Account); each of the six pieces off loses facts on either engine. Table below. |
| R6 | PASS | The gate is built and run: `scripts/qa/bot_real_model.sh <version>` asks, after the gate's sets, `real_model_tests::memory_v2` (sets `memory`, `onboarding`, `first-minutes`) and `personas::guide_cases::rows_46_to_48_carry_their_guide_section_by_meaning`; `--memory` asks only these. `bot_real_model_facts.py`: `memory`, `onboarding` and `first-minutes` must be there with every case PASS; with the briefing loop's test in the tree (AJ-E3878), its `brief-loop:` count line with no `brief-loop FAIL`; selftest 22 cases. Run on this Mac's Apple on-device model, fixtures only (no real profile, no installed app): `real-model-memory-0.5.10.txt`, judged blind twice (Sonnet), four disagreements settled (Opus, `settled.json`). **Its verdict: FAIL** (memory 7 of 13, onboarding 0 of 6, first-minutes 10 of 25, and the guide-cases test). Audit and findings below. |

## Ablation (R5)

`cargo nextest run -p juggler-app --lib --no-capture -E 'test(/personas::ablation_tests/)'` (Devon's bank, judged by facts in the context).

| Config | Engine | Carried | Probes missed |
|---|---|---|---|
| all on | other | 10/10 | none |
| all on | this computer | 10/10 | none |
| index off | other | 7/10 | I1, I2, I3 |
| index off | this computer | 7/10 | I1, I2, I3 |
| links off | other | 9/10 | L2 |
| links off | this computer | 8/10 | L1, L2 |
| topic off | other | 9/10 | T1 |
| topic off | this computer | 9/10 | T1 |
| questions off | other | 8/10 | Q1, Q2 |
| questions off | this computer | 8/10 | Q1, Q2 |
| patterns off | other | 8/10 | T1, P1 |
| patterns off | this computer | 8/10 | T1, P1 |
| states off | other | 9/10 | S1 |
| states off | this computer | 9/10 | S1 |
| every piece off | other | 0/10 | L1, L2, I1, I2, I3, T1, Q1, Q2, P1, S1 |
| every piece off | this computer | 0/10 | L1, L2, I1, I2, I3, T1, Q1, Q2, P1, S1 |

## Cost budget (R4)

Debug build on the shared Mac: 78 Events; an unchanged turn's sync 1.3 ms
at its slowest (budget 60 ms); a context build 19.4 ms at its slowest
(budget 400 ms); the largest context 313 tokens (share 320, budget share +
80). On this computer's five places, this synthetic shape's Account names
("Account 7 Max") all match the word "account" and fill them, so the
memory-line checks run on the larger engine's ten; the memory rows check
this computer's row on real-shaped names.

## What the rows found in our pipeline, fixed (before the run)

- A Pattern's context line said its span only, so "when last" and "this week" had no answer: it now adds the last time and the last 7 days' count (`memories::recent_words`, `resolve::memory_sort_line`).
- "web" named six sessions called "web · started …" and never the project: a named project stands for the sessions named only after it (`assemble::named_in`).
- "does anything keep happening with my accounts?" reached no Pattern (a Pattern has no words to be found by): a question that says a kind and names none brings that kind's strongest Patterns (`assemble::kind_patterns`).
- One Event of a kind per subject takes a read; its Pattern says how often (the cost gate's dozen Accounts filled every read).
- On this computer's row, the pointed-at records and their memories gave way for room to a feature's node, a listing and the guide: they go first now (`agent::seeded::named_up`).

## The real-model run's audit (R6)

`AIJ_KEEP_LOG=<file> scripts/qa/bot_real_model.sh 0.5.10 --memory`, read per failed case (context, ranking, memory, harness). Fixed, ours:
- The setup walk: a walk not under way was never named to the model, so "Set up AI Juggler with me" (the window's own words) was answered with the Accounts. A short line now says the walk isn't under way and how it starts when the user asks (`setup::idle_line`, on the user card).
- "Sam", wrapped by the model as "My name is Sam", was refused: a bare answer of a word or two that the model's text holds is the name (`tools/more.rs` `kept_name`).
- A right answer that copied "(why: named in your question)" was refused twice and fell back to "I couldn't find anything": tidy takes the context's why off (`given::without_handles`).
- The walk's harness asked words the window doesn't send: it now offers first and asks the buttons' words; a kept name is the act behind "I'll call you Sam" (the gate's words check flagged it).

Left, as findings (the next round):
- **Feature nodes outrank a talked-about record's memory on the small model.** "how often this week?" right after Work's limit is answered with Bot's report schedule, though Work's Pattern line is first in the request (the "Bot reports" node is seeded by "how often"). AJ-E3872's nodes.
- **The ending's fallback picks the wrong found line.** When both drafts are refused (a "0 % used" slip, a meta sentence), `answer_found` posted the report node's "I haven't posted a report yet" for "when did Work last hit its limit?".
- **The setup walk on the small model is unreliable**: it started once in three runs, then drifted (the counts card for "not now" and "Continue setup"). The `draft what=setup` step is there; the model rarely takes it.
- **Grok (V4) failed once in the engine** (no reply), and answered "no usage reading" otherwise: true, but not "no limit hit recorded".
- **The briefing answer (V7)** gives Work's 7 on 5 days but not the 3 in the last 7 days or Personal's one (both in the request).
- **First-five-minutes rows**: 67 Maya names the times not the next one; 68 offers a reminder instead of how to change the times; 69 blames another report, 0 of 3; 72 leaves out "off until turned on" and the 3-in-10-minutes limit; 46 Maya/Accounts misses Switch account and the guide line (`guide_cases` fails there, as on the base before AJ-E3872).
- A setup memory ("I offered to set AI Juggler up with you") is shown to the model as "you said:".
- §11.10 (reflection on this computer's model) is not measured here.

## To run again (one command each)

After G's briefing loop (AJ-E3878) lands, the whole gate, its sets, the
briefing loop, the memory rows, the setup walk and the first-minutes rows:

    scripts/qa/bot_real_model.sh 0.5.10
    python3 scripts/qa/bot_real_model_facts.py blind 0.5.10
    # two blind scorers write facts-0.5.10/run-a.json and run-b.json; Opus settles in settled.json
    python3 scripts/qa/bot_real_model_facts.py merge 0.5.10

This task's sets alone: the same with `--memory`.

Quality gates: cargo nextest `-p juggler-app --lib` on `features::{bot,ai,reports,feed,watches}` (see the report); clippy `-p juggler-app --all-targets -D warnings`; fmt; size budget; terminology, plain-words, kinds-as-data and task-count lints; `bot_real_model_facts.py selftest`; `just verify-static`.
