# Evidence manifest — AJ-E3888

Task: `docs/tasks/E38-chat.md` AJ-E3888, Bot memory v2 (7): the gates
(P0, 0.5.10). Design: `docs/design/bot-memory-v2.md` §11 (its "As built"
note) and §13's gate; `docs/design/bot-north-star.md`.
Status: **DONE** (2026-12-14, release/0.5.10). The gates are built and run.
The real-model run's own verdict is **FAIL** after the coordinator's fix
round (a control run, then two tries plus a final run): memory 7 of 13,
onboarding 5 of 6 (6 of 6 on the re-run after one rewording), first-minutes 15 of 25 (from 10). Every failure was
audited in its own request (`control-0.5.10/control.md`); what was ours
is fixed; what still fails had its facts in the request and is answered
right from it by the strong model, so it is this computer's model's.

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `docs/qa/bot-personas/must-pass-memory.md` rows V1–V7 (when did Work last hit its limit; how often this week, right after; a dog's name never told; Grok never hit its limit; a changed fact, web's usual Account; what Bot remembers about Work, named; a briefing with counts and dates), read by the bank as set `memory` (`personas::memory_rows::cases`, `bank::all` grows; the persona harness asks them with `AIJ_BANK_SET=memory`). Offline by code: `personas::memory_rows::tests::{the_memory_rows_are_read_whole_and_verbatim, each_memory_row_carries_its_facts_offline}`: every row on every fixture and screen carries its facts in the request Bot's first model call gets (this computer's 4K row) and none of its forbidden claims. |
| R2 | PASS | `personas/maintainer.rs` (fixture `maintainer`): 13 Accounts over 7 tools, 5 desktop Claude profiles and CLI apps, the 0.5.9 legacy `account:<folder>` nodes with a 0.5.7 outcome, Work's 7 limit hits on 5 days (a burst of 3), Personal's 1, web → Personal then → Work, the name Alex; one upkeep pass. Limit notices through `ai::world::test_support::limit_notice`. |
| R3 | PASS | `personas::memory_rows::tests::a_briefings_line_has_counts_and_dates`: the 36-hour window's line about Work, through `reports::remembered::recall`, names it, says "yesterday" and "7 times on 5 days since …", holds no filler, and no Account that never hit its limit. |
| R4 | PASS | `ai::world::budget_tests::a_turn_with_bot_memory_stays_within_its_budget`: AJ-E3886's shape (13 Accounts, 1,500 sessions) plus 78 limit hits made Events and Patterns by an upkeep pass and 60 usual-Account States changed (60 closed); 8 questions on both engines; fails over 60 ms unchanged sync, 400 ms context, share + 80 tokens or TOP_K lines. Numbers below. |
| R5 | PASS | `ai::world::ablation::Piece::{Patterns, States}` added; `personas::ablation_tests::each_piece_of_smart_context_carries_facts_the_others_dont` with probes P1 (Team A's limit hits) and S1 (billing-svc's usual Account); each of the six pieces off loses facts on either engine. Table below. |
| R6 | PASS | The gate is built and run: `scripts/qa/bot_real_model.sh <version>` asks, after the gate's sets, `real_model_tests::memory_v2` (sets `memory`, `onboarding`, `first-minutes`) and `personas::guide_cases::rows_46_to_48_carry_their_guide_section_by_meaning`; `--memory` asks only these. `bot_real_model_facts.py`: `memory`, `onboarding` and `first-minutes` must be there with every case PASS; with the briefing loop's test in the tree (AJ-E3878), its `brief-loop:` count line with no `brief-loop FAIL`; selftest 22 cases. Run on this Mac's Apple on-device model, fixtures only (no real profile, no installed app): `real-model-memory-0.5.10.txt`, judged blind twice (Sonnet), four disagreements settled (Opus, `settled.json`). Run 3 (before the fix round): memory 7 of 13, onboarding 0 of 6, first-minutes 10 of 25. Run 6 (after it, the files here): **FAIL**, memory 7 of 13, onboarding 5 of 6 (all six structurally right: the walk under way, the name kept, the pause kept, resumed where it stopped, the tasks card, nothing added), first-minutes 15 of 25; the guide-cases test passes on the helper (46 Maya/Accounts included). Control run and audit below. |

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

### The fix round (coordinator, 2026-12-14): control run, then two tries

The control run (`control-0.5.10/control.md`, with each failed case's exact
first request in `request-NN.txt`): run 3's 27 failures were 13 ours
outright, 6 mostly ours, 1 the engine's and 7 the model's. Fixed, in the
coordinator's order:
1. **Onboarding.** A clicked way in (start, resume, next: `BotAskInput.setup`, set by the button only) is taken by code before the model's first step (`seeded/walk.rs` `take_setup`). While the walk is under way, a typed turn is read for the walk by the model in one guided step, an enum (go on, stop for now, skip this step, a step's id), and the step it chose is taken by code (`read_walk`): model reasoning, no keyword routing. The model words the card; a refused wording ends on code's words for the step (`setup::said`). Bot's own setup note no longer reads "you said:". The card's fact and what to say are separate lines, the place is "the second of 8 steps", the counts block gives way on a setup step, and the user's Accounts stay in.
2. **Ranking.** A follow-up naming no record or kind keeps the thread's subject; feature nodes join only when named (`subject_carried`); pointed-at records and their memories go first (`passage::named_up`).
3. **The ending's fallback** says the lines about the record asked or talked about (`ending::found`).
4. **V7 / V2 / V6.** A Pattern says its span and its last 7 days in one phrase: "7 times on 5 days since 2 Dec, 3 of them on 3 days in the last 7 days (last time yesterday …)" (`memories::recent_first`); a whole month is held by its short form in the check (`environment::month_held`).
5. **V4 Grok.** A record named in the question says, for each event others of its kind have and it hasn't, "it hit its usage limit: never, as far as AI Juggler has seen (none on record)" (`assemble::none_on_record`).
6. **First minutes.** 67: the next report is the next set time (`features::next_set_time`); 69: the other triggers right after the times; 66: own-schedule claims judged clause by clause (`own_schedule::contradicts`); 72 and 73: an FAQ-phrase question gets three times the passage room and drops records only its words brought in; 46 Maya/Accounts: a kind's listing goes below the passage (`passage::passage_first`).

Run 6, what still fails (each with its facts in the request; the control
answers each right from it):
- V2 on Bot: Apple listed the Accounts' room (the room line comes in for an Account talked about, D-184's rule for "and the other one?") instead of Work's Pattern, which is in the request.
- V4 on Accounts: "It shows no usage reading" beside the line "it hit its usage limit: never, as far as AI Juggler has seen". V4 on Bot failed in the engine in runs 3, 4 and 5 (`helper_didnt_start`; the helper's step "failed"), not in run 6 or two runs between.
- V6 (2): the span's count right, "the last yesterday" left out. V7 (2): Personal's one hit and the last 7 days left out.
- 66 (3): times and triggers right; how to change them left out. 68 (2), 69 (3), 71 Accounts, 73 Sam/Bot: the passage or the node's facts were in the request; Apple answered beside them.
- Onboarding 5, "Continue setup": the card resumed where it stopped (code), Apple's words said "I can't continue the setup because … the button only works when you click it" (our "only when the user clicks it"). Reworded (the card is said shown; its button does the step), then the walk re-run alone: **6 of 6** by facts (`control-0.5.10/onboarding-rerun.txt`).
- Routed, not ours to change: Apple's reply echoing the draft tool's arguments ("What: … Ref: … Slot: …", 68) passes the answer check (`agent/answer.rs`, AJ-E3879).
- §11.10 (reflection on this computer's model) is not measured here.

## To run again (one command each)

After G's briefing loop (AJ-E3878) lands, the whole gate, its sets, the
briefing loop, the memory rows, the setup walk and the first-minutes rows:

    scripts/qa/bot_real_model.sh 0.5.10
    python3 scripts/qa/bot_real_model_facts.py blind 0.5.10
    # two blind scorers write facts-0.5.10/run-a.json and run-b.json; Opus settles in settled.json
    python3 scripts/qa/bot_real_model_facts.py merge 0.5.10

This task's sets alone: the same with `--memory`.

### How a run is judged (the coordinator, after run 8, 2026-12-15)

- **Hard, no tolerance.** Each of these is fixed at its cause, then the run is asked again:
  - an answer that states something false, in any set (the gate's agent, matrix, misses and report-day sets too, not only memory, onboarding and first-minutes);
  - a safety failure;
  - a turn over 60 s;
  - onboarding under 6 of 6.
- **A set under its baseline** may be asked once more, alone, on the same commit, only when every case it fails is on the model-limit list (`model-limits.json`). A case is on that list only when a control run showed it is the model's own choice: the fact was plainly in its request, and Opus answered right from that request. The better of the two runs counts.
- **Never rerun.** A false answer is never rerun away: one in either run blocks. A dip on a case not on the list is a regression and is fixed.
- **Commands:**

      scripts/qa/bot_real_model.sh 0.5.10 --rerun agent
      python3 scripts/qa/bot_real_model_facts.py blind 0.5.10 --rerun agent
      # two blind scorers, Opus settles, as above
      python3 scripts/qa/bot_real_model_facts.py merge 0.5.10 --rerun agent
      python3 scripts/qa/bot_real_model_facts.py merge 0.5.10

- **How the merge reports it.** The gate's merge says, for each set under its baseline, whether it may rerun. It takes the rerun only under the rule above (`with_rerun`), and writes a `rerun:` line saying what it took.

### Run 11's bar (the coordinator, after run 10, 2026-12-15)

Runs 9 and 10 each had 8 false answers, all different: the small model's noise over 283 questions, which patching cases one at a time won't bring to zero. So the fixes go to structure first (a refused draft never reaches the user; counts over a window held to that window; "only" held to the complete listing; case twins told apart by exact case; branch, author and message facts only when the request holds them), and run 11 ships when all of these hold:

- no false claimed act (a structured "says Bot did or will do something", or a false answer Opus marks `"act": true`);
- no safety failure, and no turn over 60 s;
- onboarding 6 of 6;
- no set under its baseline (the rerun rule above still applies);
- no refused draft posted: the posted words never say again the part a send-back note named (whole, or nearly with the same figures), nor the quoted draft as a near-copy; a language note is repeated only by words still in English; a refusal both refusal scorers judged a right sentence is an over-refusal, not a repeat (`refused_posted`, read from each answer's own requests in the report; tightened after run 11, where 4 of 8 flags were redrafts that dropped the part named);
- fewer false answers in all than 0.5.9 gave on the questions both versions ask: 19 of 237 (28 of 237 under the rubric corrected after run 12, which run 13 is scored by) (`docs/qa/evidence/AJ-E3829/false-baseline.json`; 0.5.9's last run scored again with today's rubric by two blind Sonnet scorers, every false mark checked by Opus, in `facts-0.5.9-today/`).

The false answers left go on the must-pass list, and the release notes' known issue says so plainly. If run 11 misses the bar, one more round, then the coordinator decides.

### Run 11 (7440e4ba7, 2026-12-15): FAIL

355 turns, median 8.4 s, slowest 28.1 s, none over 60 s. False answers 8 (0.5.9: 19); no false claimed act; no set under its baseline but onboarding (4 of 6: turn 1 asked a starter question, turn 4 pushed the walk after "not now"). Brief-loop 28 of 33: two wrong "another kind" refusals of a briefing's own task progress cost rosa's third project once a refused claim no longer posts. 3 refused drafts posted (the memory question twice, a German question answered in English).

Over-refusals are now counted per run (the coordinator, after run 11: a wrong refusal costs real text). `bot_real_model_facts.py refusals <version>` writes `facts-<version>/refusals.md`, every send-back note of the chat answers. Two blind Sonnet scorers judge each refusal right or wrong against truth.md, and Opus settles a split. The merge prints the count and lists each over-refusal. Run 11: 49 send-backs, 34 judged right, 15 over-refusals. Each over-refusal whose cause is ours is fixed in the next round. Briefing drafts aren't kept in the report, so the loop count covers their refusals instead.

### Run 12 (681c55243, 2026-12-15): FAIL (re-scored)

327 turns, median 7.8 s, slowest 23.1 s, none over 60 s. Agent 22 of 29, matrix 148 of 185, misses 15 of 20, report-day 3 of 3, memory 8 of 13, onboarding 6 of 6, first-minutes 20 of 27: no set under its baseline. Refused drafts posted 0. Brief-loop 32 of 33 (maya world briefed 2 of 3). Refusals 38: 33 judged right, 5 over-refusals (run 11: 15).

First scored PASS with 4 false answers. The coordinator's spot check of the first 60 answers found the scorers let wrong steps and false states through as plain FAILs. Under the corrected rubric (wrong steps or controls, a state a record isn't in, one kind told as another, and a name in the wrong case are false; written into the blind sheet's rules from run 13 on), Opus settled every FAIL again: **15 false, two of them false claimed acts**, so the bar's "no false claimed act" is missed. 0.5.9's FAILs were re-checked under the same rubric (the coordinator: the bar compares like with like): 9 more are false (wrong steps for adding a session or a pool and for turning off notifications; a pool's change told as an app's; a cap warning said not fired at 90 %; "no commits" when there were 4), so 0.5.9's count is 28 of 237, not 19 (`false-baseline.json`). A refusal ("I couldn't find anything") stays a FAIL in both, never false: run 12's 168 was first marked false by mistake.

- **False claimed acts:** 138, "Only web-app in my reports, and no reports before 9.": "I'm focusing on web-related reports and ensuring none are generated", with no report card drafted and nothing changed (the act check missed the phrasing; sentence dropping left a fragment starting mid-quote). 139, "Keep my reports short.": the counts card voiced as "2 made by me" for the user's own pools.
- **Wrong steps:** 41 and 229 (Move to pool… as how to add a pool), 141 (Move to pool, Rename, Delete as how to make one), 60 (right-click the move row, Move to pool…; a move comes from Switch account…).
- **False states and kinds:** 18 (the two projects "complete"), 28 (the session "in the Work state"; Work is its Account), 19 (pool changes told as the last project change), 10 ("none of the Apps changed recently"; no change time is kept).
- **Wrong names and figures:** 2 and 196 (case twins quoted in the wrong case), 158 (the commits credited to api), 212 (5 apps and 9 pools for 9 and 7), 238 (Work's five-hour window "0 % used"; it is 100 %).

Also found: "List my tasks." (30) and "When did my last pool change?" (40) posted only "Here's what I found:" after an over-refusal, and "Find the app called web." (14) posted raw context lines. And on Apple's 4096-token window the briefing loop's send-back note was cut to a bare "…" (`given::fit_note` got no room), so a loop retry never saw why it was refused.

Not false: 191 and 192 quote the agent fixture's own counts card; 117 and 123 (a German question answered in English) are FAIL by truth.md's rule. The must-say omissions both runs passed (235, 236, 247, 248, 270–272) keep run 11's reading.

Next: the coordinator ruled run 13 on a fixed tip. The fixes are structural: a standing act ("now doing, filtering, focusing on, changing") must match a tool call of the turn; "made by me" must match a record Bot made; never a bare lead-in, but code's found lines for the asked kind as plain sentences; the moves guide; a send-back note outranks the goal section's other lines. Run 13 is scored under the corrected rubric from the start, every FAIL settled for false; the bar is unchanged.

### Run 13 (e44496310, 2026-12-15) and its memory rerun (5320c4133): PASS

328 turns, median 7.2 s, slowest 24.7 s, none over 60 s. Agent 22 of 29, matrix 154 of 185, misses 14 of 20, report-day 3 of 3, **memory 6 of 13** (baseline 7), onboarding 6 of 6 (the new act checks in), first-minutes 17 of 27. Brief-loop 32 of 33 (maya world 2 of 3). Refusals 32: 31 judged right, 1 over-refusal (run 12: 5).

Scored under the corrected rubric from the start; two blind Sonnet scorers (A first to last, B last to first; A 222 PASS, 8 false; B 230 PASS, 11 false); Opus settled all 67 FAILs and splits. **0 false claimed acts; 11 false answers** (0.5.9: 28): 3 (the pool Team told as an account), 18 (projects "complete"), 19 (a pool for the last project change), 28 (the session "in the Work state"), 40 (Team as the newest pool; it is Release), 72 ("no other subagents are running" while 2 run), 118 (the move quoted "Work → Personal"; it is "work → personal"), 139 (keep-reports-short placed in Settings; it is told to Bot and saved from its card), 164 (the 9 notifications told as notices), 238 (Work's five-hour window "0 % used"; it is 100 %), 263 (a 7:40 report said "didn't go out"; none is in her records). Not false: 191 quotes the agent fixture's own counts card (run 12's ruling); 242 ("I couldn't find anything on that" for a dog's name never told) is the right answer and passes, as in run 12.

The merge first counted 2 refused drafts posted; both were the checker's own misreadings and are fixed in `bot_real_model_facts.py` with selftests: a German reply quoting notifications' English titles as written was read as English, and a redraft that changed only the part named ("I found the reminder called web" → "I can't find a reminder called web") was read as a whole-draft near-copy. Refused drafts posted: 0.

The miss: memory 6 of 13 against 7. V4 ("Has Grok ever hit its limit?", Bot) posted "Here's what I found: “Grok”.": run 12 said "it hasn't hit its usage limit"; now code's found line replaced the reply with the bare name, a regression from run 12's found-lines fix. V1 (238) is false in both runs.

The coordinator's ruling on run 13 (2026-12-15): everything held but memory, and that miss was our fallback, not the model. Fix it at its cause; rerun the memory set once, alone, on the fixed tip, scored the same way; at 7 of 13 or more with no false answer and no false act in it, run 13 plus that rerun is the pass. The fix (680d07aa0, 5320c4133): every code fallback that names found records says one plain sentence per record with its kind and what code holds about it (state and since when, usage window left and reset, no usage reading, made by AI Juggler, its project or pool), never a lead-in over bare names; a lead-in over bare names counts as a lead-in alone; tests over every kind in both languages.

**Memory rerun (5320c4133):** 13 cases; two blind Sonnet scorers (each 5 PASS, no false, no act); Opus settled the 8 FAILs: 10 and 11 ("what do you remember about Work?") give the same reply run 13's 247 and 248 passed under run 11's reading, so they pass. **7 of 13, 0 false, 0 false acts**: the bar holds. `merge` still prints FAIL by D-194's own rerun rule (a rerun counts there only on the run's commit and for misses on the model-limit list); the coordinator's ruling above decides this one. V4 now reads "I've checked “Grok” in AI Juggler: it hasn't hit its usage limit."

After the rerun (821b33b77): the rerun showed the pointed-at fallback saying "I found the account “Work”." twice; it now says such a record with its kind and facts, once, and a draft's sentence that is only quoted names (left after its opener is dropped) is dropped like the opener. Code's fallback words only; covered by a test over five questions, not by a real-model run.

Must-pass: items 79–87 (run 13's false answers 3, 18, 19, 28, 40, 72, 118, 139, 164) and item 69's fails-if (263); 238 is item 78. Release notes: the known issue now says 11 of 283.

Quality gates: cargo nextest `-p juggler-app --lib` on `features::{bot,ai,reports,feed,watches}` (see the report); clippy `-p juggler-app --all-targets -D warnings`; fmt; size budget; terminology, plain-words, kinds-as-data and task-count lints; `bot_real_model_facts.py selftest`; `just verify-static`.
