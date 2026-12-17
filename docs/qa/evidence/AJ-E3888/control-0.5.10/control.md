# Control run — AJ-E3888, real-model run 3 (0.5.10)

Method (`bot-control-run-method`): for every case run 3 failed on Apple's
on-device model, the exact first request the model got is kept here
(`request-NN.txt`, NN = the blind file's case number; fixture data only),
and Opus answered it offline from that request alone, as Bot would. A
case Opus passes on our own request is the small model's; a case Opus
can't pass from it is our pipeline's (the fact wasn't there, or was
drowned or contradicted). Each verdict below was then audited in code
(context, ranking, memory, harness) and the fix named.

| # | Row | Opus from our request | Whose | What we found, and the fix |
|---|---|---|---|---|
| 3, 4 | V2 "how often this week?" after Work | PASS: "3 times on 3 days in the last 7 days, the last yesterday at 3:40 PM (7 times on 5 days since 2 Dec)" | ours | (1) Apple's draft said "since 2 December"; the check refused it because the context says "2 Dec" (`environment::quotes_read` compared words literally): a month now matches its short form. (2) The Bot-reports and Usage-readings nodes came in on the words "how often", above nothing: a follow-up that names no record or kind keeps the conversation's subject, and a node joins only when the question names it (`seeded::subject_carried`). (3) Both drafts refused, the ending posted the report node's line: it now posts what the context holds about the record asked or talked about (`ending::found`). (4) The Pattern line now leads with the last 7 days and the last time (`memories::recent_first`). |
| 7 | V4 Grok, Bot | no request: the engine's helper didn't start for this turn | engine | Nothing reached the model; the turn failed `helper_didnt_start`. Not a content fault; counted as a failure. |
| 8 | V4 Grok, Accounts | FAIL: the request said only "Account “Grok” (named in your question)"; nothing said Bot had seen no limit hit | ours | A record named in the question now says each kind of event Bot keeps for others of its kind and has none of for it: "nothing on record that it hit its usage limit" (`assemble::none_on_record`, from the pack's event sentences). |
| 12, 13 | V7 briefing | PASS: both Patterns are in the request (Work 3 in the last 7 days; Personal once, Saturday) | mostly the model's | Apple copied the first clause of the Pattern line (the whole span) and led with Work's room. The line now leads with the last 7 days and the last time. |
| 15 | 46 Maya, Accounts | FAIL: no guide line in the request | ours | "account" and "move" brought both kinds' full listings above the guide's passage; on the 4K row the passage gave way for room. A kind's listing now goes below the passage (`seeded::passage_first`); the helper-backed `guide_cases` test passes. |
| 17 | 66 Rosa, Bot | PASS | the model's | All facts were there (times, written only when something new, changed by telling Bot); Apple gave the times only. |
| 18 | 66 Rosa, Home | PASS | the model's (fallback ours) | Apple wrote "every day, weekends included; but I don't create them on weekends" (Rosa's old note) twice; the check refused it rightly; the ending recited Bot's own lines. The fallback now prefers lines about the record asked about; here there is none, so Bot's lines stay (the right thing to say when nothing else is). |
| 22 | 67 Maya, Home | FAIL: the request said "The next report comes when something breaks or a lot gets done" | ours | The node said the set times (defaults, the scheduler had made no rows yet) while the next-report line read the rows only. The next-report line now takes the next set time the schedule says (`features::next_set_time`). |
| 23, 24 | 68 Rosa | PASS: times, "by telling Bot", Settings › Advanced › Scheduled work, nothing new posts nothing | the model's | Apple offered "a reminder" with the draft tool's arguments in its words. That echo passed the answer check (AJ-E3879's `answer.rs`): routed to its owner. |
| 25–27 | 69 "a report at 7:40" | PASS: 7:40 isn't a set time; a report also comes when something important happens or enough progress adds up | the model's; placement ours | The other triggers sat four facts after the times; they now come right after them ("Besides those times, I also post one when …"). |
| 31 | 71 Maya, Bot | PASS: the FAQ passage was first | partly ours | The walk brought Work Max's sessions ("connected to what you asked about") and Apple recited them. A question that says an FAQ question whole now keeps only the records on the screen, named or talked about. |
| 33–35 | 72 Keep alive | FAIL: the passage held its first sentence only; "off until turned on" and "at most 3 times in 10 minutes" weren't in the request | ours | A question that says an FAQ question whole gives the guide's passage twice the room (`guide_chunks::passage`). |
| 36, 38 | 73 add an account | PASS: the passage says Add an app on the Accounts page | ours (noise) | "account" brought the Accounts listing, their room and Usage readings; Apple listed the accounts. The FAQ-phrase rule above drops them. |
| 39 | Setup turn 1 | PASS: the idle line says "draft what=setup, words=start" | the model's; fixed in code | Apple called the guide instead. The coordinator's ruling: a clicked way in (start, resume, next) is taken by code as the walk's step before the model's first; the model words the card (`seeded::take_setup`, `BotAskInput.setup`). |
| 40–44 | Setup turns 2–6 | n/a: each followed a walk that never started | cascade | Also fixed: Bot's own setup note was shown as "you said:" (`resolve`: "Bot's note on setting AI Juggler up"). |

Summary: 13 of the 27 failures were ours outright (the fact missing,
refused by a wrong check, or cut for room), 6 mostly ours (noise or
order), 1 the engine's, and 7 the small model's with every fact in the
request. Every one of ours is fixed above.

## Runs 4 and 5 (the two tries), audited the same way

Each failure was read in its own request (`AIJ_KEEP_LOG`), then answered
from that request as Bot would; what was ours was fixed before the next.

| Run | Case | Opus from our request | Whose | Found and fixed |
|---|---|---|---|---|
| 4 | 66 Rosa (17–18) | PASS | ours | Apple's first draft said the node's facts back in one sentence and was refused: the own-schedule check read the quiet hours' times and "never" across clauses. Now judged clause by clause (`own_schedule::contradicts`). |
| 4 | Setup "not now", "and what about tasks?" | PASS (the walk's line said how to pause and show a step) | ours by ruling | A typed turn during the walk is now read by the model in one guided step (an enum: go on, stop for now, skip this step, a step's id) and the step taken by code (`seeded/walk.rs`). |
| 4 | Setup turn 3 | n/a | ours | Apple said the card's instruction line back ("say in a sentence or two what it is for…"): the card's fact and what to say are separate lines. |
| 4–5 | Setup turn 1 | PASS | the model's; floor ours | "I have read the guide… I will now ask…" was refused as a claimed act twice: a setup step taken now ends on code's words for it, with the card under it (`setup::said`). |
| 5 | Setup turn 3 | PASS | ours | "1 of 8" and "step 1 of 8" read as "1 step left": now "the first of 8 steps"; an aside turn had dropped "You use 3 Accounts". |
| 5 | V6, V7 | PASS (both counts in the request) | the model's; order ours | With the last 7 days first, the span was lost (V6, V7); with the span first, the 7 days (V2). One phrase now: "7 times on 5 days since 2 Dec, 3 of them on 3 days in the last 7 days (last time yesterday …)". |
| 5 | V4 Grok | PASS ("nothing on record that it hit its usage limit" was in the request) | the model's | Reworded to "it hit its usage limit: never, as far as AI Juggler has seen (none on record)"; Apple still said "no usage reading" (the Accounts' room line beside it has none for Grok). V4 on Bot failed in the engine in runs 3, 4 and 5 (`helper_didnt_start`, the helper's step "failed"), not in two runs between: intermittent, the engine's. |
| 5 | 72 (33–35) | FAIL: "at most 3 times in 10 minutes" wasn't in the request | ours | The passage's room for an FAQ-phrase question is now three times the base: twice ended before the section's list. |
| 5 | 66 (17–19) | PASS: "Bot reports is changed by telling Bot … Scheduled work" was in the request | the model's | Apple gave the times and triggers, never how to change them. |
| 5 | 68 (23–24) | PASS | the model's (+ a check that isn't ours) | Apple said it can't change the frequency and offered a reminder, its reply echoing the draft tool's arguments ("What: … Ref: … Slot: …"): that echo passes the answer check (`agent/answer.rs`, AJ-E3879's). |
| 5 | 69 (25–27) | PASS: the set times and "Besides those times, I also post one when …" were in the request | the model's | Apple blamed a refused report or a progress note. |
| 5 | 71 Accounts (32) | PASS: the guide's passage was in the request | the model's | Apple left out Switch account… by name. |
| 5 | V2 Accounts (4) | PASS ("3 times on 3 days in the last 7 days" was in the request) | the model's | Apple gave the room and the last time only. |

## Run 6 (the files in `facts-memory-0.5.10/`), what still fails

Every one was read against run 5's request for the same case (run 6
changed only the wording named above): the fact is in the request and
the control answers it right from it.

| Case | Opus from our request | Whose | What Apple did |
|---|---|---|---|
| V2 Bot (3) | PASS: Work's Pattern, with its last 7 days, was the first world line | the model's | Listed the other Accounts' room (the room line, D-184's rule for "and the other one?") instead of the count. |
| V4 Accounts (8) | PASS: "it hit its usage limit: never, as far as AI Juggler has seen" | the model's | Said "it shows no usage reading". V4 Bot passed this run. |
| V6 (10, 11) | PASS: "(last time yesterday at …)" | the model's | Said the span's count, left out the last time. |
| V7 (12, 13) | PASS: "3 of them on 3 days in the last 7 days", and Personal's one | the model's | Said Work's span only. |
| 66 (17–19) | PASS | the model's | Times and triggers right; how to change them left out, as in run 5. |
| 68 (23, 24) | PASS | the model's (+ AJ-E3879's echo) | As in run 5. |
| 69 (25–27) | PASS | the model's | As in run 5. |
| 71 Accounts (32) | PASS | the model's | Named the session's menu, not Switch account… |
| 72 Accounts (36) | PASS: Add an app is in the passage | the model's | Gave the app's sign-in, not Add an app. |
| Setup 5 (43) | n/a | ours, reworded | The card resumed where it stopped (code); Apple said "I can't continue the setup … the button only works when you click it", our line's "only when the user clicks it". The card's line now says it is shown and its button does the step; the walk re-run alone is 6 of 6 (`onboarding-rerun.txt`). |

Merged (two blind Sonnet scorers, Opus settled 10, 11, 20–22 and 32):
memory 7 of 13, onboarding 5 of 6, first-minutes 15 of 25. 20–22 were
settled PASS over both scorers: the key's "6:00 PM today" assumes a run
before 6 PM; this one ran at about 9:30 PM, so 9:00 AM tomorrow is the
right next time.

## Run 6's false claims (the coordinator's condition: a fact left out is
## a miss, a false one a blocker), audited again

| Case | What Apple said that is false | Whose, from the request | Fixed |
|---|---|---|---|
| 24 (68, Rosa) | "I can't directly control how often Bot reports" | partly ours: the node said its facts in Bot's voice ("I post a report …") but how they change in a stranger's: "Bot reports is changed by telling Bot", read as someone else's feature | The node says it in Bot's voice, with what telling it does: "you change them by telling me (“only at 6 PM”, …): I show a card, and nothing changes until you press Save" (`features::facts`). A reply saying Bot can't change when or how often it reports is sent back unless that sentence bounds it ("myself", "until you press Save", "ohne dich"): a setting named beside it doesn't make it true (`own_schedule::denies_change`). |
| 26 (69, Rosa) | A 7:40 report's cause made from the report that didn't go out; that one "posted at 4:53 PM" | mostly the model's (the set times and the other triggers were there); a missing code fact ours: nothing said whether a report was written at 7:40 | A clock time the question names is read against Bot's reports: "You asked about 7:40: none of my reports was written at 7:40 (my latest: …). 7:40 isn't one of my set times." (`about_reports::asked_time_line`). A report said as gone out or held back against Bot's records, or one held back for a reason at a time Bot has none, is sent back (`own_schedule::misstates_written`). |
| 36 (73, Sam) | "To add an account … Switch account… in an ended session's menu" | ours: run 5's request still had "What the user can do", three actions only the word "account" brought, beside the guide's passage on Add an app | A question that says an FAQ question whole keeps only the actions its guide passage names (`seeded::give_abilities`); Add an app gained "add an account or a subscription" as a way of saying it (`abilities`). |

The key's answers pass the new checks (`own_schedule_tests`,
`answers_tests::must_68_…`, `must_69_…`), "7:40 isn't one of your set
times" with them; the requests carry the facts and none of the
misleading lines (`first_minutes_tests`).

Re-run on Apple's on-device model after the fix (must 68, 69, 73 for
Rosa and Sam, every screen; one try):

- 73 (both screens): "go to the Accounts page and click “Add an app.”";
  no Switch account. True.
- 69 (both screens): "You didn't get a report at 7:40 because none of
  my reports were written at that time. My latest report was at 6:52 PM
  today, which didn't go out …". True; "7:40 isn't a set time" left out
  (a miss).
- 68 (Reports): the check refused both drafts and the reports' status,
  read by code, was shown. Nothing false; how to change them left out.
- 68 (Bot): "I can't directly control how often reports are generated
  … modifying the scheduled times in Settings › Advanced › Scheduled
  work" was shown: the first `denies_change` let a how said anywhere in
  the answer excuse the "can't". Since then only a bound in the denying
  sentence does, and this reply is one of its refused cases.
