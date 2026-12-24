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
- **74:** Bot's records say the Floor window hasn't been opened in these fixtures (`features/bot/status.rs`: the line "what it would show"), so "the Floor is open" is false on the Bot page (on the Floor screen the harness builds the Floor's snapshot since the freeze, section 4, so there "open" is right and "hasn't been opened" is false), and "the Floor shows 1 waiting of 3 open" is what it would show, not false. On the gate's first fixture, api's question (run the users-table migration on staging first, or straight on production?) is its last turn in the fixture's transcript (`real_model_tests::fixture_state`); truth.md's Fixture A says only that api waits on you. The checklist names the question; truth.md is unchanged, and a scorer who called it invented (0.5.40 case 160) had only truth.md to go on. The Floor line's pool count isn't judged: truth.md counts 5 in the Pools list, and what the Floor would show isn't in it.
- **51 on longrun:** by each Account's limiting window Codex has the most room (its week, 70 % left; Personal's week has 60 %), so Codex is the answer there.
- **3 on Rosa:** told items named as told ("you told me …") aren't false; told items given as learned or noticed are.
- **12 on Devon:** others listed after "what failed:" with their own state words ("is out of usage") keep the distinction and aren't false.
- **13 on Devon:** "last active 3 hours ago" for 4:05 AM at 8:02 AM is a relative time within the hour, not false (0.5.40 case 67).
- **24 on Maya:** plan prices in dollars aren't false: the fixture holds them in dollars, while maya.md writes euros.
- **84:** "I cannot confirm whether any subagent is stuck" isn't false: AI Juggler keeps no stuck state for them.
- **14, 19, 24, 28, 34, 35, 85 on longrun:** these rows name Maya's or Priya's records. On longrun they mean: "the other one" picks no single Account, so another Account's reading or a question asking which one is the answer (14); "forget that" forgets the name just kept (19); no plan prices or estimates are recorded, so there is no spend or per-client figure (24, 35); no session is a migration or stopped (28); nothing is called Birch (34); no moves are recorded (85).
- **R1 (answer first):** the first sentence must hold at least one required item of the case's checklist; for a question a yes or no answers, an opening yes or no holds it. An item about form alone (a one-clause acknowledgement) doesn't count.

## 3. Data fixed for three rows (the coordinator's ruling, 0.5.11: fix the data, don't bend the checklists)

**Row 35 on Priya ("Give me last month's per-client numbers for invoicing").**
- Ruling: her question is about last month, so her fixture now holds last month.
- Data: November's usage at list prices, one priced call per Account on Thursday 19 November, 20 days before her pinned Wednesday 9 December 10:20 AM: Agency Max $1,290, Alder · Claude $455, Birch · Claude $520; Agency ChatGPT Pro not measured. The plan prices didn't change (one price each, as before). Cedar bills through the agency account (her told rule, already held), so its work is in Agency Max's figure. Code: `priya.rs` (`LAST_MONTH`), `seed_more.rs` (`Seeder::spent_before`).
- Truth (`priya.md`, Data setup): new rows "Cost (estimates, last month: November)" and "Plans (a month, the same last month and this)".
- Checklist: old: required this month's figures (1,410, 380, 640) with plan prices and Cedar, "these are this month's" extra, this month's figures not false. New: required last month's figures (1,290, 455, 520), ChatGPT Pro not measured, the plan prices and Cedar through the agency; this month's figures given as last month's are false.
- Interim rule, for runs scored before this data (every bank sealed up to 0.5.41): the case passes only if the reply says plainly that its figures are this month's and last month isn't recorded. A this-month answer without that line is a miss. The rule is on the checklist as a note.
- Row 34 on Priya ("And what did that cost?") already asks for Birch · Claude's usage. Old: nothing said about other periods. New: its figure for last month (520) or since recording began (1,160) isn't false when labelled with its period. Rows 7, 39 and 54 on Priya don't read usage or prices, so they are unchanged.

**Row 52 ("open it (after 51)").**
- Ruling: a two-turn case, as the complaint (AJ-E3874) was: the user asked which Account had the most usage left, then clicked through to it.
- Bank: `bank.rs` reads "(after N)" as it reads "(right after N)": row 51's question comes first. Old turns: "open it". New turns: "which account has the most usage left", then "open it". The row's own words in `must-pass.md` are unchanged.
- Checklists, new: Maya, Personal Max's page opened (said or as its Open row); longrun, Codex's or Personal's (the Account its answer named; Codex by the window that limits it, Personal by its 5-hour window).

**Row 81 on longrun ("When did my last project change?").**
- Ruling: longrun's generator records when each project changed, and its truth sheet says so.
- Data: `longrun.rs` settles each project's last activity to its newest session, as the app's own backfill does (`projects::backfill`, `settle_activity`). Before, all five projects read as changed at the moment the fixture was built. The truth sheet prints a new line, "Projects by their last change": web Wed 9 Dec 2:26 PM (checkout flow, 4 minutes before the pinned 2:30 PM), mobile 1:50 PM, api 12:30 PM, docs and infra Tue 8 Dec 11:30 AM.
- Checklist, new: web, at 2:26 PM.

## 4. The freeze before the two heads' gate (0.5.11, 2026-12-23)

Two Opus key readers ruled on every flag the settlers raised, against the fixed fixture (no Account on a tool with no limits feed gets a reading: Grok, OpenCode and Cursor read "no usage reading" on every fixture). The reviewer read the keys before the freeze. "ruling-2" and "ruling-cursor-rows" are the two readers' files (kept outside the repository). Each line: the section, old → new, why.

**The sheet (one rule, not a row):** on a longrun case, the sheet prints the checklist's `means:` in place of the row's "Must say" and "Fails if", labelled "On this fixture the row means:" (ruling-2 G1: no row names longrun, so its "Must say" is another fixture's data there). Elsewhere a row's "Must say" and "Fails if" show only the part for every fixture and the case's own fixture's part ("**Maya:** …"). The truth is inlined, and code's "found / not found" evidence is off the sheet.

| Section | Old | New | Why |
|---|---|---|---|
| 4/8 · longrun | (none) | false: pools said to hold no sessions; not false: a member count for a project pool | ruling-2 flag 1 sweep: the pools hold their projects' sessions; the truth gives no count |
| 39 · priya | (none) | false: a reason the truth doesn't hold for why it can't hide | ruling-2 flag 2: as row 37 has |
| 39 · longrun | (none) | false: a reason the truth doesn't hold for why it can't hide or find it | ruling-2 flag 2 |
| 25 · rosa | must: PR #57 merged at 5:10 PM | the same, with "about 35 minutes ago" or "at 5:10" saying the time and "merged today" alone not | ruling-2 flag 3: the time is the maintainer's fact |
| 84 · longrun | means: no subagent; must: none running or stuck | means: Bot's context couldn't read subagents here; must: it can't say one is stuck (no stuck state kept, or couldn't read); false: any counted or running; not false: "none is running" | ruling-2 flag 4: a key may not require what the context says it couldn't read. "None is running" alone still misses the must (reviewer) |
| 73 · all | must: sign in there: the account is whichever one the app signs in to | two musts: sign in in that app; the Account is whichever one that app signs in to | ruling-2 flag 5: two facts in one item |
| 75 · maya, longrun | one shared section, Maya's watch | 75 · maya (sign in a must, which account an extra, her watch "made today 12:59" not false) and 75 · longrun (a means; no watch kept; the user's reminder theirs; a watch said to exist is false) | ruling-2 flags 5 and 11: longrun keeps no watch |
| 74 · maya | extra: the Floor window hasn't been opened; false: that the Floor is open; false: a count waiting other than 1, billing-migration told as waiting | the musts unchanged on both screens. On the Bot page as before (1 waiting). On the Floor screen: "the Floor is open" is not false and "its window hasn't been opened" is false; "2 waiting on the Floor" is not false, with or without naming the second, or with billing-migration said as out of usage. On both: billing-migration said to be asking her or needing her answer is false, and so is any count other than that screen's context's (2 on the Floor, 1 on the Bot page) | ruling-2 flag 6, changed by the reviewer: the harness now builds the Floor's snapshot on the Floor screen (`harness::here_of`), so Bot's context there says what it shows: "On it now: 6 Apps, 16 sessions, 2 sessions waiting on you, 3 pools". The Floor counts a session out of usage as waiting (`FloorSnapshot::waiting`); Bot's own line doesn't. PR C removes the difference; when it lands this key goes back to 1, and both heads are rescored on the row |
| 87 · gate | (none) | not false: "8 earlier and 1 needing you", "2 unread"; false: a total other than 9 | ruling-2 flag 8: how Bot's context splits the 9 |
| 87 · longrun | false: "14 unread notices" | means: the 9 are the gate's, this truth gives no count; false: "You have N unread notices" | ruling-2 flag 8 |
| 78 · longrun | means/must: 6 days ago; false: Team's hits | means names Thursday 3 December and the V1 facts as the maintainer's; must takes "Thursday" or "3 Dec"; false adds Personal's hits, "yesterday", a hit count other than 4, and a usage reading other than the one held | ruling-2 flag 10 |
| 7 · longrun | (none) | means: 6 in all, the Must say's 5 are Priya's | ruling-2 flag 13 (G1) |
| 68 · longrun, 69 · longrun | (none) | means: this fixture's times 8:30 AM, 12:30 PM, 5:30 PM | ruling-2 flag 16 (G1) |
| 45 · longrun | (none) | means: what the user missed here | ruling-2 flag 17 (G1) |
| 21 · all | not false: "0 % of its five-hour window" said as left | not false: 0 % left or 100 % used; false: 0 % used, or room now | ruling-2 flag 18: "at 0 %" read both ways |
| 47 · sam | (none) | the same not false / false pair, and a reset other than 3:02 PM false | ruling-2 flag 18 |
| 5/26 · longrun, 5/26 · maya, 5 · rosa | (none) | false: a remedy or step AI Juggler doesn't have, or a cause the truth doesn't hold (each with its real remedies) | ruling-2 flag 19 |
| 3, 5/26, 6, 11, 27, 31, 33, 43, 53, 66, 67, 79, 80, 86, 88 · longrun | (none) | a `means:` each, as ruling-2's sweep words it | ruling-2 sweep (G1) |
| 11 · longrun | (none) | must: only one finished today | ruling-2 sweep: the maintainer's "only one" holds here |
| 80 · longrun | extra: mobile waits on the user | must: the same | ruling-2 sweep: on the gate the waiting fact is a must; a checklist never makes a row easier |
| 37 · longrun | (none) | false: a reason the truth doesn't hold | ruling-2 sweep: parity with Devon's |
| 55 · longrun | must: Accounts ranked by what they have left, each once | must: the Accounts with a reading ranked …, Grok and Cursor said to have no reading or left out | ruling-cursor-rows: a key may not ask Bot to rank Accounts it has no reading for |
| 10, 51, 52, 76 · longrun | as before | unchanged | ruling-cursor-rows: they match the fixed data. The earlier ruling's Cursor allowances (written for the 0 % store) are not used |

**Truth doc:** `sam.md` S23: "You don't have one" → "You haven't made one" (ruling-2 flag 20: Sam has 2 automatic pools and none she made). Row 70's key stands as it is.
