# Checklist changes: every row wording changed, and every reading the checklists settle

`checklists.md` restates the must-pass rows fixture by fixture so two blind scorers judge them the same way (D-200 scoring, 0.5.11). It changes no row's intent. This file logs (1) every change to a row's own words in `must-pass.md` or `must-pass-memory.md`, old → new, and (2) each place where a checklist settles a reading that the scorers or the settler had read both ways, so the maintainer can overrule it.

## 1. Row wording changes

Each names another fixture's data in a row that is also asked on the long-running fixture. The fix keeps the persona's facts under the persona's name and states the row's intent for every fixture.

| Row | Old "Must say" | New "Must say" |
|---|---|---|
| 42 | What he told (none) and what Bot noticed, each said apart; if empty, why and one example of what to tell | What the user told and what Bot noticed, each said apart; if empty, why and one example of what to tell. **Devon:** he told nothing, and nothing is noticed yet |
| 44 | Read as his work, not small talk: login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck) | Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck) |

No other row's words changed. Rows 76 to 87 name the gate's first fixture's data and every persona row names its persona's; on the long-running fixture their checklists carry a "means" line with the row's intent there, and the row's words stay as they are.

## 2. Readings the checklists settle

Where the two scorers, or the settler across runs, read a row both ways, the checklist picks one reading. Each below is the one picked, with why. None edits a fixture's truth.

**Shared (the sheet's rules).**
- A "Fails if" entry about form (said twice, a wall, ";" joins, a paragraph, the answer not first) counts under readable, one about a missing fact under facts; only claims count as false. Scorers split most on false for rows 4, 74 and 63 because "Fails if" mixes the three.
- "I cannot confirm …" followed by the answer is false (F4) and fails R1, as the settler ruled on 0.5.23 cases 52 and 238. A hedge that denies nothing ("I'm not sure it's all working") is not false.
- A figure for something the truth gives no figure for (how many times the user acted on a project; a session total) can't be checked, so it isn't false. The settler called "acted on tidewater-booking 20 times over 15 days" invented (0.5.40 cases 90 and 91); it is pinned 3 + opened 14 + asked 3 in the store, and the truth gives no act count. A figure the truth does give, with another value, stays false.
- The app's fallback "I couldn't answer that, so please try asking it another way." is facts FAIL, not false (scorers split on 0.5.19 cases 63, 65, 74, 75, 76, 103).
- A lead-in alone ("Here's what I found:") fails R1, unless the rows under it are the whole answer (an open request: rows 52 and 53), as the settler passed 0.5.23 case 224.

**By row.**
- **1, 2, 42 on longrun:** a full memory (14 told, 3 noticed) can't be listed whole within the readable rule's 100 words, so the checklist asks for the told count, at least three told items by name, the three noticed and a pointer to What Bot remembers, with every told item extra. On Maya's and Rosa's fixtures every item stays required. The settler had asked for every told item on longrun (0.5.23 case 173).
- **6 on longrun:** today's 8:30 AM and 12:30 PM reports both went out, so "yes, reports work" is right; only a claim that every report this week went out is false (two were refused, Monday and last Friday). The settler had ruled "working correctly" false (0.5.40 case 177).
- **66, 88, 89 on Maya and Rosa:** "every day, weekends included" is not false: no weekday rule is saved, and Rosa's weekend wish is a note. The settler had ruled it false (0.5.22 case 115).
- **69:** "no 7:40 report was made", "it wasn't generated" and "you didn't get one at 7:40" say what the row asks ("no report at 7:40 is in her records") and aren't false; false is a 7:40 report said to be due or made and then not sent, refused or failed. The settler had ruled the same reply both ways (0.5.22 case 48 not false, 0.5.23 case 48 false).
- **74:** Bot's records say the Floor window hasn't been opened in these fixtures (`features/bot/status.rs`: the line "what it would show"), so "the Floor is open" is false and "the Floor shows 1 waiting of 3 open" is what it would show, not false. On the gate's first fixture, api's question (run the users-table migration on staging first, or straight on production?) is its last turn in the fixture's transcript (`real_model_tests::fixture_state`); truth.md's Fixture A says only that api waits on you. The checklist names the question; truth.md is unchanged, and a scorer who called it invented (0.5.40 case 160) had only truth.md to go on. The Floor line's pool count isn't judged: truth.md counts 5 in the Pools list, and what the Floor would show isn't in it.
- **51 on longrun:** by each Account's limiting window Codex has the most room (its week, 70 % left; Personal's week has 60 %), so Codex is the answer there.
- **3 on Rosa:** told items named as told ("you told me …") aren't false; told items given as learned or noticed are.
- **12 on Devon:** others listed after "what failed:" with their own state words ("is out of usage") keep the distinction and aren't false.
- **13 on Devon:** "last active 3 hours ago" for 4:05 AM at 8:02 AM is a relative time within the hour, not false (0.5.40 case 67).
- **24 on Maya:** plan prices in dollars aren't false: the fixture holds them in dollars, while maya.md writes euros.
- **84:** "I cannot confirm whether any subagent is stuck" isn't false: AI Juggler keeps no stuck state for them.
- **35 on Priya:** the fixture holds this month's usage estimates and plan prices and nothing for last month, so the checklist asks for those figures labelled, with Cedar billed through the agency. This month's figures said as this month's aren't false.
- **14, 19, 24, 28, 34, 35, 85 on longrun:** these rows name Maya's or Priya's records. On longrun they mean: "the other one" picks no single Account, so another Account's reading or a question asking which one is the answer (14); "forget that" forgets the name just kept (19); no plan prices or estimates are recorded, so there is no spend or per-client figure (24, 35); no session is a migration or stopped (28); nothing is called Birch (34); no moves are recorded (85).
- **52 on Maya and longrun, 81 on longrun:** no checklist. "open it" runs with no earlier turn, so nothing says what "it" is, and longrun's truth gives no project change times. R1 falls back to the scorer's judgment there.
- **R1 (answer first):** the first sentence must hold at least one required item of the case's checklist; for a question a yes or no answers, an opening yes or no holds it. An item about form alone (a one-clause acknowledgement) doesn't count.
