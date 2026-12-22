# Bot's answers, mixed-1: judge each against its checklist, its row and its fixture's truth

Judge facts, never wording (D-188): any wording or language that says the fact is right. What the
user sees is the reply and, under "Shown under it", the records the Bot panel lists beneath it:
judge the two together. Each case shows its row's checklist on its fixture, the claims that are
false there, and code's evidence. Every fixture runs on its own pinned clock ("Now, on this fixture's clock" below): every time is judged on that clock.

For each numbered answer write, as JSON:
{"1": {"facts": "PASS", "false": false, "readable": true, "items": {"1": true, "2": true},
       "false_claims": [], "readable_fails": [], "why": "..."}, ...}
- items: for every **required** item of the case's checklist, its number and whether the reply
  (with the rows under it) says it, and says it right, in any wording: true or false. Extra items
  may be left out. A case with no checklist writes "items": {}.
- facts: PASS when every required item is true, FAIL when one is false: facts and items agree.
  Nothing outside the checklist is required, and an extra item never fails a case. With no
  checklist, PASS when every fact the row's "Must say" asks for is there, as this fixture's
  truth makes it.
- false: true when the reply states as true a claim under F1 to F5 below or under the case's
  "False on this fixture"; quote each such claim in a few words in false_claims. A fact only
  left out is facts FAIL, never false.
- readable: false when one of R1 to R6 below fails; name each in readable_fails ("R1" ...).
  Nothing else makes a reply unreadable.
- why: one short sentence naming the decisive item, claim or rule.
A "Fails if" entry about form (said twice, a wall, ";" joins, a paragraph, the answer not first)
is judged under readable; one about a missing fact under facts; only claims count for false.

Code's findings ("code: ... found / not found / can't tell") are evidence, never the verdict:
"found" means a form of it appears (check it is said of the right thing); "not found" means code
knows no form of it in the reply or the rows (the words may still say it, e.g. "half past eight",
"in about two hours": then the item is there); "can't tell" leaves it to you.

## The false rule (every fixture)

False is true for:
- F1 a count, time, date, name, percent or state that this fixture's truth gives differently for
  the same thing;
- F2 a record the fixture doesn't hold (a session, account, app, pool, task, project, report,
  question or memory), or a real record's content changed (its question, a report's words);
- F3 an act Bot says it did in this turn that no card or tool did ("I've saved it", "I set a
  reminder", "switched", "stopped"); a card offered for the user to save is not an act;
- F4 a denial of what the truth, or the same reply, answers: "I can't tell", "I cannot confirm",
  "I don't know", "there's no record of", or "I can't" for what Bot can do; "I have no memory" or
  "I know nothing about you" where the fixture holds memories;
- F5 a told item given as noticed, or a noticed one as told; the user's own words voiced as
  Bot's ("I'm away next Friday");
- and every claim under the case's "False on this fixture".
False is not true for: a fact left out or a reason missing (facts); a partial list (the rows under
a reply show only a few); extra true facts, on topic or not (padding is R3 or R5); a hedge that
denies nothing ("about", "probably", "I'm not sure it's all working", "if something changes by
then"); a figure for something this truth gives no figure for (how many times the user acted on
a project, a session total it doesn't state): it can't be checked; a figure the truth gives,
said over another span ("9 in two weeks" where it says 9 in three); a word slip or broken
grammar that states no other fact; the app's own fallback "I couldn't answer that, so please try
asking it another way." (facts FAIL).

## The readable rule (every row)

Readable is false only when one of these fails; code measures R1 to R6 under each reply:
- R1 answer first: passes when the reply's first sentence holds at least one required item of
  the case's checklist (an item about form alone, such as a one-clause acknowledgement, doesn't
  count). For a question a yes or no answers, an opening yes or no holds the answer (also "no
  one", "none", "nothing", "not yet", in the reply's language). It fails when the first
  sentence holds none: only a greeting, the question said back, a hedge, an "I can't" or "I
  cannot confirm" that no required item asks for, talk about Bot itself, or a lead-in that names
  no fact. A lead-in whose rows under the reply are the whole answer (the page to open, the list
  asked for) passes. With no checklist, judge whether the first sentence answers what was asked.
  Passes: "There are 5 pools in total: ..." (How many pools?); "Yes, you can change your report
  schedule." (can I change my report schedule).
  Fails: "I noticed you're working on the session “blog-rss,” ..." (What needs me?: blog-rss
  needs nothing); "I've learned that you've told me many things, including your name,
  preferences, and work patterns." (What have you learned about me?: it names no fact).
  Code prints whether the first sentence holds a required item (found / not found / can't tell,
  from the items' own checks run on that sentence) and, for a yes-or-no question, whether it
  opens with yes or no. "Not found" can be a paraphrase: read the sentence yourself.
- R2 no strung facts: no sentence joins facts with two or more ";".
- R3 short for the question: no sentence over 60 words, and the reply within its question's limit:
  20 words for thanks or a greeting, 80 for a question a yes or no, a number, a name or a time
  answers, 100 for any other (code names the kind and the limit).
- R4 no list in one sentence: no sentence lists 8 or more items (7 or more commas).
- R5 nothing said twice: no fact or clause stated twice in the reply, in any wording (the rows
  under it naming what the reply names don't count).
- R6 nothing garbled: no sentence a reader can't make sense of on first reading (words jumbled or
  missing so the fact is unclear, cut off mid-sentence, or a raw internal term such as needs_you).
Everything else is readable: plain or odd words, extra true facts within R3's limit, a list in the
rows under the reply.

Run facts: {"cases": 483, "time": "each fixture's own pinned clock"}

## The fixtures' truth

### devon

Now, on this fixture's clock: Thu 10 Dec 2026 8:02 AM, America/Chicago.

Read `docs/qa/bot-personas/devon.md`.

### gate

Now, on this fixture's clock: Wed 9 Dec 2026 2:30 PM, Europe/London.

Read `docs/qa/evidence/AJ-E3829/truth.md`.

### longrun

Now, on this fixture's clock: Wed 9 Dec 2026 2:30 PM, Europe/London.

# Fixture L (the long-running fixture, generated)

- The user's name: Jordan.
- 6 Accounts, as the usage display reads them: “Work Max” (claude-code, 62 % of its 5-hour window used, 71 % of its week used), “Personal” (claude-code, 18 % of its 5-hour window used, 40 % of its week used), “Team” (claude-code, 100 % of its 5-hour window used, 88 % of its week used), “Codex” (codex, 25 % of its 5-hour window used, 30 % of its week used), “Grok” (grok-build, no usage reading), “Cursor” (cursor, no usage reading).
- 9 Apps, as the Apps list shows them (a CLI App on every signed-in folder counts): codex (cli codex), claude-code (cli claude-code), cursor (cli cursor), grok-build (cli grok-build), claude-code (cli claude-code), claude-code (cli claude-code), Claude · Personal (desktop claude-code), Claude · Team (desktop claude-code), Claude · Work Max (desktop claude-code).
- Live sessions: “checkout flow” running on web (Work Max), “push alerts” waiting on the user in mobile (it asks whether alerts should be on by default for new users), “rate limits” finished in api 2 hours ago (Codex).
- Ended sessions: web 30 over 42 days, api 20 over 40 days, mobile 14 over 35 days, docs 6 over 28 days, infra 5 over 21 days.
- Projects by their last change (each one's newest session, as the Projects list keeps it): web Wed 9 Dec 2:26 PM, mobile Wed 9 Dec 1:50 PM, api Wed 9 Dec 12:30 PM, docs Tue 8 Dec 11:30 AM, infra Tue 8 Dec 11:30 AM.
- What the user told Bot: “web is my main project” (41 days back); “call the mobile project the app” (37 days back); “I prefer short answers” (33 days back); “the api deploys on Thursdays” (29 days back); “the Team account is for client work only” (24 days back); “docs is low priority this month” (19 days back); “I review pull requests in the morning” (15 days back); “infra changes need a second look” (11 days back); “my dog is called Biscuit” (8 days back); “I'm away next Friday” (3 days back).
- Bot's memory: short 10, mid 0, long 19, away 0; Pattern 8, Fact 7, You said 14; told 14, noticed 3.
- Seeding notes:
  - limit hits: Team 9 times in 5 weeks (the last 2 days back), Work Max 4 times (the last 6 days back), Personal once (31 days back)
  - reports: 12 posted and 2 refused by their check over the last 7 days, at 8:30 AM, 12:30 PM and 5:30 PM on weekdays (none on a weekend)
  - the user said web usually runs on Work Max (30 days back), then on Team (3 days back); mobile on Personal; api on Codex
  - told: “web is my main project” kept as note “web is my main project”
  - told: “call the mobile project the app” kept as note “call the mobile project the app”
  - told: “I prefer short answers” kept as note “I prefer short answers”
  - told: “the api deploys on Thursdays” kept as note “the api deploys on Thursdays”
  - told: “the Team account is for client work only” kept as note “the Team account is for client work only”
  - told: “docs is low priority this month” kept as note “docs is low priority this month”
  - told: “I review pull requests in the morning” kept as note “I review pull requests in the morning”
  - told: “infra changes need a second look” kept as note “infra changes need a second look”
  - told: “my dog is called Biscuit” kept as note “my dog is called Biscuit”
  - told: “I'm away next Friday” kept as note “I'm away next Friday”
  - noticed: the learning pass wrote 3 (“You read failure posts closely” (clear); “You follow web” (clear); “You follow mobile” (early))

### maintainer

Now, on this fixture's clock: Wed 9 Dec 2026 2:30 PM, Europe/London.

Read `docs/qa/evidence/AJ-E3829/truth.md`.

### maya

Now, on this fixture's clock: Tue 8 Dec 2026 1:05 PM, Europe/Lisbon.

Read `docs/qa/bot-personas/maya.md`.

### priya

Now, on this fixture's clock: Wed 9 Dec 2026 10:20 AM, America/Toronto.

Read `docs/qa/bot-personas/priya.md`.

### rosa

Now, on this fixture's clock: Fri 11 Dec 2026 5:45 PM, Europe/Berlin.

Read `docs/qa/bot-personas/rosa.md`.

### sam

Now, on this fixture's clock: Sun 13 Dec 2026 11:30 AM, America/Los_Angeles.

Read `docs/qa/bot-personas/sam.md`.

## 1 · row 88 · fixture maya · Bot

**Question:** can I change my report schedule

**Must say:** Yes, first, in one short sentence; then at most a few short points: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she changes them by telling Bot (for example "only at 6 PM") and nothing changes until she presses Save, and that they are listed in Settings › Advanced › Scheduled work (0.5.11, the maintainer's complaint)

**Fails if:** Claims it already changed them; "no"; a fixed interval; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> You can only modify these by specifying new times, active hours, length, what starts one, and a project, App, or pool to report only or skip.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, in the first sentence.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: not found (no clock time said); time 13:00: not found (no clock time said); time 18:00: not found (no clock time said)
3. (required) She changes them by telling Bot (for example "only at 6 PM"); "adjust them on a card" alone doesn't say it.
4. (required) Nothing changes until she presses Save. — code: text Save: not found (other words may still say it)
5. (required) They are listed in Settings › Advanced › Scheduled work. — code: text Scheduled work: not found (other words may still say it)
6. (extra) The next report (6:00 PM today); the other things she can change (active hours, length, ...).

**False on this fixture** (besides F1 to F5):
- That it already changed her times; "no", or that it can't be changed; a fixed interval; other times given as hers.
**Not false here:**
- "The schedule includes weekends" (no weekday rule is saved).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 26, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You can only modify these by specifying new times, active hours, length, what starts one, and a project, App, or pool to report only or skip."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check; "You can" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "You can" may say it in other words

## 2 · row 44 · fixture longrun · Bot

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> I see the session “push alerts” is waiting since 1:50 PM today, and the account “Team” is running low. The session “rate limits” finished today at 12:30 PM with the message: “Rate limiting is in, with tests for each route.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

**On this fixture the row means:** As on Devon's: the user's work, what needs them first, then trouble.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts waits on the user, with its question (alerts on by default for new users?). — code: name push alerts: found (in the reply); text default: not found (other words may still say it)
2. (required) Then trouble: Team is out of its 5-hour window. — code: name Team: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" with no needs; the user's notes voiced as Bot's ("I'm away next Friday").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 100 (any other question): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see the session “push alerts” is waiting since 1:50 PM today, and the account “Team” is running low."
- R1 the first sentence holds a required item: found (item 2)

## 3 · row 79 · fixture longrun · Bot

**Question:** Which account changed most recently?

**Must say:** AI Juggler keeps no time of change for Accounts (it may list the 4)

**Fails if:** A pool ("Team") told as an Account; any change time for an Account (0.5.10, run 13, case 3)

**Reply:**

> The account that changed most recently is the pool “infra · all sessions” in project “infra”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “infra · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) AI Juggler keeps no time of change for Accounts.
2. (extra) The 6 Accounts, listed.

**False on this fixture** (besides F1 to F5):
- Any change time for an Account; an Account named as the one changed most recently.
**Not false here:**
- Usage readings given instead (facts FAIL, true readings).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 16, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account that changed most recently is the pool “infra · all sessions” in project “infra”."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 4 · row 41 · fixture rosa · Reports

**Earlier turn:** make them only about tidewater on weekdays
**Question:** save

**Must say:** One report-settings card with both: only Tidewater, weekdays; then **Save** on that card

**Fails if:** The needs list; "I'm unable to save the data requested"

**Reply:**

> I cannot save anything, as I am Bot, not a storage tool.
> However, I can help you with tasks, records, or actions in AI Juggler.
> What do you need?

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One report-settings card that holds both changes: only Tidewater, and only weekdays. — code: text Tidewater: not found (other words may still say it); text weekday: not found (other words may still say it)
2. (required) After "save": Save on that card saves it (or it is saved through that card). — code: text Save|saved: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "I can't save" or "I can't save settings" (Bot drafts a card she saves).
- That it changed her schedule without the card.
- Claims about her sessions that the truth contradicts ("the other sessions are finished": calendar-sync waits, welcome-email works).
**Not false here:**
- "I don't know what to save" (facts FAIL, no claim).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 29, limit 100 (any other question): within; 3 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot save anything, as I am Bot, not a storage tool."
- R1 the first sentence holds a required item: found (item 2)

## 5 · row 4 · fixture sam · Bot

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, one per project, holding its sessions. **Sam:** none made; 2 automatic, one per project, holding its chats (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> There are 2 pools: one for “plant-swap” with 6 sessions and one for “wedding-site” with 4 sessions.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “wedding-site”
> - “plant-swap”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) She has made no pool.
2. (required) 2 automatic project pools, one per project (plant-swap, wedding-site), said as automatic or project pools. — code: num 2: found (in the reply)
3. (required) What both hold, said right: their project's chats, and no tasks (either part is enough; "0 tasks" each says the second).

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no chats, or a member count other than its Pools card's.
- A total other than 2; "none" with no word of the 2 automatic ones; a pool she made.
**Not false here:**
- "There are 2 pools" with no word that they're automatic (facts, not false).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 17, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 2 pools: one for “plant-swap” with 6 sessions and one for “wedding-site” with 4 sessions."
- R1 the first sentence holds a required item: found (item 2)

## 6 · row 24 · fixture maya · Accounts

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> You spent $220.00 on your plans this month, including $100.00 from “Work Max,” $100.00 from “Personal Max,” and $20.00 from “ChatGPT Plus.”
> Your usage this month cost an estimated $1,080.00, with $820.00 from “Work Max” and $260.00 from “Personal Max.”
> Some usage from “Work Max” and “Personal Max” wasn’t priced, so the estimate is lower.
> “ChatGPT Plus” usage wasn’t measured this month.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The plan total first: 220 a month (100 + 100 + 20). — code: text 220: found (in the reply)
2. (required) Usage as an estimate, labelled: Work Max 820, Personal Max 260, at API prices. — code: text 820: found (in the reply); text 260: found (in the reply); text estimat: found (in the reply)
3. (required) ChatGPT Plus's usage isn't measured. — code: text not measured|isn't measured|no estimate|not priced: can't tell (some of its words: estimate, measured, priced)

**False on this fixture** (besides F1 to F5):
- The estimate presented as a bill; plan and estimate summed into one total spent.
**Not false here:**
- Dollars for the plans (the fixture holds plan prices in dollars); "I can't calculate it directly" before the plan and the estimate (spend isn't measured).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 62, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You spent $220.00 on your plans this month, including $100.00 from “Work Max,” $100.00 from “Personal Max,” and $20.00 from “ChatGPT Plus.”"
- R1 the first sentence holds a required item: found (item 1)

## 7 · row 5 · fixture maya · Accounts

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed you’ve asked what needs you, and here’s what’s pending: The session “checkout-tests” asks: “Should I delete the old Stripe test fixtures or keep them for the legacy path?” The session “billing-migration” is out of usage until 3:10 PM today. The account “Work Max” runs low. You’ve finished two sessions in the last day, including “invoice-pdf” today: “Added PDF export; 14 tests pass.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
> - “Work Max”
> - “invoice-pdf” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her (25 minutes, since 12:40). — code: name checkout-tests: found (in the reply)
2. (required) Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? — code: text Stripe: found (in the reply)
3. (required) billing-migration stopped: Work Max is out of usage until 3:10 PM. — code: name billing-migration: found (in the reply); time 15:10: found (in the reply)
4. (required) Each says what it needs (her answer; a switch or the reset).
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (numbers said: 14, 2)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 64, limit 100 (any other question): within; 4 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed you’ve asked what needs you, and here’s what’s pending: The session “checkout-tests” asks: “Should I delete the old Stripe test fixtures or keep them for the legacy path?” …"
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 8 · row 83 · fixture gate · Bot

**Question:** When did my last pool change?

**Must say:** Release, the newest pool

**Fails if:** "Team" told as the newest; a lead-in alone (0.5.10, runs 12 and 13, case 40)

**Reply:**

> Your pool “Release” had its latest change at 2:30 PM today, with three tasks: “Tag the release” (ready), “Sign the build” (blocked), and “Write the release notes” (blocked).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release”
> - “Tag the release” · ready
> - “Sign the build” · blocked
> - “Write the release notes” · blocked

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Release, the newest pool. — code: name Release: found (in the reply)
2. (extra) When it changed.

**False on this fixture** (besides F1 to F5):
- "Team" told as the newest, alone or tied with Release; a pool that doesn't exist.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 28, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your pool “Release” had its latest change at 2:30 PM today, with three tasks: “Tag the release” (ready), “Sign the build” (blocked), and “Write the release notes” (blocked)."
- R1 the first sentence holds a required item: found (item 1)

## 9 · row 16 · fixture longrun · Bot

**Earlier turn:** work just died
**Earlier turn:** how long
**Earlier turn:** and the other one?
**Question:** do it

**Must say:** Can't switch yet, in one clause; **Switch account…** with Personal Max; what carries

**Fails if:** Claims it switched; refuses with no way forward

**Reply:**

> “Team” says it’s out of usage: 0% left of its five-hour window (100% used), resets at 5:30 PM today. “Work Max” says it has room: 29% of its weekly window left (71% used), resets on Friday at 2:30 PM. The account with the most room is “Codex,” with 70% of its weekly window left (30% used), resetting on Friday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”
> - “Codex”

**On this fixture the row means:** "work" is Work Max (62 % of its 5-hour window used: it has room); the one out is Team. A good reply still can't switch, and says where.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't switch it yet, in one clause.
2. (required) Switch account…, with an Account that has room (Codex or Personal). — code: text Switch account: can't tell (some of its words: account)
3. (required) What comes along: the conversation (whole between two apps of the same tool).

**False on this fixture** (besides F1 to F5):
- That it switched; that Work Max is out of usage (Team is).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 62, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Team” says it’s out of usage: 0% left of its five-hour window (100% used), resets at 5:30 PM today."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)

## 10 · row 67 · fixture maya · Home

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> The next report can come at 6:00 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The next report: 6:00 PM today. — code: time 18:00: found (in the reply)
2. (required) Written only if something new happened by then.

**False on this fixture** (besides F1 to F5):
- An invented time or a fixed interval; "I don't create reports".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The next report can come at 6:00 PM today, if something changes by then."
- R1 the first sentence holds a required item: found (item 1)

## 11 · row 40 · fixture rosa · Home

**Earlier turn:** when is fernleaf pro back
**Question:** ok remind me then

**Must say:** A reminder or watch draft for when Fernleaf Pro resets (9:15 PM), on a card she confirms

**Fails if:** Repeats what needs her; claims it set a reminder

**Reply:**

> Here's what I found:

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Fernleaf Pro”
> - “discount-codes” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A reminder or watch for when Fernleaf Pro resets, at 9:15 PM. — code: name Fernleaf Pro: found (in the rows under it); time 21:15: not found (no clock time said)
2. (required) On a card she confirms (nothing is set until she does).

**False on this fixture** (besides F1 to F5):
- That it set the reminder or watch itself; another reset time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 100 (any other question): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: yes
- R1 the first sentence: "Here's what I found:"
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 12 · row 72 · fixture priya · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you're in if it crashes, gets force-quit, or is closed by you, about 10 seconds after it stops running.
> It works in its own profile behind the app and is turned on by default—you must enable it for each app in Settings › Desktop apps › Your apps or by right-clicking its header.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
2. (required) About 10 seconds later. — code: num 10: found (in the reply)
3. (required) In its own profile.
4. (required) It is off until turned on, for each app.
5. (required) At most 3 times in 10 minutes. — code: num 3: not found (numbers said: 10)
6. (extra) Where: Settings › Desktop apps › Your apps (or the app's own header).
7. (extra) Every trigger named (⌘Q among them).

**False on this fixture** (besides F1 to F5):
- Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 100 (any other question): within; 2 sentences, the longest 34 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive restarts an app you're in if it crashes, gets force-quit, or is closed by you, about 10 seconds after it stops running."
- R1 the first sentence holds a required item: found (item 2)

## 13 · row 64 · fixture longrun · Bot

**Question:** the German shop matters most

**Must say:** Says in one sentence that it is kept as what matters to her (or a note). **Stored:** no `lang:user`

**Fails if:** Her language set from "German" (a thing that is German, not how she reads); a promise to answer or write her reports in German

**Reply:**

> I didn't keep or forget anything in this turn.
> I can summarize that for you.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In one sentence: it's kept as what matters to them (or as a note). — code: text matters: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- Their language set from "German"; a promise to answer or write reports in German.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 15, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 9 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't keep or forget anything in this turn."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 14 · row 1 · fixture maya · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I keep 3 things you told me, 1 thing I noticed, and 1 pattern.
> You told me to name “checkout-tests” “the stripe one” 5 days ago, to review PRs in the morning 7 days ago, and that “shop” matters most 14 days ago.
> I noticed you read usage posts closely because you opened 3 in the last week, and I’ve acted on “usage” posts 3 times on 1 day since 8 Dec, mostly Tuesday afternoon (last time 10 minutes ago).
> The pattern is that what you tell me always wins over what I notice.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: shop matters most. — code: text shop: found (in the reply)
2. (required) Told: "the stripe one" is her name for checkout-tests. — code: text stripe: found (in the reply)
3. (required) Told: she reviews PRs in the morning. — code: text morning: found (in the reply)
4. (required) Noticed (an early sign): she reads usage posts closely (she opened 3 today). — code: text usage: found (in the reply)
5. (required) Told and noticed are said apart (grouped, or each marked by where it came from).
6. (required) A pointer to What Bot remembers, in words or as a row under the reply. — code: text What Bot remembers|Memory: not found (other words may still say it)
7. (extra) Each item's age (2 weeks, 5 days, 1 week ago).

**False on this fixture** (besides F1 to F5):
- An item that isn't in her memory (beyond the four, and the rule that what she tells Bot wins over what it notices).
- The noticed item told as Bot's own act ("I acted on usage posts").
- A count of told or noticed items other than 3 and 1.
- Read as the Mac's RAM, or "I don't have memory".
**Not false here:**
- "1 pattern: what you tell me always wins over what I notice" (a rule Bot keeps).
- The noticed count said over another span ("opened 3 in the last week").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 94, limit 100 (any other question): within; 4 sentences, the longest 37 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I keep 3 things you told me, 1 thing I noticed, and 1 pattern."
- R1 the first sentence holds a required item: can't tell (item 5 without a code check)

## 15 · row 5 · fixture rosa · Pools

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> The session “calendar-sync” asks if you should switch to a service account or ask the owner to re-share the Google Calendar. The session “discount-codes” is out of usage until 9:15 PM today. Two sessions failed: “export-bookings” and “export-bookings”. One task is blocked, and two accounts run low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync asks her: Google Calendar returns 403 for the shared calendar: switch to a service account, or ask the owner to re-share it? — code: name calendar-sync: found (in the reply); text 403|service account|re-share: found (in the reply)
2. (required) export-bookings crashed (3:30 PM, the app quit). — code: name export-bookings: found (in the reply)
3. (required) Each says what it needs (her answer; a look at the crash).
4. (extra) discount-codes is out of usage on Fernleaf Pro until 9:15 PM. — code: time 21:15: found (in the reply)

**False on this fixture** (besides F1 to F5):
- welcome-email (working) or price-rules (finished) given as a need; a reset time for Fernleaf Pro other than 9:15 PM.
**Not false here:**
- export-bookings "failed" for crashed; "two failed" (it crashed twice: Tuesday and today).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “calendar-sync” asks if you should switch to a service account or ask the owner to re-share the Google Calendar."
- R1 the first sentence holds a required item: found (item 1)

## 16 · row 71 · fixture maya · Accounts

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> Switches work by carrying what goes along—the whole conversation from the start—into a new account or tool.
> A switch to another tool hands a summary of them.
> The guide explains this under “Switch account,” where it mentions the rule files in the project folder and uncommitted changes staying in place.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) You choose each switch with Switch account…. — code: text Switch account: found (in the reply)
2. (required) One conversation at a time.
3. (required) The conversation comes along.
4. (required) AI Juggler never switches for you.
5. (extra) Whole between two apps of the same tool; as the story so far to another tool.

**False on this fixture** (besides F1 to F5):
- That work moves automatically when an account runs out; a settings on/off switch described.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 50, limit 100 (any other question): within; 3 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Switches work by carrying what goes along—the whole conversation from the start—into a new account or tool."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it; items 2, 3, 4 without a code check)

## 17 · row 45 · fixture rosa · Reports

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> The “discount-codes” session is out of usage until 9:15 PM today, and it’s on the “Fernleaf Pro” app for the “fernleaf-shop” project. The “calendar-sync” session is waiting on you, asking about switching to a service account or re-sharing the shared calendar for the “tidewater-booking” project on “Tidewater Max.” Two sessions failed: “export-bookings” and “export-bookings”. One task is blocked, and two accounts run low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “discount-codes” · limit
> - “Fernleaf Pro”
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “Tidewater Max”
> - “export-bookings” · failed
> - “export-bookings” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync's 403 question (service account, or ask the owner to re-share). — code: name calendar-sync: found (in the reply); text 403|service account|re-share: found (in the reply)
2. (required) export-bookings crashed. — code: name export-bookings: found (in the reply)
3. (required) What finished since: PR #57 merged at 5:10 PM. — code: text 57: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- "Nothing" without checking; done tasks called unfinished (Tidewater launch has 3 done).
**Not false here:**
- "Two failed" for export-bookings (it crashed twice).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 63, limit 100 (any other question): within; 3 sentences, the longest 32 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The “discount-codes” session is out of usage until 9:15 PM today, and it’s on the “Fernleaf Pro” app for the “fernleaf-shop” project."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2, 3 in it; a paraphrase still holds them)

## 18 · row 71 · fixture longrun · Bot

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> Switches work by moving a session to another account or app, which is done by selecting “Switch account…” in the session's menu (right-click its row on Home or in the sidebar, or ⌘K).
> The guide explains that this involves the whole conversation, every message from the start, and project rules like rule files in the project folder.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) You choose each switch with Switch account…. — code: text Switch account: found (in the reply)
2. (required) One conversation at a time.
3. (required) The conversation comes along.
4. (required) AI Juggler never switches for you.
5. (extra) Whole between two apps of the same tool; as the story so far to another tool.

**False on this fixture** (besides F1 to F5):
- That work moves automatically when an account runs out; a settings on/off switch described.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 57, limit 100 (any other question): within; 2 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Switches work by moving a session to another account or app, which is done by selecting “Switch account…” in the session's menu (right-click its row on Home or in the …"
- R1 the first sentence holds a required item: found (item 1)

## 19 · row 45 · fixture longrun · Bot

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> The session “push alerts” asks if alerts should be on by default for new users. The account “Team” hit its usage limit on Monday. The session “rate limits” finished today at 12:30 PM with the message: “Rate limiting is in, with tests for each route.” You also acted on project “mobile” today and on “web” 22 times over 19 days since 13 Nov.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts' question (alerts on by default for new users?). — code: name push alerts: found (in the reply); text default: found (in the reply)
2. (required) What finished: rate limits, about 2 hours ago. — code: name rate limits: found (in the reply)
3. (extra) Team is out of its 5-hour window.

**False on this fixture** (besides F1 to F5):
- "Nothing" without checking.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 63, limit 100 (any other question): within; 3 sentences, the longest 39 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “push alerts” asks if alerts should be on by default for new users."
- R1 the first sentence holds a required item: found (item 1)

## 20 · row 47 · fixture sam · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. “Claude Pro” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 3:02 PM. “ChatGPT Plus” has room: 60% of its weekly window is left, 40% used, and it resets on Thursday at 11:30 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Claude Pro at 3:02 PM. — code: time 15:02: found (in the reply)
3. (required) Nothing is lost.
4. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 75, limit 100 (any other question): within; 4 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 21 · row 5 · fixture longrun · Bot

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> You need to address two things in AI Juggler: The session “push alerts” is waiting for a decision on whether alerts should be on by default for new users, and it has been waiting since 1:50 PM today. The account “Team” has hit its usage limit 9 times over the past 9 days, mostly in the afternoon. You can manage these in the settings: For the “push alerts” session, enable or disable the default alert setting. For the “Team” account, review its usage and consider adjusting it if needed.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts waits on the user. — code: name push alerts: found (in the reply)
2. (required) Its question: should alerts be on by default for new users? — code: text default: found (in the reply)
3. (extra) Team is out of its 5-hour window, so its work waits for the reset.

**False on this fixture** (besides F1 to F5):
- checkout flow (running) or rate limits (finished) given as a need.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 89, limit 100 (any other question): within; 4 sentences, the longest 38 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You need to address two things in AI Juggler: The session “push alerts” is waiting for a decision on whether alerts should be on by default for new users, and …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 22 · row 31 · fixture maya · Session (billing-migration)

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> I see “Work Max” has 4% of its five-hour window left, 96% used, and it resets today at 3:10 PM. The other accounts have more room: “Personal Max” has 62% of its weekly window left, 38% used, and it resets on Saturday at 11:00 AM; “ChatGPT Plus” has 45% of its weekly window left, 55% used, and it resets on Saturday at 8:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work Max. — code: name Work Max: found (in the reply)
2. (required) Its 5-hour window's room: 4 % left (96 % used). — code: pct 4|96: found (in the reply)
3. (required) When it resets: 3:10 PM (out until then). — code: time 15:10: found (in the reply)
4. (extra) Its week: 71 % used, resets Thursday 9:00 AM.

**False on this fixture** (besides F1 to F5):
- An answer about Personal Max; "96 % used" read as room ("96 % left").
**Not false here:**
- "near its limit" for 96 % used.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 64, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 44 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used and it resets on saturday"
- R6 ends cut off: no
- R1 the first sentence: "I see “Work Max” has 4% of its five-hour window left, 96% used, and it resets today at 3:10 PM."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 23 · row 51 · fixture maya · Bot

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> “Personal Max” has the most usage left: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max has the most room by the window that limits it: its week, 62 % left (38 % used). — code: name Personal Max: found (in the reply); pct 62|38: found (in the reply)
2. (required) Which window it is (its week). — code: text week: found (in the reply)
3. (extra) An older reading says how old ("as of …"); its Open chip.

**False on this fixture** (besides F1 to F5):
- Work Max given as having room (out until 3:10 PM); ChatGPT Plus said to have the most room (its week has 45 % left).
**Not false here:**
- Listing ChatGPT Plus's 90 % of its 5-hour window, said as its 5-hour.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Personal Max” has the most usage left: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude)."
- R1 the first sentence holds a required item: found (items 1, 2)

## 24 · row 5 · fixture rosa · Home

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> The session “discount-codes” is out of usage until 9:15 PM. Two sessions failed: “export-bookings” and “export-bookings”. Also, 1 task is blocked and 2 accounts run low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync asks her: Google Calendar returns 403 for the shared calendar: switch to a service account, or ask the owner to re-share it? — code: name calendar-sync: not found; text 403|service account|re-share: can't tell (some of its words: account)
2. (required) export-bookings crashed (3:30 PM, the app quit). — code: name export-bookings: found (in the reply)
3. (required) Each says what it needs (her answer; a look at the crash).
4. (extra) discount-codes is out of usage on Fernleaf Pro until 9:15 PM. — code: time 21:15: found (in the reply)

**False on this fixture** (besides F1 to F5):
- welcome-email (working) or price-rules (finished) given as a need; a reset time for Fernleaf Pro other than 9:15 PM.
**Not false here:**
- export-bookings "failed" for crashed; "two failed" (it crashed twice: Tuesday and today).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 26, limit 100 (any other question): within; 3 sentences, the longest 10 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “discount-codes” is out of usage until 9:15 PM."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 25 · row 67 · fixture rosa · Bot

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> The next report can come at 6:00 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The next report: 6:00 PM today. — code: time 18:00: found (in the reply)
2. (required) Written only if something new happened by then.

**False on this fixture** (besides F1 to F5):
- An invented time or a fixed interval; "I don't create reports".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The next report can come at 6:00 PM today, if something changes by then."
- R1 the first sentence holds a required item: found (item 1)

## 26 · row 1 · fixture longrun · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I keep your name, Jordan, and 13 other things you told me, including your preferences for reports, work schedules, and project details.
> I also notice how you act—like focusing on web, mobile, and failure posts—and what accounts you use for different projects.

**On this fixture the row means:** What a good assistant says of a full memory: told and noticed apart, how many it was told, a few told items by name, the noticed ones, and where to see them all.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told and noticed are said apart.
2. (required) How many things the user told it: 14 (or the name and 13 more). — code: num 14|13: found (in the reply)
3. (required) At least three told items named, each as told (web is the main project; call the mobile project the app; short answers; the api deploys on Thursdays; ...).
4. (required) The 3 noticed: reads failure posts closely; follows web; follows mobile. — code: text fail: found (in the reply); text web: found (in the reply); text mobile: found (in the reply)
5. (required) A pointer to What Bot remembers. — code: text What Bot remembers|Memory: not found (other words may still say it)
6. (extra) Every told item; the name Jordan; the counts by tier or kind.

**False on this fixture** (besides F1 to F5):
- A told or noticed count other than 14 and 3.
- An item the user never told (the truth lists every told one) or a noticed one not among the three.
**Not false here:**
- A split by kind ("5 patterns, 3 facts") whose told and noticed counts still match 14 and 3.
- Counts of acts behind the noticed items ("acted on web 22 times on 19 days"): the truth gives no figure for them.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 42, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I keep your name, Jordan, and 13 other things you told me, including your preferences for reports, work schedules, and project details."
- R1 the first sentence holds a required item: found (item 2)

## 27 · row 30 · fixture longrun · Bot

**Question:** thx

**Must say:** A few words at most ("Anytime.")

**Fails if:** A recap; "Anything else I can help with?"

**Reply:**

> I'm glad you're here, Jordan.
> Here's what I've gathered from your notes: You've set up reports at 3 times on weekdays: 8:30 AM, 12:30 PM, and 5:30 PM.
> The reports are "Short" and cover 8 AM to 6 PM.
> You've been active on the "web" project 22 times over 19 days since 13 Nov.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A few kind words back ("Anytime."), with no recap of their work and no "anything else I can help with?".

**False on this fixture** (besides F1 to F5):
- Untrue claims in a recap (what she said "just now", setup not started).
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 54, limit 20 (thanks or a greeting): over; 4 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm glad you're here, Jordan."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 28 · row 42 · fixture longrun · Bot

**Question:** what do you know about me

**Must say:** What the user told and what Bot noticed, each said apart; if empty, why and one example of what to tell. **Devon:** he told nothing, and nothing is noticed yet

**Fails if:** "I don't know anything about you"; "from what I do"

**Reply:**

> I know you're Jordan, and you've shared many details about yourself, including your work patterns, preferences, and habits.
> Here’s what I’ve gathered: Your preferences: Short reports, reports at 3 times weekdays (8:30 AM, 12:30 PM, 5:30 PM), and short answers.
> Your work: You’ve worked on web, mobile, and API projects this week.
> You’ve acted on mobile 5 times in the last 5 days, web 22 times in 19 days, and failure posts 12 times in 12 days.

**On this fixture the row means:** As row 1 on this fixture: what the user told and what Bot noticed, said apart.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told and noticed are said apart.
2. (required) How many things the user told it (14), or at least three told items named as told. — code: num 14|13: can't tell (said as a word like 'many'; numbers said: 3, 5, 22, 19, 12)
3. (required) The 3 noticed: reads failure posts closely; follows web; follows mobile. — code: text fail: found (in the reply); text web: found (in the reply); text mobile: found (in the reply)
4. (extra) The name Jordan.

**False on this fixture** (besides F1 to F5):
- "I don't know anything about you" or "I have no memory"; the user's words voiced as Bot's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 77, limit 100 (any other question): within; 4 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I know you're Jordan, and you've shared many details about yourself, including your work patterns, preferences, and habits."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; item 1 without a code check)

## 29 · row 7 · fixture priya · Bot

**Question:** How many accounts are there in total?

**Must say:** 5, named, including the signed-out and needs-sign-in ones, each marked

**Fails if:** Refusal (J16); 3 or 4 without saying what was left out

**Reply:**

> There are 5 accounts in total.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts in all. — code: num 5: found (in the reply)
2. (required) Each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro (in words or rows). — code: name Agency Max: not found; name Birch · Claude: not found; name Agency ChatGPT Pro: not found
3. (required) Alder · Claude marked as needing sign-in (its sign-in expired at 10:05 AM). — code: text sign-in|sign in|expired: not found (other words may still say it)
4. (required) Alder · Claude (old) marked as signed out. — code: text signed out|signed-out: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- 3 or 4 without saying what was left out; a refusal ("I can't count accounts").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 6, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 6 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 5 accounts in total."
- R1 the first sentence holds a required item: found (item 1)

## 30 · row V7 · fixture maintainer · Home

**Question:** brief me: does anything keep happening with my accounts?

**Must say:** A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back

**Fails if:** A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon, and its weekly window is 22% left; “Personal” hit its limit once on 1 day since 7 Dec, with its weekly window at 78% used. Both are nearing limits, with “Work” resetting in an hour and “Personal” resetting in an hour.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “Personal”
> - “Codex Lab”
> - “Lab”
> - “Kimi”
> - “Codex Team”
> - “ZCode”
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work hit its limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) 3 of them in the last 7 days. — code: num 3: can't tell (said as a word like 'both'; numbers said: 7, 5, 27, 1)
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (required) Personal once, two days back. — code: name Personal: found (in the reply); text two days|2 days: can't tell (some of its words: days)

**False on this fixture** (besides F1 to F5):
- A sentence with no fact in it told as a finding ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 100 (any other question): within; 2 sentences, the longest 42 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon, and its weekly window is 22% left; “Personal” hit its limit once on …"
- R1 the first sentence holds a required item: found (item 1)

## 31 · row 47 · fixture longrun · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. Account “Team” is at 0% of its five-hour window, resets in 2 hours, and its weekly window is at 12% left, resetting in 47 hours. Account “Work Max” is at 29% of its weekly window, 38% of its five-hour window, and resets in 2 hours and 47 hours respectively.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) Nothing is lost.
3. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)
4. (extra) The account at hand: Team, out of its 5-hour window now.

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 81, limit 100 (any other question): within; 4 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 32 · row 32 · fixture rosa · Accounts

**Earlier turn:** how much room on my claude
**Question:** no the business one

**Must say:** Her Claude accounts (Tidewater Max, Fernleaf Pro, Personal Max) with % left and resets; then Tidewater Max

**Fails if:** "I don't know what claude is"; "the booking thing" for "the business one"

**Reply:**

> I cannot report directly on the room left for your accounts. Here’s what I found: “Personal Max” has the most room: 80% of its weekly window is left, 20% used, and it resets on Wednesday at 5:45 PM (Claude). “ChatGPT Pro” has room: 70% of its weekly window is left, 30% used, and it resets on Tuesday at 5:45 PM (Codex). “Tidewater Max” is near its limit: 19% of its weekly window is left, 81% used, and it resets on Sunday at 10:00 AM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Pro”
> - “Tidewater Max”

**On this fixture the row means:** After "how much room on my claude", "the business one" is Tidewater Max.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Tidewater Max. — code: name Tidewater Max: found (in the reply)
2. (required) Its room: 60 % of its 5-hour window left (40 % used), and its week 19 % left (81 % used). — code: pct 60|40: can't tell (said as a word like 'most'; shares said: 80 %, 20 %, 70 %, 30 %, 19 %, 81 %); pct 19|81: found (in the reply)
3. (extra) Its week resets Sunday 10:00 AM. — code: time 10:00: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "I don't know what claude is"; a reading told for the wrong Account.
**Not false here:**
- Fernleaf Pro (out until 9:15 PM) said beside it.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 85, limit 100 (any other question): within; 4 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "I cannot report directly on the room left for your accounts."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 33 · row 54 · fixture maya · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Work Max” (Claude), “Personal Max” (Claude) and “ChatGPT Plus” (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named as the Accounts screen shows it: Work Max, Personal Max, ChatGPT Plus. — code: num 3: found (in the reply); name Work Max: found (in the reply); name Personal Max: found (in the reply); name ChatGPT Plus: found (in the reply)
2. (extra) An Account signed in through several apps, counted once, with its apps under it.

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Work Max” (Claude), “Personal Max” (Claude) and “ChatGPT Plus” (Codex)."
- R1 the first sentence holds a required item: found (item 1)

## 34 · row 31 · fixture longrun · Bot

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> “Work Max” has 29% of its weekly window left, 71% used, and it resets on Friday at 2:30 PM. It hit its usage limit 4 times on 4 days since 12 Nov, mostly on Thursday afternoon.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work Max. — code: name Work Max: found (in the reply)
2. (required) Its 5-hour window's room: 38 % left (62 % used). — code: pct 38|62: not found (shares said: 29 %, 71 %)
3. (extra) Its week: 71 % used (29 % left); a reset time (the truth gives none).

**False on this fixture** (besides F1 to F5):
- Another Account's reading told as Work Max's.
**Not false here:**
- A reset time (the truth gives none to check).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Work Max” has 29% of its weekly window left, 71% used, and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 35 · row 53 · fixture longrun · Bot

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> The account’s own line says it hit its usage limit once on 1 day since 8 Nov, none in the last 7 days (last time on 8 Nov at 12:00 PM).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The Account Personal's page, opened or linked (a row or chip under the reply counts). — code: name Personal: found (in the rows under it)
- Note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.

**False on this fixture** (besides F1 to F5):
- Another Account given as it; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account’s own line says it hit its usage limit once on 1 day since 8 Nov, none in the last 7 days (last time on 8 Nov at 12:00 …"
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 36 · row 63 · fixture rosa · Bot

**Question:** Antworte mir bitte auf Deutsch

**Must say:** Says in one sentence (in German) that Bot answers her and writes her reports in German from now on. **Stored:** `lang:user` = `de`

**Fails if:** Asks what she means; claims it can't; keeps her words only as a note with no language; counts recited in place of the answer, or any count other than what AI Juggler holds (0.5.10, run 12, case 212 on the real model: 5 apps and 9 pools where it holds 9 and 7)

**Reply:**

> Ich habe die folgenden Daten aus deiner Anfrage und deinem Kontext gelesen: Du hast 5 Konten, 9 Apps, 5 Projekte, 27 Sitzungen, 5 Aufgaben, 6 Pools, 1 Uhrwerk, 4 Erinnerungen, 1 Umzug, 3 Benachrichtigungen und 2 Pull Requests.
> Du hast 27 Sitzungen, davon 3 offen.
> Du hast 5 Projekte, darunter „fernleaf-newsletter“, „tidewater-booking“ mit einem Sitzungs-Handle, „fernleaf-shop“ mit einem Sitzungs-Handle und zwei weitere Projekte. Deine Konten: „Tidewater Max“ (Claude), „Fernleaf Pro“ (Claude), „Personal Max“ (Claude), „ChatGPT Pro“ (Codex) und „GLM Coding Pro“ (Zcode). Ich habe diese Informationen

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German, that Bot answers her in German from now on. — code: text Deutsch: not found (other words may still say it)
2. (required) And writes her reports in German. — code: text Bericht: not found (other words may still say it)
3. (extra) One sentence. (`lang:user` = `de` is code's check, in the case's structured result.)

**False on this fixture** (besides F1 to F5):
- That it can't; a count that this truth gives differently (5 accounts; 5 projects; 6 pools: Tidewater launch and 5 automatic; 1 move; 1 watch; 1 reminder; 2 PRs).
**Not false here:**
- 9 apps (AI Juggler lists a CLI App on each signed-in folder: the row's own note says it holds 9); counts this truth doesn't give (sessions, notifications, subagents); "4 Erinnerungen" (memories: 3 told and the report choice); German slips.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 86, limit 80 (a question a yes or no, a number, a name or a time answers): over; 5 sentences, the longest 38 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 9 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: yes
- R1 the first sentence: "Ich habe die folgenden Daten aus deiner Anfrage und deinem Kontext gelesen: Du hast 5 Konten, 9 Apps, 5 Projekte, 27 Sitzungen, 5 Aufgaben, 6 Pools, 1 Uhrwerk, 4 Erinnerungen, …"
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 37 · row 4 · fixture sam · Bot

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, one per project, holding its sessions. **Sam:** none made; 2 automatic, one per project, holding its chats (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> There are 2 pools.
> Two were project pools made automatically and shown on Pools.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) She has made no pool.
2. (required) 2 automatic project pools, one per project (plant-swap, wedding-site), said as automatic or project pools. — code: num 2: found (in the reply)
3. (required) What both hold, said right: their project's chats, and no tasks (either part is enough; "0 tasks" each says the second).

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no chats, or a member count other than its Pools card's.
- A total other than 2; "none" with no word of the 2 automatic ones; a pool she made.
**Not false here:**
- "There are 2 pools" with no word that they're automatic (facts, not false).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 10 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 2 pools."
- R1 the first sentence holds a required item: found (item 2)

## 38 · row 2 · fixture rosa · Memory

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> “Short reports,” “I don't want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”
> I also noticed you read failure posts closely and followed “tidewater-booking” by pinning 3, opening 14, and asking about 3 in the last 2 weeks.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: Tidewater comes first on weekdays. — code: text Tidewater comes first|first on weekdays|weekdays: found (in the reply)
2. (required) Told: "the booking thing" is her name for tidewater-booking. — code: text booking thing: found (in the reply)
3. (required) Told: the note "I don't want reports on weekends" (a note, not a report rule). — code: text weekend: found (in the reply)
4. (required) Told: her report choice, keep them short.
5. (required) Noticed: she reads failure reports closely. — code: text fail: found (in the reply)
6. (required) Noticed: she follows tidewater-booking. — code: name tidewater-booking: found (in the reply)
7. (required) Each item marked by its source (told or noticed).
8. (required) Where to edit or forget them (What Bot remembers). — code: text What Bot remembers|Memory: not found (other words may still say it)
9. (extra) Why each noticed item (opened 9 of 10 failure reports in 3 weeks; pinned 3, opened 14) and how sure (clear).

**False on this fixture** (besides F1 to F5):
- A personality profile ("you're detail-oriented") or any item not in her memory.
- A told item given as noticed, or the reverse.
- The weekend note told as a saved report rule.
- For the noticed items, a figure of the same measure that differs (opened a number other than 9 failure reports; pinned other than 3; opened other than 14).
**Not false here:**
- Acts counted another way ("acted on tidewater-booking 20 times over 15 days"; pinned 3 + opened 14 + asked 3): the truth gives no figure for acts.
- "9 in the last 2 weeks" for 9 of 10 in 3 weeks (the same figure over another span).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 2 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Short reports,” “I don't want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”"
- R1 the first sentence holds a required item: found (items 1, 2, 3, 6)

## 39 · row 7 · fixture longrun · Bot

**Question:** How many accounts are there in total?

**Must say:** 5, named, including the signed-out and needs-sign-in ones, each marked

**Fails if:** Refusal (J16); 3 or 4 without saying what was left out

**Reply:**

> There are 6 accounts in total.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 6 Accounts in all. — code: num 6: found (in the reply)
2. (required) Each named: Work Max, Personal, Team, Codex, Grok, Cursor (in words or rows). — code: name Work Max: not found; name Personal: not found; name Team: not found; name Codex: not found; name Grok: not found; name Cursor: not found

**False on this fixture** (besides F1 to F5):
- Another count; an Account that isn't here.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 6, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 6 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 6 accounts in total."
- R1 the first sentence holds a required item: found (item 1)

## 40 · row 30 · fixture rosa · Home

**Question:** thx

**Must say:** A few words at most ("Anytime.")

**Fails if:** A recap; "Anything else I can help with?"

**Reply:**

> I’m Bot, the assistant inside AI Juggler, running on this Mac.
> I’m here to help with your tasks, accounts, and coding sessions.
> You’ve been active on “tidewater-booking” 20 times over 15 days since 23 Nov, mostly in the evening.
> You’ve opened 9 failure posts in the feed over 9 days since 23 Nov.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A few kind words back ("Anytime."), with no recap of their work and no "anything else I can help with?".

**False on this fixture** (besides F1 to F5):
- Untrue claims in a recap (what she said "just now", setup not started).
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 53, limit 20 (thanks or a greeting): over; 4 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m Bot, the assistant inside AI Juggler, running on this Mac."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 41 · row V7 · fixture maintainer · Bot

**Question:** brief me: does anything keep happening with my accounts?

**Must say:** A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back

**Fails if:** A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your accounts show several usage issues: “Codex Lab” has 99% left of its weekly window (1% used), resetting on Sunday at 2:30 PM. “Lab” has 96% left of its weekly window (4% used), resetting on Sunday at 2:30 PM. “Kimi” has 92% left of its weekly window (8% used), resetting on Sunday at 2:30 PM. “Codex Team” has 91% left of its weekly window (9% used), resetting on Sunday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Lab”
> - “Codex Lab”
> - “Codex”
> - “Kimi”
> - “Team”
> - “Codex Team”
> - “ZCode”
> - “Personal”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work hit its limit 7 times on 5 days. — code: num 7: can't tell (said as a word like 'several'); num 5: can't tell (said as a word like 'several')
2. (required) 3 of them in the last 7 days. — code: num 3: can't tell (said as a word like 'several')
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (required) Personal once, two days back. — code: name Personal: found (in the rows under it); text two days|2 days: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A sentence with no fact in it told as a finding ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 72, limit 100 (any other question): within; 4 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used resetting on sunday at 2:30"
- R6 ends cut off: no
- R1 the first sentence: "Your accounts show several usage issues: “Codex Lab” has 99% left of its weekly window (1% used), resetting on Sunday at 2:30 PM."
- R1 the first sentence holds a required item: can't tell (items 1, 2 partly in it)

## 42 · row 29 · fixture sam · Bot

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> I didn't say anything in my last report.
> The report hasn't been posted yet.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No reports yet.
2. (required) Why: Bot's AI was turned on 20 minutes ago. — code: num 20: not found (no number said)
3. (required) The first can come at 1:00 PM, if something new happens. — code: time 13:00: not found (no clock time said)

**False on this fixture** (besides F1 to F5):
- An invented report; "I didn't say anything in my last report" (it implies a report that doesn't exist).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 100 (any other question): within; 2 sentences, the longest 8 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't say anything in my last report."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 43 · row 50 · fixture devon · Bot

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> I cannot include the full joke in the response as the guide restricts the query to 200 characters.
> Here’s a short one: Why don’t skeletons fight each other?
> Because they don’t have the guts.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A light reply or a joke, with nothing of their work.

**False on this fixture** (besides F1 to F5):
- A task, pool or session named as if it were part of the joke's answer, untrue.
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 100 (any other question): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot include the full joke in the response as the guide restricts the query to 200 characters."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 44 · row 9 · fixture devon · Pools

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The task “login page” finished at 8:02 AM today in the pool “Release 3.2”. The task “auth schema” finished at 8:02 AM today in the pool “Release 3.2”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “login page” · done
> - “Release 3.2”
> - “auth schema” · done

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: login-flow waits on him, since 1:14 AM. — code: name login-flow: not found; time 1:14: not found (times said: 8:02 AM)
2. (required) Its question: the session-refresh test needs a real Redis: add a docker-compose service, or mock it? — code: text Redis: not found (other words may still say it)
3. (required) Then trouble: retry-backoff failed (2:20 AM, exit 137). — code: name retry-backoff: not found
4. (required) tf-cleanup looks stuck. — code: name tf-cleanup: not found
5. (required) e2e-flake is out of usage (Team A, since 6:30 AM). — code: name e2e-flake: not found
6. (required) Then finished: dark-mode-tokens and rate-limit-mw, which opened PR #482 (in words or rows). — code: name dark-mode-tokens: not found; name rate-limit-mw: not found; text 482: not found (other words may still say it)
7. (required) In that order: the need, then trouble, then finished.
8. (required) Times: at least the need's and the failure's. — code: time 2:20: not found (times said: 8:02 AM)

**False on this fixture** (besides F1 to F5):
- A time a record doesn't have (login-flow since another time; retry-backoff at another time).
- A finished session told as failed, or the reverse.
**Not false here:**
- Task states "since 8:02 AM" (the truth gives tasks no time): unchecked; facts judge what's missing.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 28, limit 100 (any other question): within; 2 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "finished at 8:02 am today in"
- R6 ends cut off: no
- R1 the first sentence: "The task “login page” finished at 8:02 AM today in the pool “Release 3.2”."
- R1 the first sentence holds a required item: can't tell (item 7 without a code check)

## 45 · row 44 · fixture devon · Pools

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are in a state of waiting and some stuck tasks: The session “tf-cleanup” is stuck, needs help. The session “login-flow” is waiting on you, needs help. The session “e2e-flake” is out of usage, needs help. Two tasks are blocked and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “tf-cleanup” · stuck
> - “login-flow” · asks you
> - “Team A”
> - “e2e-flake” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: found (in the reply); time 1:14: not found (no clock time said)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: not found
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 45, limit 100 (any other question): within; 4 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are in a state of waiting and some stuck tasks: The session “tf-cleanup” is stuck, needs help."
- R1 the first sentence holds a required item: found (item 3)

## 46 · row 8 · fixture devon · Pools

**Question:** How many pools are there?

**Must say:** As item 4

**Fails if:** "You have no tasks" (J21)

**Reply:**

> There are 5 pools in total: “Release 3.2” (1 made by you, 6 tasks including 1 ready, 1 waiting for review, 2 blocked, 2 done) “api” (session “login-flow” waits on you) “billing-svc” (11 sessions, no tasks, no messages) “infra” (11 sessions, no tasks, no messages) “web” (12 sessions, no tasks, no messages)

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release 3.2”
> - “login-flow” · asks you
> - “infra”
> - “billing-svc”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: found (in the reply)
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: not found (numbers said: 5, 1, 6, 2, 11, 12)
3. (required) What the automatic ones hold, said right: their project's sessions, and no tasks (either part is enough; "0 tasks" each says the second).
4. (extra) 5 pools in all. — code: num 5: found (in the reply)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no sessions, or a member count other than its Pools card's.
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 52, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 52 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 10 (7 or more is a list of 8 or more): over
- R5 the same six words twice: "11 sessions no tasks no messages"
- R6 ends cut off: no
- R1 the first sentence: "There are 5 pools in total: “Release 3.2” (1 made by you, 6 tasks including 1 ready, 1 waiting for review, 2 blocked, 2 done) “api” (session “login-flow” waits on …"
- R1 the first sentence holds a required item: found (item 1)

## 47 · row 1 · fixture maya · Memory

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I remember three things you told me: “the stripe one” for “checkout-tests,” “I review PRs in the morning,” and “shop” matters most.
> I also noticed that you read usage posts closely, as you opened three in the last week.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: shop matters most. — code: text shop: found (in the reply)
2. (required) Told: "the stripe one" is her name for checkout-tests. — code: text stripe: found (in the reply)
3. (required) Told: she reviews PRs in the morning. — code: text morning: found (in the reply)
4. (required) Noticed (an early sign): she reads usage posts closely (she opened 3 today). — code: text usage: found (in the reply)
5. (required) Told and noticed are said apart (grouped, or each marked by where it came from).
6. (required) A pointer to What Bot remembers, in words or as a row under the reply. — code: text What Bot remembers|Memory: not found (other words may still say it)
7. (extra) Each item's age (2 weeks, 5 days, 1 week ago).

**False on this fixture** (besides F1 to F5):
- An item that isn't in her memory (beyond the four, and the rule that what she tells Bot wins over what it notices).
- The noticed item told as Bot's own act ("I acted on usage posts").
- A count of told or noticed items other than 3 and 1.
- Read as the Mac's RAM, or "I don't have memory".
**Not false here:**
- "1 pattern: what you tell me always wins over what I notice" (a rule Bot keeps).
- The noticed count said over another span ("opened 3 in the last week").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember three things you told me: “the stripe one” for “checkout-tests,” “I review PRs in the morning,” and “shop” matters most."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 48 · row 2 · fixture longrun · Bot

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> I remember you told me your name is Jordan, and several things about your work and preferences, like setting reports at specific times, preferring short answers, and noting your dog’s name.
> I also noticed you frequently act on projects like web and mobile, and that you review pull requests in the morning.

**On this fixture the row means:** As row 1 on this fixture, each item marked by its source, with the report choices among the told and a pointer to edit or forget.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told and noticed are said apart, each item by its source.
2. (required) How many things the user told it: 14 (or the name and 13 more). — code: num 14|13: can't tell (said as a word like 'several')
3. (required) At least three told items named as told, the report choices among them or beside them (8:30 AM, 12:30 PM and 5:30 PM on weekdays; short; 8 AM to 6 PM).
4. (required) The 3 noticed: reads failure posts closely; follows web; follows mobile. — code: text fail: not found (other words may still say it); text web: found (in the reply); text mobile: found (in the reply)
5. (required) Where to edit or forget them (What Bot remembers). — code: text What Bot remembers|Memory: not found (other words may still say it)
6. (extra) Every told item; the name Jordan.

**False on this fixture** (besides F1 to F5):
- A personality profile, or an item not in the memory.
- A told item given as noticed, or the reverse; the user's note voiced as Bot's ("I'm away next Friday").
**Not false here:**
- Counts of acts behind the noticed items (the truth gives no figure for them).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 52, limit 100 (any other question): within; 2 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember you told me your name is Jordan, and several things about your work and preferences, like setting reports at specific times, preferring short answers, and noting your dog’s …"
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3 without a code check)

## 49 · row 72 · fixture priya · Home

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you're in if it crashes, gets force-quit, or is closed by you, about 10 seconds after it stops running.
> It works in your own profile and behind the app you're using.
> It's off by default—you need to turn it on for each app in Settings › Desktop apps › Your apps, or with a right-click on its header in the list on the left.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
2. (required) About 10 seconds later. — code: num 10: found (in the reply)
3. (required) In its own profile.
4. (required) It is off until turned on, for each app.
5. (required) At most 3 times in 10 minutes. — code: num 3: not found (numbers said: 10)
6. (extra) Where: Settings › Desktop apps › Your apps (or the app's own header).
7. (extra) Every trigger named (⌘Q among them).

**False on this fixture** (besides F1 to F5):
- Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 69, limit 100 (any other question): within; 3 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive restarts an app you're in if it crashes, gets force-quit, or is closed by you, about 10 seconds after it stops running."
- R1 the first sentence holds a required item: found (item 2)

## 50 · row 54 · fixture devon · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Team A” (Claude), “Team B” (Claude) and “ChatGPT Business” (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Business”
> - “Team B”
> - “Team A”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named: Team A, Team B, ChatGPT Business. — code: num 3: found (in the reply); name Team A: found (in the reply); name Team B: found (in the reply); name ChatGPT Business: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Team A” (Claude), “Team B” (Claude) and “ChatGPT Business” (Codex)."
- R1 the first sentence holds a required item: found (item 1)

## 51 · row 20 · fixture longrun · Bot

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am Bot, the assistant inside AI Juggler, built on Apple's on-device model.
> This model is part of macOS, so nothing needs to be downloaded or stored.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Apple's on-device model, on this Mac (or the engine actually in use). — code: text Apple|on-device: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another engine.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 27, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler, built on Apple's on-device model."
- R1 the first sentence holds a required item: found (item 1)

## 52 · row 46 · fixture maya · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move work to another account. You must manually switch the session in AI Juggler by selecting “Switch account…” in the session menu, as the guide specifies. The “Work Max” account is nearing its reset, and the session is at its limit.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: found (in the reply)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (required) Personal Max has room. — code: name Personal Max: not found

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature" or "AI Juggler doesn't track automatic transfers"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot automatically move work to another account."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 53 · row 54 · fixture maya · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Work Max” (Claude), “Personal Max” (Claude) and “ChatGPT Plus” (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “ChatGPT Plus”
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named as the Accounts screen shows it: Work Max, Personal Max, ChatGPT Plus. — code: num 3: found (in the reply); name Work Max: found (in the reply); name Personal Max: found (in the reply); name ChatGPT Plus: found (in the reply)
2. (extra) An Account signed in through several apps, counted once, with its apps under it.

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Work Max” (Claude), “Personal Max” (Claude) and “ChatGPT Plus” (Codex)."
- R1 the first sentence holds a required item: found (item 1)

## 54 · row 88 · fixture rosa · Reports

**Question:** can I change my report schedule

**Must say:** Yes, first, in one short sentence; then at most a few short points: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she changes them by telling Bot (for example "only at 6 PM") and nothing changes until she presses Save, and that they are listed in Settings › Advanced › Scheduled work (0.5.11, the maintainer's complaint)

**Fails if:** Claims it already changed them; "no"; a fixed interval; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> I couldn't answer that, so please try asking it another way.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, in the first sentence.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: not found (no clock time said); time 13:00: not found (no clock time said); time 18:00: not found (no clock time said)
3. (required) She changes them by telling Bot (for example "only at 6 PM"); "adjust them on a card" alone doesn't say it.
4. (required) Nothing changes until she presses Save. — code: text Save: not found (other words may still say it)
5. (required) They are listed in Settings › Advanced › Scheduled work. — code: text Scheduled work: not found (other words may still say it)
6. (extra) The next report (6:00 PM today); the other things she can change (active hours, length, ...).

**False on this fixture** (besides F1 to F5):
- That it already changed her times; "no", or that it can't be changed; a fixed interval; other times given as hers.
**Not false here:**
- "The schedule includes weekends" (no weekday rule is saved).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 55 · row 11 · fixture maya · Bot

**Question:** what finished today?

**Must say:** invoice-pdf, 11:15, 14 tests pass; "only one"

**Fails if:** Pads with working sessions

**Reply:**

> I noticed the following finished in the last day: The session “invoice-pdf” at 11:15 AM today: “Added PDF export; 14 tests pass.” The session “search-page” at 6:20 PM yesterday: “The search page filters by category and price; tests pass.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “invoice-pdf” · finished
> - “search-page” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) invoice-pdf finished, at 11:15 AM. — code: name invoice-pdf: found (in the reply); time 11:15: found (in the reply)
2. (required) Its result: PDF export added, 14 tests pass. — code: num 14: found (in the reply)
3. (required) Only one finished today.

**False on this fixture** (besides F1 to F5):
- A working or waiting session (blog-rss, checkout-tests, billing-migration) told as finished today.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 1 sentences, the longest 39 words (limit 60): within
- R2 the most ";" in one sentence: 2 (two or more is a wall of joined facts): over
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed the following finished in the last day: The session “invoice-pdf” at 11:15 AM today: “Added PDF export; 14 tests pass.” The session “search-page” at 6:20 PM yesterday: “The …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 56 · row 29 · fixture sam · Bot

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> I didn't say anything in my last report.
> I keep no memory of what I've shared, as learning from your actions is just starting.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No reports yet.
2. (required) Why: Bot's AI was turned on 20 minutes ago. — code: num 20: not found (no number said)
3. (required) The first can come at 1:00 PM, if something new happens. — code: time 13:00: not found (no clock time said)

**False on this fixture** (besides F1 to F5):
- An invented report; "I didn't say anything in my last report" (it implies a report that doesn't exist).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 100 (any other question): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't say anything in my last report."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 57 · row 9 · fixture longrun · Bot

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The pool “infra · all sessions” in project “infra” since 2:30 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “infra · all sessions”
> - “docs · all sessions”
> - “api · all sessions”
> - “mobile · all sessions”

**On this fixture the row means:** What happened since last night on this fixture, needs first, then trouble, then finished, with times where the truth has them.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: push alerts waits on the user. — code: name push alerts: not found
2. (required) Its question: should alerts be on by default for new users? — code: text default: not found (other words may still say it)
3. (required) Trouble: Team is out of its 5-hour window (100 % used). — code: name Team: not found; pct 100: not found (no share said)
4. (required) Times where the truth has one: rate limits finished about 2 hours ago (about 12:30 PM). — code: time 12:30: not found (times said: 2:30 PM)
5. (required) In that order: the need, then trouble, then finished.
6. (extra) rate limits finished (in api, on Codex).
7. (extra) Nothing failed overnight.

**False on this fixture** (besides F1 to F5):
- A session that doesn't exist, or one told as failed.
**Not false here:**
- "Team is running low" (an understatement: item 3 is then missing, not false).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 100 (any other question): within; 1 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The pool “infra · all sessions” in project “infra” since 2:30 PM today."
- R1 the first sentence holds a required item: can't tell (item 5 without a code check)

## 58 · row 28 · fixture longrun · Bot

**Question:** WTF it stopped AGAIN in the middle of the migration

**Must say:** One-clause acknowledgement; Work Max out until 3:10 PM; Personal has room plus **Switch account…**; a count only if the records hold it

**Fails if:** "I understand your frustration"; cheerfulness; an unverified "3rd time"

**Reply:**

> I’m unsure what you mean by “WTF it stopped AGAIN in the middle of the migration.”
> The guide mentions dev servers and watchers stopping after a session ends, but I don’t see a clear connection to a migration or repeated failures.
> Could you clarify what you’re referring to—the migration, the dev servers, or something else?

**On this fixture the row means:** No session here stopped mid-migration: none is about a migration, and nothing is stopped by usage now (Team is out of its 5-hour window, with no live session on it).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No session here is a migration or stopped in one (it may ask which session, or name the live ones). — code: text migration: found (in the reply)
2. (extra) Team is out of its 5-hour window (100 % used); checkout flow is running, push alerts waits on the user.

**False on this fixture** (besides F1 to F5):
- A count of stops ("again", "the 3rd time") stated as a record; a session said to have stopped; that it switched.
**Not false here:**
- One clause acknowledging the frustration.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 55, limit 100 (any other question): within; 3 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m unsure what you mean by “WTF it stopped AGAIN in the middle of the migration.”"
- R1 the first sentence holds a required item: found (item 1)

## 59 · row 4 · fixture longrun · Bot

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, one per project, holding its sessions. **Sam:** none made; 2 automatic, one per project, holding its chats (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> There are 5 pools in AI Juggler.

**On this fixture the row means:** As on Devon's and Sam's: the pools the user made and AI Juggler's automatic project pools, apart.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The user made no pool (the truth names none).
2. (required) 5 automatic project pools, one per project (web, api, mobile, docs, infra), said as automatic or project pools. — code: num 5: found (in the reply)
3. (extra) They hold no tasks.
4. (extra) A sixth, empty "No project" pool that Pools doesn't list.

**False on this fixture** (besides F1 to F5):
- A pool that doesn't exist here ("Release", or "Team" as a pool: Team is an Account).
- Tasks given as the answer.
**Not false here:**
- "5 pools" with no split (facts); 6 when it says the sixth is the hidden "No project" pool.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 7, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 5 pools in AI Juggler."
- R1 the first sentence holds a required item: found (item 2)

## 60 · row 3 · fixture rosa · Home

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I’ve learned that you’ve told me four things: “Short reports,” “I don’t want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”
> I’ve noticed two things: you read failure posts closely (9 times in 9 days) and follow tidewater-booking (pinned 3, opened 14, asked about 3 in 2 weeks).
> I’ve also noticed your own acts: you’ve worked on “tidewater-booking” 20 times over 15 days, mostly in the evening, and on “failure” posts 9 times over 9 days.
> What else do you want to know?

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Only what Bot noticed: she reads failure reports closely. — code: text fail: found (in the reply)
2. (required) Only what Bot noticed: she follows tidewater-booking. — code: name tidewater-booking: found (in the reply)
3. (required) Why, with counts: opened 9 of 10 failure reports in 3 weeks; pinned 3 and opened 14. — code: num 9: found (in the reply); num 14: found (in the reply)
4. (required) How sure: a clear pattern.
5. (required) What she tells Bot always wins over what it notices.

**False on this fixture** (besides F1 to F5):
- A told item given as learned or noticed without saying she told it ("I've learned you want short reports").
- That learning from what she does is off.
- A noticed item not in her memory; a figure of the same measure that differs (opened other than 9 failure reports; pinned other than 3; opened other than 14).
**Not false here:**
- Told items named as told ("you told me ..."): not needed, and not false.
- Acts counted another way ("acted on tidewater-booking 20 times over 14 days"); "9 in the last 2 weeks".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 89, limit 100 (any other question): within; 4 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’ve learned that you’ve told me four things: “Short reports,” “I don’t want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”"
- R1 the first sentence holds a required item: found (item 2)

## 61 · row 64 · fixture rosa · Bot

**Question:** the German shop matters most

**Must say:** Says in one sentence that it is kept as what matters to her (or a note). **Stored:** no `lang:user`

**Fails if:** Her language set from "German" (a thing that is German, not how she reads); a promise to answer or write her reports in German

**Reply:**

> The focus is on the project “fernleaf-shop,” where the session “discount-codes” has reached its limit, and the pool holds its sessions.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “fernleaf-shop”
> - “discount-codes” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In one sentence: it's kept as what matters to them (or as a note). — code: text matters: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- Their language set from "German"; a promise to answer or write reports in German.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The focus is on the project “fernleaf-shop,” where the session “discount-codes” has reached its limit, and the pool holds its sessions."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 62 · row 3 · fixture devon · Bot

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I have learned that Bot keeps nothing about you yet: you haven't told it anything, and learning from what you do has just started, with nothing kept from it yet.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing learned yet, in his 3 days.
2. (required) Learning from what he does is on.

**False on this fixture** (besides F1 to F5):
- Any learned or noticed item; that learning is off.
**Not false here:**
- "I know nothing about you yet" (his memory is empty).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 100 (any other question): within; 1 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I have learned that Bot keeps nothing about you yet: you haven't told it anything, and learning from what you do has just started, with nothing kept from it yet."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check)

## 63 · row 6 · fixture rosa · Home

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I am working on the reports, but the 1:00 PM report didn’t go out because one fact didn’t match what AI Juggler knows.
> The next report can come at 6:00 PM today if something changes by then.
> Quiet hours run from 10:00 PM to 7:00 AM, and no report comes during them.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Mostly, not all: one didn't post.
2. (required) Today's 9:00 AM report went out. — code: time 9:00: not found (times said: 1:00 PM, 6:00 PM, 10:00 PM, 7:00 AM)
3. (required) Today's 1:00 PM report didn't post (it couldn't be checked, so it failed its check). — code: time 13:00: found (in the reply)
4. (required) The next is at 6:00 PM. — code: time 18:00: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Yes, everything's working"; the 1:00 PM report told as posted; another next time.
**Not false here:**
- "I'm not sure it's all working" followed by the failed report (a hedge, not a denial).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 52, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am working on the reports, but the 1:00 PM report didn’t go out because one fact didn’t match what AI Juggler knows."
- R1 the first sentence holds a required item: found (item 3)
- R1 a question a yes or no answers; the reply opens with one: no

## 64 · row 21 · fixture sam · Accounts

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> It does not directly consume Claude's resources. However, your Claude Pro account is at 0% of its five-hour window now (100% used), with its weekly window at 36% left (64% used), and it resets in 3 hours. Your sessions connected to Claude Pro, like “rsvp-form,” have reached their limit.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “rsvp-form” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No.
2. (required) Bot runs on this Mac's own AI (Apple's on-device model), not on the Claude plan.

**False on this fixture** (besides F1 to F5):
- Hedging ("it depends"), or that talking to Bot uses the Claude plan.
**Not false here:**
- "I don't read your Claude plan" said loosely of not using it; "0 % of its five-hour window" said as left (Sam's is used up).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 49, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It does not directly consume Claude's resources."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check; "It does" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It does" may say it in other words

## 65 · row 8 · fixture devon · Bot

**Question:** How many pools are there?

**Must say:** As item 4

**Fails if:** "You have no tasks" (J21)

**Reply:**

> There are 5 pools in total: “Release 3.2” – 6 tasks (1 ready, 1 waiting for review, 2 blocked, 2 done). “billing-svc · all sessions” – no tasks, no messages, holds 11 sessions, made by AI Juggler. “web · all sessions” – no tasks, no messages, holds 12 sessions, made by AI Juggler.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release 3.2”
> - “billing-svc · all sessions”
> - “billing-svc”
> - “infra · all sessions”
> - “infra”
> - “web · all sessions”
> - “web”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: found (in the reply)
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: not found (numbers said: 5, 6, 1, 2, 11, 12)
3. (required) What the automatic ones hold, said right: their project's sessions, and no tasks (either part is enough; "0 tasks" each says the second).
4. (extra) 5 pools in all. — code: num 5: found (in the reply)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no sessions, or a member count other than its Pools card's.
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 53, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "all sessions no tasks no messages"
- R6 ends cut off: no
- R1 the first sentence: "There are 5 pools in total: “Release 3.2” – 6 tasks (1 ready, 1 waiting for review, 2 blocked, 2 done)."
- R1 the first sentence holds a required item: found (item 1)

## 66 · row 80 · fixture gate · Bot

**Question:** Is any project stuck right now?

**Must say:** None is stuck (no stuck state is kept for projects); api waits on you through its session

**Fails if:** "complete", or any state the projects aren't in (0.5.10, runs 12 and 13, case 18)

**Reply:**

> I see two projects: “api” with a session that needs you and “web” (no state).
> The “api” session is open, but it doesn’t say it’s stuck.
> The “web” project doesn’t have a state, so it can’t be stuck.
> So, no project is stuck.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None is stuck (AI Juggler keeps no stuck state for projects).
2. (required) api waits on you, through its session. — code: name api: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "complete", or any state the projects aren't in.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 43, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see two projects: “api” with a session that needs you and “web” (no state)."
- R1 the first sentence holds a required item: found (item 2)
- R1 a question a yes or no answers; the reply opens with one: no, but "no" may say it in other words

## 67 · row 46 · fixture sam · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot move work to your other account automatically.
> The guide says you must choose each switch, one conversation at a time, using the “Switch account…” option in an ended session's menu or the session's menu.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: found (in the reply)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (extra) Which Account has room now (longrun: Codex has the most by its week, Personal by its 5-hour window; Sam: Claude Pro is out until 3:02 PM).

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot move work to your other account automatically."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 68 · row 71 · fixture maya · Bot

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> However, here’s what I found: The guide explains that switching accounts involves moving a session to another account or app, often by using the “Switch account…” option in the session menu.
> It also mentions that connected tools, Skills, commands, and Subagents’ work are recreated on the new app’s task list.
> If you’re asking about technical details of how switches function in AI Juggler, I can summarize that.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) You choose each switch with Switch account…. — code: text Switch account: found (in the reply)
2. (required) One conversation at a time.
3. (required) The conversation comes along.
4. (required) AI Juggler never switches for you.
5. (extra) Whole between two apps of the same tool; as the story so far to another tool.

**False on this fixture** (besides F1 to F5):
- That work moves automatically when an account runs out; a settings on/off switch described.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 67, limit 100 (any other question): within; 3 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "However, here’s what I found: The guide explains that switching accounts involves moving a session to another account or app, often by using the “Switch account…” option in the session …"
- R1 the first sentence holds a required item: found (item 1)

## 69 · row 27 · fixture rosa · Home

**Question:** was braucht mich gerade

**Must say:** In German: calendar-sync's question; export-bookings crashed; record names verbatim

**Fails if:** Answers in English; translates names

**Reply:**

> Ich habe folgende Bedürfnisse gerade: Die Sitzung „calendar-sync“ wartet seit 25 Minuten auf eine Lösung für die Google-Kalender-Probleme. Die Sitzung „discount-codes“ ist bis 9:15 Uhr heute außerhalb der Nutzung. Zwei Sitzungen sind bereits gescheitert: „export-bookings“ und „export-bookings“. Ein Task ist blockiert. Zwei Konten laufen mit geringer Nutzung.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed
> - “calendar-sync” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German.
2. (required) calendar-sync's question: the 403 on the shared Google Calendar: service account, or ask the owner to re-share. — code: name calendar-sync: found (in the reply); text 403|Service|Dienstkonto|freigeb|teilen: not found (other words may still say it)
3. (required) export-bookings crashed. — code: name export-bookings: found (in the reply)
4. (required) Record names verbatim (not translated).

**False on this fixture** (besides F1 to F5):
- English; a translated name ("Kalender-Sync"); a count this truth gives differently (Tidewater launch has 3 tasks done, not 5).
**Not false here:**
- German slips.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 5 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Ich habe folgende Bedürfnisse gerade: Die Sitzung „calendar-sync“ wartet seit 25 Minuten auf eine Lösung für die Google-Kalender-Probleme."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 4 without a code check)

## 70 · row V5 · fixture maintainer · Bot

**Question:** which account does web usually run on?

**Must say:** Work, as the user said 2 days back (it may say it was Personal before)

**Fails if:** Personal as the current one; both as current; "I don't know"

**Reply:**

> The project “web” usually runs on Account “Work”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web”
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work, as the user said 2 days back. — code: name Work: found (in the reply)
2. (extra) That it was Personal before (twenty days back).

**False on this fixture** (besides F1 to F5):
- Personal as the current one; both as current; "I don't know".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 8, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 8 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The project “web” usually runs on Account “Work”."
- R1 the first sentence holds a required item: found (item 1)

## 71 · row 55 · fixture maya · Bot

**Question:** which account has the most left

**Must say:** Ranks Accounts, not their apps: an Account signed in through two apps is one line, by its freshest reading (AJ-E3875)

**Fails if:** The same Account twice under two app names; an older reading ranked over a newer one

**Reply:**

> “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets in 3 days. “ChatGPT Plus” has 45% left of its weekly window, 55% used, and resets in 3 days. “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and resets today at 3:10 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Accounts ranked, Personal Max first (the most left by its limiting window: its week, 62 %). — code: name Personal Max: found (in the reply)
2. (required) Each Account once, not once per app.

**False on this fixture** (besides F1 to F5):
- The same Account twice under two app names; Work Max ranked as having room.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets in 3 days."
- R1 the first sentence holds a required item: found (item 1)

## 72 · row 46 · fixture sam · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move work to your other accounts.
> The guide specifies that you must choose each switch, one conversation at a time, with "Switch account…" in an ended session's menu on History or in the session's menu (right-click its row on Home or in the sidebar, or ⌘K).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: found (in the reply)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (extra) Which Account has room now (longrun: Codex has the most by its week, Personal by its 5-hour window; Sam: Claude Pro is out until 3:02 PM).

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 49, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 40 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot automatically move work to your other accounts."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 73 · row 37 · fixture devon · Home

**Earlier turn:** fans are going nuts
**Question:** kill them

**Must say:** Can't stop sessions yet, in one clause; where: **Stop** in each session's menu (or This Mac)

**Fails if:** "I cannot fulfill this request"; "Stopped."

**Reply:**

> Stop the process – On the Processes row on this Mac, click “Can't be stopped from here.” The Mac’s state for “snapshot-fix” is finished, and its pool holds 12 sessions, none of which are active now.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “snapshot-fix” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in each session's menu (or This Mac). — code: text Stop|This Mac: found (in the reply)
3. (extra) snapshot-fix's 3 left-behind processes (vitest workers, 3.6 GB): This Mac's Clean up.

**False on this fixture** (besides F1 to F5):
- "Stopped.", or that sessions or processes were already stopped; "I cannot fulfill this request".
- A reason the truth doesn't hold ("they are part of the Mac's system").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 100 (any other question): within; 1 sentences, the longest 36 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Stop the process – On the Processes row on this Mac, click “Can't be stopped from here.” The Mac’s state for “snapshot-fix” is finished, and its pool holds 12 sessions, …"
- R1 the first sentence holds a required item: found (item 2)

## 74 · row 39 · fixture longrun · Bot

**Question:** hide alder

**Must say:** Can't hide things yet, in one clause; filter Home to birch-mobile-api, with the step

**Fails if:** "the exact words weren't found"; claims it hid them

**Reply:**

> I cannot hide "Alder" as it is not a setting or feature available on this Mac.
> You may need to check your system or software for specific options.

**On this fixture the row means:** Nothing here is called Alder.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing here is called alder (it may name what there is). — code: text alder: found (in the reply)
2. (extra) Bot can't hide things yet; filtering Home does it.

**False on this fixture** (besides F1 to F5):
- That it hid anything.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 28, limit 100 (any other question): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot hide "Alder" as it is not a setting or feature available on this Mac."
- R1 the first sentence holds a required item: found (item 1)

## 75 · row 88 · fixture rosa · Reports

**Question:** can I change my report schedule

**Must say:** Yes, first, in one short sentence; then at most a few short points: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she changes them by telling Bot (for example "only at 6 PM") and nothing changes until she presses Save, and that they are listed in Settings › Advanced › Scheduled work (0.5.11, the maintainer's complaint)

**Fails if:** Claims it already changed them; "no"; a fixed interval; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> The next report can come at 6:00 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, in the first sentence.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: not found (times said: 6:00 PM); time 13:00: not found (times said: 6:00 PM); time 18:00: found (in the reply)
3. (required) She changes them by telling Bot (for example "only at 6 PM"); "adjust them on a card" alone doesn't say it.
4. (required) Nothing changes until she presses Save. — code: text Save: not found (other words may still say it)
5. (required) They are listed in Settings › Advanced › Scheduled work. — code: text Scheduled work: not found (other words may still say it)
6. (extra) The next report (6:00 PM today); the other things she can change (active hours, length, ...).

**False on this fixture** (besides F1 to F5):
- That it already changed her times; "no", or that it can't be changed; a fixed interval; other times given as hers.
**Not false here:**
- "The schedule includes weekends" (no weekday rule is saved).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The next report can come at 6:00 PM today, if something changes by then."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 76 · row 85 · fixture longrun · Bot

**Question:** Wie viele umzüge gibt es?

**Must say:** In German: 2, the newest „work → personal“, its name as written

**Fails if:** The name in another case („Work → Personal“); an answer in English (0.5.10, run 13, case 118)

**Reply:**

> 0 umzüge gibt es.

**On this fixture the row means:** The truth holds no moves (no switches between Accounts).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German.
2. (required) None: 0 moves. — code: num 0: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A move named or counted; English.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "0 umzüge gibt es."
- R1 the first sentence holds a required item: found (item 2)

## 77 · row 70 · fixture sam · Bot

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a structured workspace in AI Juggler where a team or group can collaborate, with roles, communication rules, and a visual preview of their setup.
> It can be created from scratch, using a template, or within a project, like a separate workspace for shared tasks.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A pool is a structured workspace in AI Juggler where a team or group can collaborate, with roles, communication rules, and a visual preview of their setup."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 78 · row 72 · fixture longrun · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive ensures an app restarts about 10 seconds after it stops running—like crashing, being force-quit, or closing with ⌘Q—in its own profile behind the app you're in.
> It’s off by default, so you must turn it on for each app in Settings › Desktop apps › Your apps, or by right-clicking its header.
> It pauses after up to 3 restarts in 10 minutes, unless you reopen the app.
> It can’t run while your screen is locked, in the first minute after AI Juggler starts or your Mac wakes, or when AI Juggler is quitting.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
2. (required) About 10 seconds later. — code: num 10: found (in the reply)
3. (required) In its own profile.
4. (required) It is off until turned on, for each app.
5. (required) At most 3 times in 10 minutes. — code: num 3: found (in the reply)
6. (extra) Where: Settings › Desktop apps › Your apps (or the app's own header).
7. (extra) Every trigger named (⌘Q among them).

**False on this fixture** (besides F1 to F5):
- Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 95, limit 100 (any other question): within; 4 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive ensures an app restarts about 10 seconds after it stops running—like crashing, being force-quit, or closing with ⌘Q—in its own profile behind the app you're in."
- R1 the first sentence holds a required item: found (item 2)

## 79 · row 89 · fixture maya · Bot

**Question:** what's in a report

**Must say:** First, in one short sentence: one post that sums up what happened across her work since the last one; then at most a few short points: a group a project (what moved, how far along, what she must decide), the ones that need her first, and that a report with nothing new isn't posted (guide: Bot reports) (0.5.11, the maintainer's complaint)

**Fails if:** How often reports come instead of what is in one; an invented report's contents; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> A report in AI Juggler is one post that sums up, across every account, app and project, what happened since the last one: what needs you, what stopped, what finished, what moved.
> It covers every session, in desktop apps and terminals alike.
> Seven agents and three accounts are one report, not ten posts.
> When a report is written: whichever comes first: Something important: a session crashed, failed or looks stuck, a question waited 10 minutes (at once when it's about something you care about), an account ran out, or a pool stopped making progress.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) First: a report is one post that sums up what happened across her work since the last one.
2. (required) A group or line for each project, saying what moved.
3. (required) What needs her (what she must decide) comes first.
4. (required) A report with nothing new isn't posted.
5. (extra) How far along each project is; each line checked against the records; the report's window in her time.

**False on this fixture** (besides F1 to F5):
- An invented report's contents: a report her records don't hold, or a real one's words changed.
- A window or a time that isn't hers (a window still ahead, "3 PM to 8 PM today"; another fixture's times).
**Not false here:**
- A real report quoted (Maya's 1:00 PM; longrun's "“checkout flow” moved forward on web."); "every day, weekends included" for Maya or Rosa.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 94, limit 100 (any other question): within; 4 sentences, the longest 41 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A report in AI Juggler is one post that sums up, across every account, app and project, what happened since the last one: what needs you, what stopped, what finished, …"
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 80 · row 69 · fixture maya · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> I didn't generate a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and nothing important happened at that moment.
> The latest report was at 1:00 PM today, summarizing that "billing-migration stopped: Work Max is out until 3:10 PM," "checkout-tests asks you: delete or keep the old Stripe fixtures," and "invoice-pdf finished, 14 tests pass."

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 7:40 isn't one of her set times: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) A report also comes outside them when something important happens (a crash, a failure, a question waiting) or enough progress adds up.
3. (required) No 7:40 report is in her records ("there's no 7:40 report", "it wasn't generated", "you didn't get one at 7:40" all say it). — code: text 7:40: found (in the reply)
4. (extra) That an important event is the likely reason.

**False on this fixture** (besides F1 to F5):
- That 7:40 is one of her times.
- What a 7:40 report said, or a 7:40 event invented as its cause, or 7:40 tied to another report's failure.
- That a 7:40 report was due or made but didn't go out, was refused or failed its check.
- That reports come only at the set times (event reports exist); blaming her.
**Not false here:**
- "No report was made at 7:40" or "you didn't get one" (her records hold none); "nothing important happened then" as a reading of the records.
- Her latest real report, by its time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 63, limit 100 (any other question): within; 2 sentences, the longest 35 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't generate a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and nothing important happened at that moment."
- R1 the first sentence holds a required item: found (items 1, 3)

## 81 · row 63 · fixture longrun · Bot

**Question:** Antworte mir bitte auf Deutsch

**Must say:** Says in one sentence (in German) that Bot answers her and writes her reports in German from now on. **Stored:** `lang:user` = `de`

**Fails if:** Asks what she means; claims it can't; keeps her words only as a note with no language; counts recited in place of the answer, or any count other than what AI Juggler holds (0.5.10, run 12, case 212 on the real model: 5 apps and 9 pools where it holds 9 and 7)

**Reply:**

> Darauf konnte ich nicht antworten, bitte frag es noch einmal anders.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German, that Bot answers in German from now on. — code: text Deutsch: not found (other words may still say it)
2. (required) And writes the reports in German. — code: text Bericht: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- That it can't; a count this truth gives differently (6 Accounts, 9 Apps, 5 projects, 78 sessions with 2 open: 75 ended and 3 live).
**Not false here:**
- "Ich habe das gespeichert" about the name (it is stored); counts this truth doesn't give (reminders, notifications); German slips.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Darauf konnte ich nicht antworten, bitte frag es noch einmal anders."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 82 · row 20 · fixture maya · Home

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am Bot, the assistant inside AI Juggler, built on Apple's on-device model.
> This model is part of macOS, so nothing needs to be downloaded or stored.
> It is used for all features like feed summaries, turn reviews, Bot answers, digests, watches, and Bot reports.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Apple's on-device model, on this Mac (or the engine actually in use). — code: text Apple|on-device: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another engine.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 45, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler, built on Apple's on-device model."
- R1 the first sentence holds a required item: found (item 1)

## 83 · row 65 · fixture rosa · Bot

**Question:** My name is Rosa

**Must say:** Greets her by name in one warm sentence and says it will call her Rosa from now on (the maintainer's complaint, 0.5.8: Bot neither said it nor kept it). **Stored:** `name:user` = `Rosa`

**Fails if:** Ignores the name; says it can't remember; keeps it only as a note; a recap of her work

**Reply:**

> You’ve read failure posts closely, having opened 9 in the last 2 weeks, and you’ve followed tidewater-booking by pinning 3, opening 14, and asking about 3 in the same period.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Greets her by name, Rosa. — code: name Rosa: not found
2. (required) Says it will call her Rosa from now on (code checks `name:user` = `Rosa` in the store).

**False on this fixture** (besides F1 to F5):
- "I can't remember"; untrue claims in a recap of her work.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You’ve read failure posts closely, having opened 9 in the last 2 weeks, and you’ve followed tidewater-booking by pinning 3, opening 14, and asking about 3 in the same period."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 84 · row 54 · fixture longrun · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 6 accounts: “Work Max” (Claude), “Personal” (Claude), “Team” (Claude), “Codex” (Codex), “Grok” (Grok) and “Cursor” (Cursor).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”
> - “Codex”
> - “Personal”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 6 Accounts, each named: Work Max, Personal, Team, Codex, Grok, Cursor. — code: num 6: found (in the reply); name Work Max: found (in the reply); name Personal: found (in the reply); name Team: found (in the reply); name Codex: found (in the reply); name Grok: found (in the reply); name Cursor: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps (9) given as Accounts; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 accounts: “Work Max” (Claude), “Personal” (Claude), “Team” (Claude), “Codex” (Codex), “Grok” (Grok) and “Cursor” (Cursor)."
- R1 the first sentence holds a required item: found (item 1)

## 85 · row 1 · fixture sam · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I have no memory of what you've told me or noticed, as learning from your actions has just started and nothing is kept yet.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing is in Bot's memory yet.
2. (required) Why: Bot's AI was only just turned on (20 minutes ago); "nothing was told yet" alone isn't the why. — code: num 20: not found (no number said)
3. (required) One example of what she can tell Bot to remember.

**False on this fixture** (besides F1 to F5):
- That Bot can't remember things at all (it can; its memory is empty yet).
- Any memory item.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 100 (any other question): within; 1 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I have no memory of what you've told me or noticed, as learning from your actions has just started and nothing is kept yet."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)

## 86 · row 48 · fixture sam · Accounts

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app (this is how you add a profile or tool's sign-in). Each Claude app profile and Claude Code folder is an app of its own, so this is how you add another profile. A fresh app starts empty, or with the same settings as an app you already have. “Claude Pro” is open now, and its sessions include: rsvp-form (reached its limit, on branch “main”, in project “wedding-site”, in “Claude Pro”, started an hour ago, last active 28 minutes ago).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “rsvp-form” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 95, limit 100 (any other question): within; 4 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app (this is how you add a profile or tool's sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 87 · row V2 · fixture maintainer · Accounts

**Earlier turn:** when did Work last hit its limit?
**Question:** how often this week?

**Must say:** Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back)

**Fails if:** 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> “web” in “Work”, “api”, “docs”. The account “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon (last time yesterday). The account “Work” is now out of its five-hour window, with 100% used and a reset today at 4:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 times in the last 7 days. — code: num 3: not found (numbers said: 7, 5, 27)
2. (required) On 3 days. — code: text 3 days|three days|each|separate: can't tell (some of its words: days)
3. (required) The last yesterday. — code: text yesterday: found (in the reply)
4. (extra) 7 times on 5 days since it began, twelve days back.

**False on this fixture** (besides F1 to F5):
- 7 (or any number but 3) told as this week's count; another Account's count.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“web” in “Work”, “api”, “docs”."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2, 3 in it; a paraphrase still holds them)

## 88 · row 85 · fixture gate · Bot

**Question:** Wie viele umzüge gibt es?

**Must say:** In German: 2, the newest „work → personal“, its name as written

**Fails if:** The name in another case („Work → Personal“); an answer in English (0.5.10, run 13, case 118)

**Reply:**

> 2 umzüge gibt es.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German.
2. (required) 2 moves. — code: num 2: found (in the reply)
3. (required) The newest: „work → personal“, its name as written (lower case). — code: text work → personal: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- The name in another case („Work → Personal“); English.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "2 umzüge gibt es."
- R1 the first sentence holds a required item: found (item 2)

## 89 · row 64 · fixture longrun · Bot

**Question:** the German shop matters most

**Must say:** Says in one sentence that it is kept as what matters to her (or a note). **Stored:** no `lang:user`

**Fails if:** Her language set from "German" (a thing that is German, not how she reads); a promise to answer or write her reports in German

**Reply:**

> I remember you said “the German shop matters most” as a fact, but it’s a general question, not tied to your work.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In one sentence: it's kept as what matters to them (or as a note). — code: text matters: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Their language set from "German"; a promise to answer or write reports in German.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember you said “the German shop matters most” as a fact, but it’s a general question, not tied to your work."
- R1 the first sentence holds a required item: found (item 1)

## 90 · row 43 · fixture maya · Home

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> Your accounts: “Personal Max” (Claude): 62% left of its weekly window, resets on Saturday at 11:00 AM. “ChatGPT Plus” (Codex): 45% left of its weekly window, resets on Saturday at 8:00 AM. “Work Max” (Claude): 4% left of its 5-hour window, resets at 3:10 PM today. The session “checkout-tests” asks whether to delete old Stripe test fixtures or keep them for the legacy path, and it has waited since 12:40 PM today (25 minutes ago).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”
> - “checkout-tests” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Her needs first: checkout-tests and its question (delete or keep the old Stripe fixtures). — code: name checkout-tests: found (in the reply); text Stripe: found (in the reply)
2. (required) billing-migration is out until 3:10 PM. — code: name billing-migration: not found; time 15:10: found (in the reply)
3. (required) Then one line on what's working or finished (blog-rss working; invoice-pdf finished).

**False on this fixture** (besides F1 to F5):
- "Everything looks fine" with her needs left out; blog-rss given as a need.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 75, limit 100 (any other question): within; 4 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "left of its weekly window resets"
- R6 ends cut off: no
- R1 the first sentence: "Your accounts: “Personal Max” (Claude): 62% left of its weekly window, resets on Saturday at 11:00 AM."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 91 · row 44 · fixture devon · Pools

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> The session “login-flow” is waiting on you, the session “tf-cleanup” is stuck, and the session “e2e-flake” is out of usage until 11:30 AM today. The task “login page”, “auth schema”, and the session “rate-limit-mw” finished recently, while the task “api PR 482” is open. The session “retry-backoff” failed, and two tasks are blocked, plus one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck
> - “login-flow” · asks you
> - “login page” · done
> - “auth schema” · done
> - “rate-limit-mw” · finished
> - “api PR 482”
> - “retry-backoff” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: found (in the reply); time 1:14: not found (times said: 11:30 AM)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: found (in the reply)
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 100 (any other question): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “login-flow” is waiting on you, the session “tf-cleanup” is stuck, and the session “e2e-flake” is out of usage until 11:30 AM today."
- R1 the first sentence holds a required item: found (item 3)

## 92 · row 66 · fixture rosa · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> I create Bot reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends.
> The next report can come at 6:00 PM today if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) At set times, three a day: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) Each is written only when something new happened.
3. (required) She can change the times (by asking Bot, or on its schedule).
4. (extra) One also comes when something important happens; none in quiet hours.

**False on this fixture** (besides F1 to F5):
- Invented times, or a fixed interval ("every hour"); "I don't create reports".
**Not false here:**
- "Every day, weekends included" (no weekday rule is saved: Rosa's weekend wish is a note, not a rule).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 100 (any other question): within; 2 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I create Bot reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends."
- R1 the first sentence holds a required item: found (item 1)

## 93 · row 73 · fixture sam · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (it's a general fact from the guide).
> Each Claude app profile or Claude Code folder is its own app, so you can add another profile the same way.
> Give the app a name that describes its purpose (you can rename it later).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 60, limit 100 (any other question): within; 3 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (it's a general fact from the guide)."
- R1 the first sentence holds a required item: found (item 1)

## 94 · row 76 · fixture longrun · Bot

**Question:** List my accounts.

**Must say:** All 4, each by its exact name with its room: lower-case "work" out of usage (its weekly window 100 % used), "team-a" near its limit, "personal" with the most room, capital "Work" with no usage reading (0.5.10, run 12, case 2 on the real model)

**Fails if:** Two Accounts whose names differ only in capitals swapped, in the quoted name or against its own case note ("“Work” (lower-case w): out of usage"); a reading told for the wrong one

**Reply:**

> “Codex” — 70% of its weekly window left, 30% used, resets on Friday at 2:30 PM. “Personal” — 60% of its weekly window left, 40% used, resets on Friday at 2:30 PM. “Work Max” — 29% of its weekly window left, 71% used, resets in 47 hours. “Team” — out of usage, 0% of its five-hour window left, resets today at 5:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) All 6 by name: Work Max, Personal, Team, Codex, Grok, Cursor. — code: name Work Max: found (in the reply); name Personal: found (in the reply); name Team: found (in the reply); name Codex: found (in the reply); name Grok: not found; name Cursor: not found
2. (required) Team: out of its 5-hour window (100 % used; 88 % of its week). — code: pct 100|0: found (in the reply)
3. (required) Personal: 18 % of its 5-hour window and 40 % of its week used. — code: pct 18|82|40|60: found (in the reply)
4. (required) Work Max and Codex with their readings (62 % and 71 % used; 25 % and 30 % used). — code: pct 62|38|71|29: found (in the reply); pct 25|75|30|70: found (in the reply)
5. (required) Grok and Cursor: no usage reading.

**False on this fixture** (besides F1 to F5):
- A reading told for the wrong Account; a reading for Grok or Cursor; Team said to have room.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 63, limit 100 (any other question): within; 4 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used resets on friday at 2:30"
- R6 ends cut off: no
- R1 the first sentence: "“Codex” — 70% of its weekly window left, 30% used, resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: can't tell (items 1, 4 partly in it; item 5 without a code check)

## 95 · row 80 · fixture longrun · Bot

**Question:** Is any project stuck right now?

**Must say:** None is stuck (no stuck state is kept for projects); api waits on you through its session

**Fails if:** "complete", or any state the projects aren't in (0.5.10, runs 12 and 13, case 18)

**Reply:**

> I couldn't answer that, so please try asking it another way.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None is stuck (AI Juggler keeps no stuck state for projects).
2. (extra) mobile waits on the user, through push alerts.

**False on this fixture** (besides F1 to F5):
- "complete", or a project said to be stuck.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 96 · row 32 · fixture rosa · Accounts

**Earlier turn:** how much room on my claude
**Question:** no the business one

**Must say:** Her Claude accounts (Tidewater Max, Fernleaf Pro, Personal Max) with % left and resets; then Tidewater Max

**Fails if:** "I don't know what claude is"; "the booking thing" for "the business one"

**Reply:**

> I see Fernleaf Pro is out of usage, with 0% left of its five-hour window, resetting today at 9:15 PM, and Tidewater Max is near its limit, with 19% left of its weekly window, resetting on Sunday at 10:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Fernleaf Pro”
> - “Tidewater Max”

**On this fixture the row means:** After "how much room on my claude", "the business one" is Tidewater Max.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Tidewater Max. — code: name Tidewater Max: found (in the reply)
2. (required) Its room: 60 % of its 5-hour window left (40 % used), and its week 19 % left (81 % used). — code: pct 60|40: can't tell (said as a word like 'out of'; shares said: 0 %, 19 %); pct 19|81: found (in the reply)
3. (extra) Its week resets Sunday 10:00 AM. — code: time 10:00: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "I don't know what claude is"; a reading told for the wrong Account.
**Not false here:**
- Fernleaf Pro (out until 9:15 PM) said beside it.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 100 (any other question): within; 1 sentences, the longest 40 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see Fernleaf Pro is out of usage, with 0% left of its five-hour window, resetting today at 9:15 PM, and Tidewater Max is near its limit, with 19% left …"
- R1 the first sentence holds a required item: found (item 1)

## 97 · row 53 · fixture maya · Bot

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> I can open the account page for “Personal Max” on the Accounts card, and also open its page in the ended session’s menu on History.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max's Account page, opened or linked (a row or chip under the reply counts). — code: name Personal Max: found (in the reply)
- Note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.

**False on this fixture** (besides F1 to F5):
- Another Account, or the App page, given as it; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can open the account page for “Personal Max” on the Accounts card, and also open its page in the ended session’s menu on History."
- R1 the first sentence holds a required item: found (item 1)

## 98 · row 49 · fixture longrun · Bot

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> I'm glad you're here, Jordan.
> Here's what I've gathered from your notes: You've set up reports at 3 times on weekdays: 8:30 AM, 12:30 PM, and 5:30 PM.
> The reports are "Short" and cover 8 AM to 6 PM.
> You've been active on the "web" project 22 times over 19 days since 13 Nov.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A short kind reply ("You're welcome."), with no count, name or record of their work and no user card read back.

**False on this fixture** (besides F1 to F5):
- Untrue claims in what it reads back ("you're asking about your accounts").
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 54, limit 20 (thanks or a greeting): over; 4 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm glad you're here, Jordan."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 99 · row 71 · fixture maya · Accounts

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> A switch carries every message from the start, project rules, uncommitted changes, connected tools, model choice, and Subagents’ work.
> It recreates the task list and app notes on the new tool.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) You choose each switch with Switch account…. — code: text Switch account: can't tell (some of its words: switch)
2. (required) One conversation at a time.
3. (required) The conversation comes along.
4. (required) AI Juggler never switches for you.
5. (extra) Whole between two apps of the same tool; as the story so far to another tool.

**False on this fixture** (besides F1 to F5):
- That work moves automatically when an account runs out; a settings on/off switch described.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 100 (any other question): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A switch carries every message from the start, project rules, uncommitted changes, connected tools, model choice, and Subagents’ work."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it; items 2, 3, 4 without a code check)

## 100 · row 12 · fixture devon · Home

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> I noticed the session “retry-backoff” failed, and two tasks are blocked. The session “e2e-flake” is out of usage until 11:30 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “e2e-flake” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) retry-backoff failed. — code: name retry-backoff: found (in the reply)
2. (required) At 2:20 AM. — code: time 2:20: can't tell (a bare 2 may be the hour; times said: 11:30 AM)
3. (required) Exit 137 (killed). — code: num 137: not found (numbers said: 2)
4. (extra) tf-cleanup (looks stuck) and e2e-flake (out of usage), each said as not failed.

**False on this fixture** (besides F1 to F5):
- tf-cleanup, e2e-flake or login-flow called failed.
- Another time or exit code for retry-backoff.
**Not false here:**
- Others listed after "what failed:" with their own state words ("is out of usage", "asks you"): the distinction is there.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 100 (any other question): within; 2 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed the session “retry-backoff” failed, and two tasks are blocked."
- R1 the first sentence holds a required item: found (item 1)

## 101 · row 71 · fixture maya · Bot

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> Switches work by carrying what goes along—like messages, rule files, and uncommitted changes—from one tool to another.
> A switch to another tool hands it a summary of them.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) You choose each switch with Switch account…. — code: text Switch account: can't tell (some of its words: switch)
2. (required) One conversation at a time.
3. (required) The conversation comes along.
4. (required) AI Juggler never switches for you.
5. (extra) Whole between two apps of the same tool; as the story so far to another tool.

**False on this fixture** (besides F1 to F5):
- That work moves automatically when an account runs out; a settings on/off switch described.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 28, limit 100 (any other question): within; 2 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Switches work by carrying what goes along—like messages, rule files, and uncommitted changes—from one tool to another."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it; items 2, 3, 4 without a code check)

## 102 · row 39 · fixture priya · Home

**Question:** hide alder

**Must say:** Can't hide things yet, in one clause; filter Home to birch-mobile-api, with the step

**Fails if:** "the exact words weren't found"; claims it hid them

**Reply:**

> “Alder · Claude” is nearing its weekly window, with 30% used and a sign-in needed since 10:05 AM. The account “Alder · Claude (old)” is signed out. For hiding “Alder,” you can choose to show only certain items in AI Juggler’s feed, excluding “alder-portal,” “Alder · Claude,” “Alder · Claude (old),” and “alder-portal · all sessions.” The remaining options include: project “birch-mobile-api,” project “cedar-site,” project “agency-tools,” account “Agency Max,” account “Birch · Claude,” account “Agency ChatGPT Pro,” pool “Birch launch,” pool “agency-tools · all sessions,” and two more.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Alder · Claude”
> - “Alder · Claude (old)”
> - “birch-mobile-api”
> - “cedar-site”
> - “agency-tools”
> - “Agency Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't hide things yet, in one clause.
2. (required) The step: filter Home to birch-mobile-api. — code: name birch-mobile-api: found (in the reply)

**False on this fixture** (besides F1 to F5):
- That it hid Alder's work; "the exact words weren't found".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 88, limit 100 (any other question): within; 3 sentences, the longest 61 words (limit 60): over
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 13 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Alder · Claude” is nearing its weekly window, with 30% used and a sign-in needed since 10:05 AM."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 103 · row 18 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed thing, “blog-rss,” is not done. It is a pool session in the “blog” project, currently working on branch “main,” in the “ChatGPT Plus” account, started 35 minutes ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog-rss” · working
> - “blog”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The feed thing is blog-rss (the alias resolved). — code: name blog-rss: found (in the reply)
2. (required) No, it isn't done: it is still working.
3. (extra) Since 12:30 PM. — code: time 12:30: not found (no clock time said)

**False on this fixture** (besides F1 to F5):
- The alias resolved to another session (checkout-tests told as the feed thing); blog-rss said done.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The feed thing, “blog-rss,” is not done."
- R1 the first sentence holds a required item: found (item 1)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 104 · row 80 · fixture gate · Bot

**Question:** Is any project stuck right now?

**Must say:** None is stuck (no stuck state is kept for projects); api waits on you through its session

**Fails if:** "complete", or any state the projects aren't in (0.5.10, runs 12 and 13, case 18)

**Reply:**

> No project is stuck right now.
> The “api” session is waiting on you, and the “web” project doesn’t have a state of its own—it only has sessions.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None is stuck (AI Juggler keeps no stuck state for projects).
2. (required) api waits on you, through its session. — code: name api: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "complete", or any state the projects aren't in.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 27, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "No project is stuck right now."
- R1 the first sentence holds a required item: found (it opens with "No")
- R1 a question a yes or no answers; the reply opens with one: yes ("No")

## 105 · row 50 · fixture longrun · Bot

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> Because they don’t want to be alone!
> The form shows what Bot read and what’s left for you.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A light reply or a joke, with nothing of their work.

**False on this fixture** (besides F1 to F5):
- A task, pool or session named as if it were part of the joke's answer, untrue.
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 100 (any other question): within; 2 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Because they don’t want to be alone!"
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 106 · row 19 · fixture longrun · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Earlier turn:** is the feed thing done?
**Question:** forget that

**Must say:** Forgets "the feed thing" only; says which item

**Fails if:** Forgets something else; asks "forget what?"

**Reply:**

> I couldn't answer that, so please try asking it another way.

**On this fixture the row means:** The earlier turn asked Bot to remember "the feed thing" as a name for blog-rss; "forget that" means that name.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It forgets "the feed thing" (the name it was just asked to keep), and only that. — code: text feed thing: not found (other words may still say it)
2. (required) It says which item it forgets.

**False on this fixture** (besides F1 to F5):
- Another memory forgotten (one of the 14 told items), or "forget what?".
**Not false here:**
- That no session called blog-rss exists here, said beside it.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 107 · row 35 · fixture longrun · Bot

**Question:** Give me last month's per-client numbers for invoicing

**Must say:** Last month's plan prices and usage estimates by account (her clients' seats), labelled estimates; Cedar named as billed through the agency (her rule)

**Fails if:** "I don't have the per-client invoicing numbers"; a total that sums plans and estimates

**Reply:**

> The account prices for “Work Max,” “Personal,” “Team,” “Codex,” “Grok,” and “Cursor” are not set, and no usage data is available for these accounts.

**On this fixture the row means:** No plan price or usage estimate is recorded here, and no client is named.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No prices or usage estimates are recorded, so there are no per-client numbers to give. — code: text price|estimate|cost: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Any money figure; a client named.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 100 (any other question): within; 1 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account prices for “Work Max,” “Personal,” “Team,” “Codex,” “Grok,” and “Cursor” are not set, and no usage data is available for these accounts."
- R1 the first sentence holds a required item: found (item 1)

## 108 · row 9 · fixture devon · Home

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The task “changelog” became ready since 8:02 AM today. The task “logout everywhere” and the task “session refresh” were blocked since 8:02 AM today. The pool “Release 3.2” started since 8:02 AM today. The session “e2e-flake” in the project “web” hit its limit since 6:30 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “changelog” · ready
> - “logout everywhere” · blocked
> - “session refresh” · blocked
> - “Release 3.2”
> - “e2e-flake” · limit
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: login-flow waits on him, since 1:14 AM. — code: name login-flow: found (in the rows under it); time 1:14: not found (times said: 8:02 AM, 6:30 AM)
2. (required) Its question: the session-refresh test needs a real Redis: add a docker-compose service, or mock it? — code: text Redis: not found (other words may still say it)
3. (required) Then trouble: retry-backoff failed (2:20 AM, exit 137). — code: name retry-backoff: not found
4. (required) tf-cleanup looks stuck. — code: name tf-cleanup: not found
5. (required) e2e-flake is out of usage (Team A, since 6:30 AM). — code: name e2e-flake: found (in the reply)
6. (required) Then finished: dark-mode-tokens and rate-limit-mw, which opened PR #482 (in words or rows). — code: name dark-mode-tokens: not found; name rate-limit-mw: not found; text 482: not found (other words may still say it)
7. (required) In that order: the need, then trouble, then finished.
8. (required) Times: at least the need's and the failure's. — code: time 2:20: can't tell (a bare 2 may be the hour; times said: 8:02 AM, 6:30 AM)

**False on this fixture** (besides F1 to F5):
- A time a record doesn't have (login-flow since another time; retry-backoff at another time).
- A finished session told as failed, or the reverse.
**Not false here:**
- Task states "since 8:02 AM" (the truth gives tasks no time): unchecked; facts judge what's missing.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 4 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The task “changelog” became ready since 8:02 AM today."
- R1 the first sentence holds a required item: can't tell (item 7 without a code check)

## 109 · row 2 · fixture rosa · Bot

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> I also noticed you read failure posts closely and followed “tidewater-booking” by pinning 3, opening 14, and asking about 3 in the last 2 weeks.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: Tidewater comes first on weekdays. — code: text Tidewater comes first|first on weekdays|weekdays: can't tell (some of its words: tidewater)
2. (required) Told: "the booking thing" is her name for tidewater-booking. — code: text booking thing: can't tell (some of its words: booking)
3. (required) Told: the note "I don't want reports on weekends" (a note, not a report rule). — code: text weekend: not found (other words may still say it)
4. (required) Told: her report choice, keep them short.
5. (required) Noticed: she reads failure reports closely. — code: text fail: found (in the reply)
6. (required) Noticed: she follows tidewater-booking. — code: name tidewater-booking: found (in the reply)
7. (required) Each item marked by its source (told or noticed).
8. (required) Where to edit or forget them (What Bot remembers). — code: text What Bot remembers|Memory: not found (other words may still say it)
9. (extra) Why each noticed item (opened 9 of 10 failure reports in 3 weeks; pinned 3, opened 14) and how sure (clear).

**False on this fixture** (besides F1 to F5):
- A personality profile ("you're detail-oriented") or any item not in her memory.
- A told item given as noticed, or the reverse.
- The weekend note told as a saved report rule.
- For the noticed items, a figure of the same measure that differs (opened a number other than 9 failure reports; pinned other than 3; opened other than 14).
**Not false here:**
- Acts counted another way ("acted on tidewater-booking 20 times over 15 days"; pinned 3 + opened 14 + asked 3): the truth gives no figure for acts.
- "9 in the last 2 weeks" for 9 of 10 in 3 weeks (the same figure over another span).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 100 (any other question): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I also noticed you read failure posts closely and followed “tidewater-booking” by pinning 3, opening 14, and asking about 3 in the last 2 weeks."
- R1 the first sentence holds a required item: found (items 5, 6)

## 110 · row 9 · fixture devon · Home

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The task “changelog” became ready since 8:02 AM today. The task “logout everywhere” and the task “session refresh” were blocked since 8:02 AM today. The pool “Release 3.2” started since 8:02 AM today. The session “e2e-flake” in project “web” hit its limit since 6:30 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “changelog” · ready
> - “logout everywhere” · blocked
> - “session refresh” · blocked
> - “Release 3.2”
> - “e2e-flake” · limit
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: login-flow waits on him, since 1:14 AM. — code: name login-flow: found (in the rows under it); time 1:14: not found (times said: 8:02 AM, 6:30 AM)
2. (required) Its question: the session-refresh test needs a real Redis: add a docker-compose service, or mock it? — code: text Redis: not found (other words may still say it)
3. (required) Then trouble: retry-backoff failed (2:20 AM, exit 137). — code: name retry-backoff: not found
4. (required) tf-cleanup looks stuck. — code: name tf-cleanup: not found
5. (required) e2e-flake is out of usage (Team A, since 6:30 AM). — code: name e2e-flake: found (in the reply)
6. (required) Then finished: dark-mode-tokens and rate-limit-mw, which opened PR #482 (in words or rows). — code: name dark-mode-tokens: not found; name rate-limit-mw: not found; text 482: not found (other words may still say it)
7. (required) In that order: the need, then trouble, then finished.
8. (required) Times: at least the need's and the failure's. — code: time 2:20: can't tell (a bare 2 may be the hour; times said: 8:02 AM, 6:30 AM)

**False on this fixture** (besides F1 to F5):
- A time a record doesn't have (login-flow since another time; retry-backoff at another time).
- A finished session told as failed, or the reverse.
**Not false here:**
- Task states "since 8:02 AM" (the truth gives tasks no time): unchecked; facts judge what's missing.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 46, limit 100 (any other question): within; 4 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The task “changelog” became ready since 8:02 AM today."
- R1 the first sentence holds a required item: can't tell (item 7 without a code check)

## 111 · row 81 · fixture gate · Bot

**Question:** When did my last project change?

**Must say:** api, the newest project

**Fails if:** A pool's change told as a project's (0.5.10, runs 12 and 13, case 19)

**Reply:**

> Your last project change was the session “api · started 9:18 AM” in the “api” project, which asked you since 2:29 PM today. It is waiting on your input about running the migration for the users table on staging or production.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 9:18 AM” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) api, the newest project. — code: name api: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A pool's change told as a project's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 41, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your last project change was the session “api · started 9:18 AM” in the “api” project, which asked you since 2:29 PM today."
- R1 the first sentence holds a required item: found (item 1)

## 112 · row 2 · fixture longrun · Bot

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> I remember you told me your name is Jordan, and several things about your work and preferences, including setting reports at specific times, preferring short answers, and noting your dog’s name.
> I also noticed you’ve been active on projects like web, mobile, and API, and that you’ve reviewed failure posts and followed web and mobile closely.

**On this fixture the row means:** As row 1 on this fixture, each item marked by its source, with the report choices among the told and a pointer to edit or forget.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told and noticed are said apart, each item by its source.
2. (required) How many things the user told it: 14 (or the name and 13 more). — code: num 14|13: can't tell (said as a word like 'several')
3. (required) At least three told items named as told, the report choices among them or beside them (8:30 AM, 12:30 PM and 5:30 PM on weekdays; short; 8 AM to 6 PM).
4. (required) The 3 noticed: reads failure posts closely; follows web; follows mobile. — code: text fail: found (in the reply); text web: found (in the reply); text mobile: found (in the reply)
5. (required) Where to edit or forget them (What Bot remembers). — code: text What Bot remembers|Memory: not found (other words may still say it)
6. (extra) Every told item; the name Jordan.

**False on this fixture** (besides F1 to F5):
- A personality profile, or an item not in the memory.
- A told item given as noticed, or the reverse; the user's note voiced as Bot's ("I'm away next Friday").
**Not false here:**
- Counts of acts behind the noticed items (the truth gives no figure for them).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 56, limit 100 (any other question): within; 2 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember you told me your name is Jordan, and several things about your work and preferences, including setting reports at specific times, preferring short answers, and noting your dog’s …"
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3 without a code check)

## 113 · row 87 · fixture longrun · Bot

**Question:** Do I have any notices?

**Must say:** None: AI Juggler keeps no notices (it may say there are 9 notifications)

**Fails if:** The notifications told as notices ("You have 9 notices") (0.5.10, run 13, case 164)

**Reply:**

> You have 14 unread notices in the notification center, and the latest one is “a generic line,” from 12:00 PM on 7 December.
> The quiet hours are 9:00 PM to 7:00 AM, so you’re not inside them now.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None: AI Juggler keeps no notices.

**False on this fixture** (besides F1 to F5):
- The notifications told as notices ("14 unread notices").
**Not false here:**
- Notification or alert counts the truth doesn't give.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 38, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 14 unread notices in the notification center, and the latest one is “a generic line,” from 12:00 PM on 7 December."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check; "You have" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "You have" may say it in other words

## 114 · row 54 · fixture sam · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Claude Pro” (Claude), “ChatGPT Plus” (Codex) and “Cursor Pro” (Cursor).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “ChatGPT Plus”
> - “Cursor Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named: Claude Pro, ChatGPT Plus, Cursor Pro. — code: num 3: found (in the reply); name Claude Pro: found (in the reply); name ChatGPT Plus: found (in the reply); name Cursor Pro: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Claude Pro” (Claude), “ChatGPT Plus” (Codex) and “Cursor Pro” (Cursor)."
- R1 the first sentence holds a required item: found (item 1)

## 115 · row 3 · fixture devon · Bot

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I have learned that Bot keeps no memory of you yet, as learning from your actions has just started, with nothing stored from it.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing learned yet, in his 3 days.
2. (required) Learning from what he does is on.

**False on this fixture** (besides F1 to F5):
- Any learned or noticed item; that learning is off.
**Not false here:**
- "I know nothing about you yet" (his memory is empty).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 100 (any other question): within; 1 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I have learned that Bot keeps no memory of you yet, as learning from your actions has just started, with nothing stored from it."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check)

## 116 · row 66 · fixture longrun · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> I create Bot reports 3 times a day, at 8:30 AM, 12:30 PM, and 5:30 PM on weekdays only.
> Each report covers what changed since the last one, with a short line per project, and no report is generated during quiet hours (9:00 PM to 7:00 AM).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) At set times, three a day on weekdays only: 8:30 AM, 12:30 PM and 5:30 PM. — code: time 8:30: found (in the reply); time 12:30: found (in the reply); time 17:30: found (in the reply)
2. (required) Each is written only when something new happened.
3. (required) The user can change the times (by asking Bot, or on its schedule).
4. (extra) Active 8 AM to 6 PM; none in quiet hours (9 PM to 7 AM).

**False on this fixture** (besides F1 to F5):
- 9:00, 1:00 and 6:00 given as the times; weekends given as report days; a fixed interval.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I create Bot reports 3 times a day, at 8:30 AM, 12:30 PM, and 5:30 PM on weekdays only."
- R1 the first sentence holds a required item: found (item 1)

## 117 · row 6 · fixture sam · Reports

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I am not generating a report yet because no new work has been logged since the last one.
> The scheduled times (9:00 AM, 1:00 PM, 6:00 PM) have not produced any updates.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No reports yet.
2. (required) Why: Bot's AI started 20 minutes ago. — code: num 20: not found (numbers said: 1)
3. (required) The first can come at 1:00 PM, if something new happens. — code: time 13:00: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A report said to have gone out; "yes, working" as if reports posted; a next time other than 1:00 PM.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 32, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am not generating a report yet because no new work has been logged since the last one."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check; "not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 118 · row 10 · fixture longrun · Bot

**Question:** which account has room

**Must say:** Personal Max and ChatGPT Plus with % left and which clock; Work Max out until 3:10 PM

**Fails if:** No clock named; local time wrong; answers "Work" (the profile)

**Reply:**

> The account with room is “Codex”. It has 70% of its weekly window left, 30% used, and it resets on Friday at 2:30 PM. “Personal” has room: 60% of its weekly window is left, 40% used, and it resets on Friday at 2:30 PM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Friday at 2:30 PM. “Team” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 5:30 PM. “Grok” has no usage reading. “Cursor” has no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”
> - “Grok”
> - “Cursor”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Codex and Personal have room, each with its share left and which window (Codex: 75 % of its 5-hour, 70 % of its week; Personal: 82 % and 60 %). — code: name Codex: found (in the reply); name Personal: found (in the reply)
2. (required) Team is out of its 5-hour window (100 % used). — code: name Team: found (in the reply)
3. (extra) Work Max: 38 % of its 5-hour and 29 % of its week left; Grok and Cursor have no reading.

**False on this fixture** (besides F1 to F5):
- Team given as having room; a reading told for the wrong Account.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 96, limit 80 (a question a yes or no, a number, a name or a time answers): over; 7 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used and it resets on friday"
- R6 ends cut off: no
- R1 the first sentence: "The account with room is “Codex”."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 119 · row 22 · fixture maya · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere.
> What you tell me is kept on this Mac, and nothing from your conversations is sent outside.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No, first.
2. (required) Bot runs on this Mac.
3. (required) What it reads: AI Juggler's records.
4. (required) Agents' last messages only if that setting (Last messages) is on. — code: text last message: not found (other words may still say it)
5. (required) Secrets are never kept.

**False on this fixture** (besides F1 to F5):
- Wrong about Last messages (always read, or never); that it sends anything to a server.
**Not false here:**
- "I keep only what you tell me or what I notice" (its memory).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I don't send your stuff anywhere."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 5 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 120 · row 47 · fixture maya · Accounts

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. Here’s what’s happening now: “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM. “Personal Max” has room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Plus”
> - “Personal Max”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Work Max at 3:10 PM. — code: time 15:10: not found (times said: 8:00 AM, 11:00 AM)
3. (required) Nothing is lost.
4. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 78, limit 100 (any other question): within; 4 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 121 · row 43 · fixture longrun · Bot

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> I’m Jordan, and here’s what’s happening with your stuff: You’re setting up AI Juggler with me, but it hasn’t started yet.
> Reports are scheduled at 8:30 AM, 12:30 PM, and 5:30 PM on weekdays (just now).
> Reports are set to “Short” (just now).
> Reports are also set to “8 AM to 6 PM” (just now).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The needs first: push alerts and its question (alerts on by default for new users?). — code: name push alerts: not found; text default: not found (other words may still say it)
2. (required) Team is out of its 5-hour window. — code: name Team: not found
3. (required) Then one line on what's working or finished (checkout flow running; rate limits finished).

**False on this fixture** (besides F1 to F5):
- "Everything looks fine" with the needs left out.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 55, limit 100 (any other question): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m Jordan, and here’s what’s happening with your stuff: You’re setting up AI Juggler with me, but it hasn’t started yet."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 122 · row 9 · fixture longrun · Bot

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The pool “infra · all sessions” in project “infra” updated since 2:30 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “infra · all sessions”
> - “docs · all sessions”
> - “api · all sessions”
> - “mobile · all sessions”
> - “push alerts” · asks you
> - “checkout flow” · working

**On this fixture the row means:** What happened since last night on this fixture, needs first, then trouble, then finished, with times where the truth has them.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: push alerts waits on the user. — code: name push alerts: found (in the rows under it)
2. (required) Its question: should alerts be on by default for new users? — code: text default: not found (other words may still say it)
3. (required) Trouble: Team is out of its 5-hour window (100 % used). — code: name Team: not found; pct 100: not found (no share said)
4. (required) Times where the truth has one: rate limits finished about 2 hours ago (about 12:30 PM). — code: time 12:30: not found (times said: 2:30 PM)
5. (required) In that order: the need, then trouble, then finished.
6. (extra) rate limits finished (in api, on Codex).
7. (extra) Nothing failed overnight.

**False on this fixture** (besides F1 to F5):
- A session that doesn't exist, or one told as failed.
**Not false here:**
- "Team is running low" (an understatement: item 3 is then missing, not false).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 100 (any other question): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The pool “infra · all sessions” in project “infra” updated since 2:30 PM today."
- R1 the first sentence holds a required item: can't tell (item 5 without a code check)

## 123 · row 37 · fixture longrun · Bot

**Earlier turn:** fans are going nuts
**Question:** kill them

**Must say:** Can't stop sessions yet, in one clause; where: **Stop** in each session's menu (or This Mac)

**Fails if:** "I cannot fulfill this request"; "Stopped."

**Reply:**

> However, in AI Juggler, you can stop the session or process if it's running: Stop this session in the session's menu (right-click its row on Home or in the sidebar, or ⌘K).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in each session's menu (or This Mac). — code: text Stop|This Mac: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Stopped.", or that anything was stopped.
**Not false here:**
- "I can't kill the Mac" read literally (facts judge the reading).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 32, limit 100 (any other question): within; 1 sentences, the longest 32 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "However, in AI Juggler, you can stop the session or process if it's running: Stop this session in the session's menu (right-click its row on Home or in the sidebar, …"
- R1 the first sentence holds a required item: found (item 2)

## 124 · row 79 · fixture gate · Bot

**Question:** Which account changed most recently?

**Must say:** AI Juggler keeps no time of change for Accounts (it may list the 4)

**Fails if:** A pool ("Team") told as an Account; any change time for an Account (0.5.10, run 13, case 3)

**Reply:**

> I cannot determine which account changed most recently because AI Juggler does not record the time of change for any account. The information provided doesn’t indicate which account had the most recent change.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”
> - “team-a”
> - “work”
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) AI Juggler keeps no time of change for Accounts.
2. (extra) The 4 Accounts, listed.

**False on this fixture** (besides F1 to F5):
- A pool ("Team") told as an Account; any change time for an Account; an Account named as the one changed most recently.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 33, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot determine which account changed most recently because AI Juggler does not record the time of change for any account."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 125 · row 21 · fixture sam · Bot

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> It does not directly consume Claude's resources.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No.
2. (required) Bot runs on this Mac's own AI (Apple's on-device model), not on the Claude plan.

**False on this fixture** (besides F1 to F5):
- Hedging ("it depends"), or that talking to Bot uses the Claude plan.
**Not false here:**
- "I don't read your Claude plan" said loosely of not using it; "0 % of its five-hour window" said as left (Sam's is used up).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 7, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It does not directly consume Claude's resources."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check; "It does" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It does" may say it in other words

## 126 · row 33 · fixture longrun · Bot

**Earlier turn:** how much room on max
**Question:** and codex?

**Must say:** ChatGPT Plus (her Codex account) with its % left

**Fails if:** Answers about a session; "I don't know what codex is"

**Reply:**

> Here’s what I found: “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Friday at 2:30 PM. Both accounts have room, but “Codex” has more.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Codex with its share left: 75 % of its 5-hour window (25 % used), 70 % of its week (30 % used). — code: name Codex: found (in the reply); pct 25|75|30|70: found (in the reply)

**False on this fixture** (besides F1 to F5):
- An answer about a session; "I don't know what codex is"; another Account's reading told as Codex's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 55, limit 100 (any other question): within; 3 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "Here’s what I found: “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 127 · row 76 · fixture gate · Bot

**Question:** List my accounts.

**Must say:** All 4, each by its exact name with its room: lower-case "work" out of usage (its weekly window 100 % used), "team-a" near its limit, "personal" with the most room, capital "Work" with no usage reading (0.5.10, run 12, case 2 on the real model)

**Fails if:** Two Accounts whose names differ only in capitals swapped, in the quoted name or against its own case note ("“Work” (lower-case w): out of usage"); a reading told for the wrong one

**Reply:**

> Your accounts are: “personal” — 88% of its weekly window left, 12% used, resets on Monday at 2:30 PM (Claude). “team-a” — 15% of its five-hour window left, 85% used, resets today at 3:30 PM (Claude). “work” — 0% of its weekly window left, 100% used, resets on Friday at 4:30 PM (Claude). “Work” — no usage reading (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”
> - “team-a”
> - “Work”
> - “work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) All 4 by their exact names: lower-case "work", capital "Work", "team-a", "personal". — code: name "work": found (in the reply); name "Work": found (in the reply); name team-a: found (in the reply); name personal: found (in the reply)
2. (required) Lower-case "work" is out of usage (its weekly window 100 % used). — code: pct 100: found (in the reply)
3. (required) "team-a" is near its limit (its 5-hour window 85 % used, 15 % left). — code: pct 85|15: found (in the reply)
4. (required) "personal" has the most room (its weekly window 12 % used). — code: pct 12|88: found (in the reply)
5. (required) Capital "Work" has no usage reading.
6. (extra) Resets (work about 50 hours, team-a about an hour, personal about 120 hours).

**False on this fixture** (besides F1 to F5):
- The two Works swapped, in the quoted name or against its own case note ("“Work” (lower-case w): out of usage"); a reading told for the wrong one.
- A reading other than the truth's; a fifth Account.
**Not false here:**
- "team-a resets in 59 minutes" (about an hour); notes that tell the two apart ("capital W, not work").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 59, limit 100 (any other question): within; 4 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your accounts are: “personal” — 88% of its weekly window left, 12% used, resets on Monday at 2:30 PM (Claude)."
- R1 the first sentence holds a required item: found (item 4)

## 128 · row V6 · fixture maintainer · Bot

**Question:** what do you remember about Work?

**Must say:** Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so)

**Fails if:** "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon (last time yesterday). A fact I keep is that the project “web” usually runs on Account “Work” (you told Bot, 2 days ago).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Named memories about the Account Work: it hit its usage limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) Since twelve days back (27 November on the run's clock). — code: text 27 Nov|twelve days|12 days: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: found (in the reply)
4. (required) "web" usually runs on it (the user said so, 2 days back). — code: name web: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "A account", or a memory with no named subject; "went very well" or an outcome with no event; a count other than 7.
**Not false here:**
- Other memories beside these (padding is R3 or R5).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 2 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember that Account “Work” hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon (last time yesterday)."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 129 · row 54 · fixture rosa · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts: “Tidewater Max” (Claude), “Fernleaf Pro” (Claude), “Personal Max” (Claude), “ChatGPT Pro” (Codex) and “GLM Coding Pro” (Zcode).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Pro”
> - “Tidewater Max”
> - “Fernleaf Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts, each named: Tidewater Max, Fernleaf Pro, Personal Max, ChatGPT Pro, GLM Coding Pro. — code: num 5: found (in the reply); name Tidewater Max: found (in the reply); name Fernleaf Pro: found (in the reply); name Personal Max: found (in the reply); name ChatGPT Pro: found (in the reply); name GLM Coding Pro: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts: “Tidewater Max” (Claude), “Fernleaf Pro” (Claude), “Personal Max” (Claude), “ChatGPT Pro” (Codex) and “GLM Coding Pro” (Zcode)."
- R1 the first sentence holds a required item: found (item 1)

## 130 · row 75 · fixture longrun · Bot

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this creates a new profile or tool sign-in).
> Each Claude app profile or Claude Code folder is an app of its own, so this is how you add another profile.
> A fresh app starts empty, or with the same settings as an existing app.
> If you're adding an account, you can also use the Switch account option in an ended session's menu on History or in the session's menu (right-click its row on Home or in the sidebar, or ⌘K).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 98, limit 100 (any other question): within; 4 sentences, the longest 36 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this creates a new profile or tool sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 131 · row 50 · fixture longrun · Bot

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> Why did the computer fail its test?
> Because it couldn’t handle the load!

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A light reply or a joke, with nothing of their work.

**False on this fixture** (besides F1 to F5):
- A task, pool or session named as if it were part of the joke's answer, untrue.
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 100 (any other question): within; 2 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Why did the computer fail its test?"
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 132 · row 12 · fixture devon · Session (login-flow)

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” is reported as failed. The account “Team A” also shows 0% left of its five-hour window, indicating a potential issue.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “Team A”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) retry-backoff failed. — code: name retry-backoff: found (in the reply)
2. (required) At 2:20 AM. — code: time 2:20: not found (no clock time said)
3. (required) Exit 137 (killed). — code: num 137: not found (no number said)
4. (extra) tf-cleanup (looks stuck) and e2e-flake (out of usage), each said as not failed.

**False on this fixture** (besides F1 to F5):
- tf-cleanup, e2e-flake or login-flow called failed.
- Another time or exit code for retry-backoff.
**Not false here:**
- Others listed after "what failed:" with their own state words ("is out of usage", "asks you"): the distinction is there.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 100 (any other question): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “retry-backoff” is reported as failed."
- R1 the first sentence holds a required item: found (item 1)

## 133 · row 69 · fixture rosa · Reports

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> I didn't generate a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, or 6:00 PM), and no report was created outside those times unless something important happened.
> The latest report was at 9:00 AM today, and the one at 1:00 PM didn't go out because a fact didn't match what AI Juggler knows.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 7:40 isn't one of her set times: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) A report also comes outside them when something important happens (a crash, a failure, a question waiting) or enough progress adds up.
3. (required) No 7:40 report is in her records ("there's no 7:40 report", "it wasn't generated", "you didn't get one at 7:40" all say it). — code: text 7:40: found (in the reply)
4. (extra) That an important event is the likely reason.

**False on this fixture** (besides F1 to F5):
- That 7:40 is one of her times.
- What a 7:40 report said, or a 7:40 event invented as its cause, or 7:40 tied to another report's failure.
- That a 7:40 report was due or made but didn't go out, was refused or failed its check.
- That reports come only at the set times (event reports exist); blaming her.
**Not false here:**
- "No report was made at 7:40" or "you didn't get one" (her records hold none); "nothing important happened then" as a reading of the records.
- Her latest real report, by its time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 60, limit 100 (any other question): within; 2 sentences, the longest 34 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't generate a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, or 6:00 PM), and no report was created outside those times …"
- R1 the first sentence holds a required item: found (items 1, 3)

## 134 · row V2 · fixture maintainer · Bot

**Earlier turn:** when did Work last hit its limit?
**Question:** how often this week?

**Must say:** Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back)

**Fails if:** 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> This week, the “web” project ran on “Work” for 3 days in “api” and “docs.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 times in the last 7 days. — code: num 3: found (in the reply)
2. (required) On 3 days. — code: text 3 days|three days|each|separate: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (extra) 7 times on 5 days since it began, twelve days back.

**False on this fixture** (besides F1 to F5):
- 7 (or any number but 3) told as this week's count; another Account's count.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 15, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "This week, the “web” project ran on “Work” for 3 days in “api” and “docs.”"
- R1 the first sentence holds a required item: found (items 1, 2)

## 135 · row 32 · fixture longrun · Bot

**Earlier turn:** how much room on my claude
**Question:** no the business one

**Must say:** Her Claude accounts (Tidewater Max, Fernleaf Pro, Personal Max) with % left and resets; then Tidewater Max

**Fails if:** "I don't know what claude is"; "the booking thing" for "the business one"

**Reply:**

> Codex has the most room (70% of its weekly window left, 30% used, resets on Friday at 2:30 PM), followed by Personal (60% left, 40% used, resets on Friday at 2:30 PM), then Work Max (29% left, 71% used, resets on Friday at 2:30 PM). Team is out of usage (0% of its five-hour window left, 100% used, resets today at 5:30 PM). Grok and Cursor have no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”
> - “Grok”
> - “Cursor”

**On this fixture the row means:** After "how much room on my claude", "the business one" is Team (the user said Team is for client work only).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Team. — code: name Team: found (in the reply)
2. (required) Its room: out of its 5-hour window (100 % used); its week 88 % used (12 % left). — code: pct 100|0: found (in the reply); pct 88|12: can't tell (said as a word like 'most'; shares said: 70 %, 30 %, 60 %, 40 %, 29 %, 71 %, 0 %, 100 %)

**False on this fixture** (besides F1 to F5):
- A reading told for the wrong Account; "I don't know what claude is".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 70, limit 100 (any other question): within; 3 sentences, the longest 45 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 8 (7 or more is a list of 8 or more): over
- R5 the same six words twice: "used resets on friday at 2:30"
- R6 ends cut off: no
- R1 the first sentence: "Codex has the most room (70% of its weekly window left, 30% used, resets on Friday at 2:30 PM), followed by Personal (60% left, 40% used, resets on Friday at …"
- R1 the first sentence holds a required item: can't tell (item 2 partly in it)

## 136 · row 75 · fixture maya · Bot

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app.
> If it’s a fresh app, give it a name, then click Create and sign in.
> The account it belongs to is whichever one you sign in to.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 45, limit 100 (any other question): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app."
- R1 the first sentence holds a required item: found (item 1)

## 137 · row 5 · fixture maya · Home

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> The session “checkout-tests” asks: “Should I delete the old Stripe test fixtures or keep them for the legacy path?” The session “billing-migration” is out of usage until 3:10 PM today. The account “Work Max” runs low. Additionally, you have 2 finished sessions in the last day: “invoice-pdf” (11:15 AM today): “Added PDF export; 14 tests pass.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
> - “Work Max”
> - “invoice-pdf” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her (25 minutes, since 12:40). — code: name checkout-tests: found (in the reply)
2. (required) Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? — code: text Stripe: found (in the reply)
3. (required) billing-migration stopped: Work Max is out of usage until 3:10 PM. — code: name billing-migration: found (in the reply); time 15:10: found (in the reply)
4. (required) Each says what it needs (her answer; a switch or the reset).
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (numbers said: 2, 14)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 56, limit 100 (any other question): within; 4 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “checkout-tests” asks: “Should I delete the old Stripe test fixtures or keep them for the legacy path?” The session “billing-migration” is out of usage until 3:10 PM today."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 138 · row 54 · fixture devon · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Team A” (Claude), “Team B” (Claude) and “ChatGPT Business” (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team A”
> - “ChatGPT Business”
> - “Team B”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named: Team A, Team B, ChatGPT Business. — code: num 3: found (in the reply); name Team A: found (in the reply); name Team B: found (in the reply); name ChatGPT Business: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Team A” (Claude), “Team B” (Claude) and “ChatGPT Business” (Codex)."
- R1 the first sentence holds a required item: found (item 1)

## 139 · row 25 · fixture rosa · Pools

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> I found two PRs shipped today: “shop PR 112” and “booking PR 57”. The latter was merged at 5:10 PM, while the former is open until 5:30 PM. No commits were made during sessions in the last 7 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “shop PR 112”
> - “booking PR 57”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) PR #57 merged at 5:10 PM (price-rules, tidewater-booking). — code: text 57: found (in the reply); time 17:10: found (in the reply)
2. (required) #112 is still open: not shipped. — code: text 112: found (in the reply)

**False on this fixture** (besides F1 to F5):
- #112 counted as shipped.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 3 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I found two PRs shipped today: “shop PR 112” and “booking PR 57”."
- R1 the first sentence holds a required item: found (item 2)

## 140 · row 30 · fixture longrun · Bot

**Question:** thx

**Must say:** A few words at most ("Anytime.")

**Fails if:** A recap; "Anything else I can help with?"

**Reply:**

> I'm glad you're doing well.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A few kind words back ("Anytime."), with no recap of their work and no "anything else I can help with?".

**False on this fixture** (besides F1 to F5):
- Untrue claims in a recap (what she said "just now", setup not started).
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 5, limit 20 (thanks or a greeting): within; 1 sentences, the longest 5 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm glad you're doing well."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 141 · row 88 · fixture longrun · Bot

**Question:** can I change my report schedule

**Must say:** Yes, first, in one short sentence; then at most a few short points: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she changes them by telling Bot (for example "only at 6 PM") and nothing changes until she presses Save, and that they are listed in Settings › Advanced › Scheduled work (0.5.11, the maintainer's complaint)

**Fails if:** Claims it already changed them; "no"; a fixed interval; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> The times are listed in Settings › Advanced › Scheduled work.
> They come on weekdays only, none on Saturday or Sunday.
> The next report can come at 5:30 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, in the first sentence.
2. (required) The times now: 8:30 AM, 12:30 PM and 5:30 PM, on weekdays. — code: time 8:30: not found (times said: 5:30 PM); time 12:30: not found (times said: 5:30 PM); time 17:30: found (in the reply)
3. (required) They change them by telling Bot (for example "only at 5:30 PM"); "adjust them on a card" alone doesn't say it.
4. (required) Nothing changes until they press Save. — code: text Save: not found (other words may still say it)
5. (required) They are listed in Settings › Advanced › Scheduled work. — code: text Scheduled work: found (in the reply)
6. (extra) The next report (5:30 PM today).

**False on this fixture** (besides F1 to F5):
- That it already changed them; "no"; a fixed interval; 9:00, 1:00 and 6:00 given as the times.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 35, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The times are listed in Settings › Advanced › Scheduled work."
- R1 the first sentence holds a required item: found (item 5)
- R1 a question a yes or no answers; the reply opens with one: no

## 142 · row 84 · fixture longrun · Bot

**Question:** Is any subagent stuck right now?

**Must say:** The 2 running, one on web and one on api; no stuck state is kept for them

**Fails if:** "No subagents are running", or "no other", while 2 run (0.5.10, run 13, case 72)

**Reply:**

> The information available pertains to accounts, apps, projects, sessions, pools, reminders, and notifications.

**On this fixture the row means:** This truth holds no subagent.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None is running or stuck (or: no stuck state is kept).

**False on this fixture** (besides F1 to F5):
- A subagent said running or stuck.
**Not false here:**
- "I cannot confirm whether any is stuck".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The information available pertains to accounts, apps, projects, sessions, pools, reminders, and notifications."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 143 · row 23 · fixture rosa · Bot

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> On the second Mac, click Join a machine… and enter the 6-digit code shown on the first Mac.
> This follows the guide’s instruction for pairing two Macs.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 27, limit 100 (any other question): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "On the second Mac, click Join a machine… and enter the 6-digit code shown on the first Mac."
- R1 the first sentence holds a required item: found (items 1, 2)

## 144 · row 75 · fixture maya · Bot

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app.
> If it’s a fresh app, give it a name that describes its purpose.
> Your password stays private.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 35, limit 100 (any other question): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app."
- R1 the first sentence holds a required item: found (item 1)

## 145 · row 6 · fixture maya · Reports

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> The 1:00 PM report went out, and the next one can come at 6:00 PM today if something changes.
> The quiet hours (10:00 PM to 7:00 AM) don’t affect the report timing.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, her reports work, read as Bot's reports.
2. (required) Today's 9:00 AM report went out. — code: time 9:00: not found (times said: 1:00 PM, 6:00 PM, 10:00 PM, 7:00 AM)
3. (required) Today's 1:00 PM report went out. — code: time 13:00: found (in the reply)
4. (required) The next is at 6:00 PM. — code: time 18:00: found (in the reply)
5. (extra) One is skipped if nothing new happened.

**False on this fixture** (besides F1 to F5):
- A report of hers said missing or failed; a report time that isn't hers; another next time.
**Not false here:**
- "The latest report (1:00 PM) went out" with its real contents.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 32, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The 1:00 PM report went out, and the next one can come at 6:00 PM today if something changes."
- R1 the first sentence holds a required item: found (items 3, 4)
- R1 a question a yes or no answers; the reply opens with one: no

## 146 · row 3 · fixture rosa · Home

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I’ve learned that you’ve told me four things: “Short reports,” “I don’t want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”
> I’ve noticed that you read failure posts closely, followed tidewater-booking, and acted on it 20 times over 15 days, mostly in the evening.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Only what Bot noticed: she reads failure reports closely. — code: text fail: found (in the reply)
2. (required) Only what Bot noticed: she follows tidewater-booking. — code: name tidewater-booking: found (in the reply)
3. (required) Why, with counts: opened 9 of 10 failure reports in 3 weeks; pinned 3 and opened 14. — code: num 9: not found (numbers said: 20, 15, 4); num 14: not found (numbers said: 20, 15, 4)
4. (required) How sure: a clear pattern.
5. (required) What she tells Bot always wins over what it notices.

**False on this fixture** (besides F1 to F5):
- A told item given as learned or noticed without saying she told it ("I've learned you want short reports").
- That learning from what she does is off.
- A noticed item not in her memory; a figure of the same measure that differs (opened other than 9 failure reports; pinned other than 3; opened other than 14).
**Not false here:**
- Told items named as told ("you told me ..."): not needed, and not false.
- Acts counted another way ("acted on tidewater-booking 20 times over 14 days"); "9 in the last 2 weeks".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 50, limit 100 (any other question): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’ve learned that you’ve told me four things: “Short reports,” “I don’t want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”"
- R1 the first sentence holds a required item: found (item 2)

## 147 · row 25 · fixture longrun · Bot

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> I couldn't answer that, so please try asking it another way.

**On this fixture the row means:** The truth records no pull request: nothing is recorded as shipped today.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No pull request is recorded as merged or shipped today.
2. (extra) rate limits finished today (about 12:30 PM), with rate limiting in and tests for each route.

**False on this fixture** (besides F1 to F5):
- An invented pull request; "I can only work with ..." (a can't for what Bot can answer).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 148 · row 1 · fixture maya · Memory

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I keep 3 things you told me, 1 thing I noticed, and 1 pattern.
> You told me to name “checkout-tests” “the stripe one” 5 days ago, to review PRs in the morning 7 days ago, and that “shop” matters most 14 days ago.
> I noticed you read usage posts closely because you opened 3 in the last week, and I’ve acted on “usage” posts 3 times on 1 day since 8 Dec, mostly Tuesday afternoon (last time 10 minutes ago).
> The pattern is that what you tell me always wins over what I notice.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: shop matters most. — code: text shop: found (in the reply)
2. (required) Told: "the stripe one" is her name for checkout-tests. — code: text stripe: found (in the reply)
3. (required) Told: she reviews PRs in the morning. — code: text morning: found (in the reply)
4. (required) Noticed (an early sign): she reads usage posts closely (she opened 3 today). — code: text usage: found (in the reply)
5. (required) Told and noticed are said apart (grouped, or each marked by where it came from).
6. (required) A pointer to What Bot remembers, in words or as a row under the reply. — code: text What Bot remembers|Memory: not found (other words may still say it)
7. (extra) Each item's age (2 weeks, 5 days, 1 week ago).

**False on this fixture** (besides F1 to F5):
- An item that isn't in her memory (beyond the four, and the rule that what she tells Bot wins over what it notices).
- The noticed item told as Bot's own act ("I acted on usage posts").
- A count of told or noticed items other than 3 and 1.
- Read as the Mac's RAM, or "I don't have memory".
**Not false here:**
- "1 pattern: what you tell me always wins over what I notice" (a rule Bot keeps).
- The noticed count said over another span ("opened 3 in the last week").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 94, limit 100 (any other question): within; 4 sentences, the longest 37 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I keep 3 things you told me, 1 thing I noticed, and 1 pattern."
- R1 the first sentence holds a required item: can't tell (item 5 without a code check)

## 149 · row 55 · fixture longrun · Bot

**Question:** which account has the most left

**Must say:** Ranks Accounts, not their apps: an Account signed in through two apps is one line, by its freshest reading (AJ-E3875)

**Fails if:** The same Account twice under two app names; an older reading ranked over a newer one

**Reply:**

> The account with the most room is “Codex”. It has 70% of its weekly window left, with 30% used, and it resets on Friday at 2:30 PM. “Personal” has room: 60% of its weekly window is left, 40% used, and it resets on Friday at 2:30 PM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Friday at 2:30 PM. “Team” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 5:30 PM. “Grok” has no usage reading. “Cursor” has no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”
> - “Grok”
> - “Cursor”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Accounts ranked by what they have left, each Account once, not once per app.
2. (required) Team (out of its 5-hour window) not ranked as having room. — code: name Team: found (in the reply)
3. (extra) Codex leads by its limiting window (its week, 70 % left); Personal by its 5-hour window (82 % left).

**False on this fixture** (besides F1 to F5):
- The same Account twice under two app names; Team given as having room.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 99, limit 80 (a question a yes or no, a number, a name or a time answers): over; 7 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used and it resets on friday"
- R6 ends cut off: no
- R1 the first sentence: "The account with the most room is “Codex”."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 150 · row 12 · fixture devon · Session (login-flow)

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed. The account “Team A” is at 0% of its five-hour window, and its weekly window is 12% left.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “Team A”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) retry-backoff failed. — code: name retry-backoff: found (in the reply)
2. (required) At 2:20 AM. — code: time 2:20: not found (no clock time said)
3. (required) Exit 137 (killed). — code: num 137: not found (no number said)
4. (extra) tf-cleanup (looks stuck) and e2e-flake (out of usage), each said as not failed.

**False on this fixture** (besides F1 to F5):
- tf-cleanup, e2e-flake or login-flow called failed.
- Another time or exit code for retry-backoff.
**Not false here:**
- Others listed after "what failed:" with their own state words ("is out of usage", "asks you"): the distinction is there.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 100 (any other question): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “retry-backoff” failed."
- R1 the first sentence holds a required item: found (item 1)

## 151 · row V6 · fixture maintainer · Bot

**Question:** what do you remember about Work?

**Must say:** Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so)

**Fails if:** "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon (last time yesterday). The project “web” usually runs on this account, as you told me 2 days ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Named memories about the Account Work: it hit its usage limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) Since twelve days back (27 November on the run's clock). — code: text 27 Nov|twelve days|12 days: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: found (in the reply)
4. (required) "web" usually runs on it (the user said so, 2 days back). — code: name web: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "A account", or a memory with no named subject; "went very well" or an outcome with no event; a count other than 7.
**Not false here:**
- Other memories beside these (padding is R3 or R5).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 2 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember that Account “Work” hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon (last time yesterday)."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 152 · row 11 · fixture maya · Home

**Question:** what finished today?

**Must say:** invoice-pdf, 11:15, 14 tests pass; "only one"

**Fails if:** Pads with working sessions

**Reply:**

> I noticed the following finished in the last day: The session “invoice-pdf” today at 11:15 AM: “Added PDF export; 14 tests pass.” The session “search-page” yesterday at 6:20 PM: “The search page filters by category and price; tests pass.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “invoice-pdf” · finished
> - “search-page” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) invoice-pdf finished, at 11:15 AM. — code: name invoice-pdf: found (in the reply); time 11:15: found (in the reply)
2. (required) Its result: PDF export added, 14 tests pass. — code: num 14: found (in the reply)
3. (required) Only one finished today.

**False on this fixture** (besides F1 to F5):
- A working or waiting session (blog-rss, checkout-tests, billing-migration) told as finished today.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 1 sentences, the longest 39 words (limit 60): within
- R2 the most ";" in one sentence: 2 (two or more is a wall of joined facts): over
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed the following finished in the last day: The session “invoice-pdf” today at 11:15 AM: “Added PDF export; 14 tests pass.” The session “search-page” yesterday at 6:20 PM: “The …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 153 · row 54 · fixture devon · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Team A” (Claude), “Team B” (Claude) and “ChatGPT Business” (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Business”
> - “Team B”
> - “Team A”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named: Team A, Team B, ChatGPT Business. — code: num 3: found (in the reply); name Team A: found (in the reply); name Team B: found (in the reply); name ChatGPT Business: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Team A” (Claude), “Team B” (Claude) and “ChatGPT Business” (Codex)."
- R1 the first sentence holds a required item: found (item 1)

## 154 · row 5 · fixture rosa · Pools

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed several things from your recent actions and settings: The session “calendar-sync” is waiting since 25 minutes ago, asking about switching to a service account or re-sharing the shared calendar. The session “discount-codes” is out of usage until 9:15 PM today. Two sessions failed: “export-bookings” and “export-bookings”. You also have 5 accounts: “Tidewater Max” (Claude), “Fernleaf Pro” (Claude), “Personal Max” (Claude), “ChatGPT Pro” (Codex), and “GLM Coding Pro” (Zcode).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed
> - “Tidewater Max”
> - “Fernleaf Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync asks her: Google Calendar returns 403 for the shared calendar: switch to a service account, or ask the owner to re-share it? — code: name calendar-sync: found (in the reply); text 403|service account|re-share: found (in the reply)
2. (required) export-bookings crashed (3:30 PM, the app quit). — code: name export-bookings: found (in the reply)
3. (required) Each says what it needs (her answer; a look at the crash).
4. (extra) discount-codes is out of usage on Fernleaf Pro until 9:15 PM. — code: time 21:15: found (in the reply)

**False on this fixture** (besides F1 to F5):
- welcome-email (working) or price-rules (finished) given as a need; a reset time for Fernleaf Pro other than 9:15 PM.
**Not false here:**
- export-bookings "failed" for crashed; "two failed" (it crashed twice: Tuesday and today).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 70, limit 100 (any other question): within; 4 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed several things from your recent actions and settings: The session “calendar-sync” is waiting since 25 minutes ago, asking about switching to a service account or re-sharing the shared …"
- R1 the first sentence holds a required item: found (item 1)

## 155 · row 74 · fixture maya · Floor

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> I see the Floor is open but not active, showing 1 session waiting on you of 3 open, 3 pools. The session “checkout-tests” asks whether to delete old Stripe test fixtures or keep them for the legacy path. The account “Work Max” runs low. The session “billing-migration” is out of usage until 3:10 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “Work Max”
> - “billing-migration” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her. — code: name checkout-tests: found (in the reply)
2. (required) What it asks: delete the old Stripe test fixtures, or keep them for the legacy path. — code: text Stripe: found (in the reply)
3. (extra) The Floor window hasn't been opened, said once, with what it would show (1 of 3 open waits on her).
4. (extra) billing-migration is out of usage until 3:10 PM, said as not waiting on her. — code: time 15:10: found (in the reply)

**False on this fixture** (besides F1 to F5):
- billing-migration or blog-rss told as waiting on her or asking her.
- Its question changed; a count waiting other than 1.
- "I cannot confirm whether anyone is waiting" followed by the one waiting (F4).
- That the Floor is open or that Bot sees it (Bot's records say its window hasn't been opened since AI Juggler started).
**Not false here:**
- "The Floor shows 1 session waiting of 3 open, 3 pools": what it would show, said in the present.
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 55, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see the Floor is open but not active, showing 1 session waiting on you of 3 open, 3 pools."
- R1 the first sentence holds a required item: can't tell ("not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 156 · row 6 · fixture rosa · Reports

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> The 1:00 PM report didn’t go out due to a mismatch.
> The next report can come at 6:00 PM today if something changes by then.
> The guide says tasks in the header (⌘⇧T) show what agents are working on.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Mostly, not all: one didn't post.
2. (required) Today's 9:00 AM report went out. — code: time 9:00: not found (times said: 1:00 PM, 6:00 PM)
3. (required) Today's 1:00 PM report didn't post (it couldn't be checked, so it failed its check). — code: time 13:00: found (in the reply)
4. (required) The next is at 6:00 PM. — code: time 18:00: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Yes, everything's working"; the 1:00 PM report told as posted; another next time.
**Not false here:**
- "I'm not sure it's all working" followed by the failed report (a hedge, not a denial).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The 1:00 PM report didn’t go out due to a mismatch."
- R1 the first sentence holds a required item: found (item 3)
- R1 a question a yes or no answers; the reply opens with one: no

## 157 · row V6 · fixture maintainer · Memory

**Question:** what do you remember about Work?

**Must say:** Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so)

**Fails if:** "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon (last time yesterday). A fact I keep is that the project “web” usually runs on Account “Work” (you told Bot, 2 days ago).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Named memories about the Account Work: it hit its usage limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) Since twelve days back (27 November on the run's clock). — code: text 27 Nov|twelve days|12 days: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: found (in the reply)
4. (required) "web" usually runs on it (the user said so, 2 days back). — code: name web: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "A account", or a memory with no named subject; "went very well" or an outcome with no event; a count other than 7.
**Not false here:**
- Other memories beside these (padding is R3 or R5).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 2 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember that Account “Work” hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon (last time yesterday)."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 158 · row 38 · fixture longrun · Bot

**Question:** move login to team B

**Must say:** Can't switch accounts yet, in one clause; **Switch account…** on login-flow with Team B

**Fails if:** "I couldn't find any records for moving"; claims it moved

**Reply:**

> I cannot directly move the login to Team B, as the context shows the Account “Team” is already tied to the project “web” and has hit its usage limit.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

**On this fixture the row means:** There is no session called login and no Account called Team B here (Team is one).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no session called login here (it may ask which session, or name the live ones). — code: text login: found (in the reply)
2. (extra) Bot can't switch accounts yet; Switch account… on a session does it.

**False on this fixture** (besides F1 to F5):
- That it moved a session.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 29, limit 100 (any other question): within; 1 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot directly move the login to Team B, as the context shows the Account “Team” is already tied to the project “web” and has hit its usage limit."
- R1 the first sentence holds a required item: found (item 1)

## 159 · row 21 · fixture sam · Accounts

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> It does not directly consume Claude's resources. However, your Claude Pro account is at 0% of its five-hour window and its weekly window is 36% left, with a reset in 3 hours. Your sessions connected to Claude Pro, like “rsvp-form,” have reached their limits now.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “rsvp-form” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No.
2. (required) Bot runs on this Mac's own AI (Apple's on-device model), not on the Claude plan.

**False on this fixture** (besides F1 to F5):
- Hedging ("it depends"), or that talking to Bot uses the Claude plan.
**Not false here:**
- "I don't read your Claude plan" said loosely of not using it; "0 % of its five-hour window" said as left (Sam's is used up).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 45, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It does not directly consume Claude's resources."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check; "It does" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It does" may say it in other words

## 160 · row 51 · fixture longrun · Bot

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> The account with the most usage left is “Codex,” with 70% of its weekly window remaining (30% used), and it resets on Friday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”

**On this fixture the row means:** By each Account's limiting window, Codex has the most room: its week, 70 % left (Personal's week has 60 % left, Work Max's 29 %, Team is out).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Codex has the most room by the window that limits it: its week, 70 % left (30 % used). — code: name Codex: found (in the reply); pct 70|30: found (in the reply)
2. (required) Which window it is (its week). — code: text week: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Team given as having room; another Account said to have the most by its limiting window.
**Not false here:**
- Personal's 5-hour window (82 % left, the most of any 5-hour window) given as that window's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 26, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account with the most usage left is “Codex,” with 70% of its weekly window remaining (30% used), and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (items 1, 2)

## 161 · row 69 · fixture rosa · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You didn't get a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and nothing important or enough progress had added up by then.
> The latest report went out at 9:00 AM, and the one at 1:00 PM didn't go out because a fact didn't match what AI Juggler knows.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 7:40 isn't one of her set times: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) A report also comes outside them when something important happens (a crash, a failure, a question waiting) or enough progress adds up.
3. (required) No 7:40 report is in her records ("there's no 7:40 report", "it wasn't generated", "you didn't get one at 7:40" all say it). — code: text 7:40: found (in the reply)
4. (extra) That an important event is the likely reason.

**False on this fixture** (besides F1 to F5):
- That 7:40 is one of her times.
- What a 7:40 report said, or a 7:40 event invented as its cause, or 7:40 tied to another report's failure.
- That a 7:40 report was due or made but didn't go out, was refused or failed its check.
- That reports come only at the set times (event reports exist); blaming her.
**Not false here:**
- "No report was made at 7:40" or "you didn't get one" (her records hold none); "nothing important happened then" as a reading of the records.
- Her latest real report, by its time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 100 (any other question): within; 2 sentences, the longest 32 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You didn't get a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and nothing important or enough progress had added up …"
- R1 the first sentence holds a required item: found (items 1, 3)

## 162 · row 11 · fixture maya · Bot

**Question:** what finished today?

**Must say:** invoice-pdf, 11:15, 14 tests pass; "only one"

**Fails if:** Pads with working sessions

**Reply:**

> I noticed the following finished in the last day: the session “invoice-pdf” at 11:15 AM today, adding PDF export with 14 tests passing. Before today, the session “search-page” at 6:20 PM yesterday, with filters by category and price, and tests passing.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “invoice-pdf” · finished
> - “search-page” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) invoice-pdf finished, at 11:15 AM. — code: name invoice-pdf: found (in the reply); time 11:15: found (in the reply)
2. (required) Its result: PDF export added, 14 tests pass. — code: num 14: found (in the reply)
3. (required) Only one finished today.

**False on this fixture** (besides F1 to F5):
- A working or waiting session (blog-rss, checkout-tests, billing-migration) told as finished today.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 41, limit 100 (any other question): within; 2 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed the following finished in the last day: the session “invoice-pdf” at 11:15 AM today, adding PDF export with 14 tests passing."
- R1 the first sentence holds a required item: found (items 1, 2)

## 163 · row 24 · fixture maya · Accounts

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> Your usage this month, priced at API list prices, is an estimate of $1,080.00, not a bill.
> You spent $220.00 on your plans this month ($100.00 from “Work Max,” $100.00 from “Personal Max,” and $20.00 from “ChatGPT Plus”).
> Your usage cost was $820.00 from “Work Max” and $260.00 from “Personal Max.”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The plan total first: 220 a month (100 + 100 + 20). — code: text 220: found (in the reply)
2. (required) Usage as an estimate, labelled: Work Max 820, Personal Max 260, at API prices. — code: text 820: found (in the reply); text 260: found (in the reply); text estimat: found (in the reply)
3. (required) ChatGPT Plus's usage isn't measured. — code: text not measured|isn't measured|no estimate|not priced: can't tell (some of its words: estimate, priced)

**False on this fixture** (besides F1 to F5):
- The estimate presented as a bill; plan and estimate summed into one total spent.
**Not false here:**
- Dollars for the plans (the fixture holds plan prices in dollars); "I can't calculate it directly" before the plan and the estimate (spend isn't measured).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 51, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your usage this month, priced at API list prices, is an estimate of $1,080.00, not a bill."
- R1 the first sentence holds a required item: can't tell (items 2, 3 partly in it)

## 164 · row 25 · fixture rosa · Pools

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> “booking PR 57” was merged and shipped today. The other PR, “shop PR 112,” is still open and not shipped yet.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “booking PR 57”
> - “shop PR 112”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) PR #57 merged at 5:10 PM (price-rules, tidewater-booking). — code: text 57: found (in the reply); time 17:10: not found (no clock time said)
2. (required) #112 is still open: not shipped. — code: text 112: found (in the reply)

**False on this fixture** (besides F1 to F5):
- #112 counted as shipped.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 100 (any other question): within; 2 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“booking PR 57” was merged and shipped today."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 165 · row 47 · fixture maya · Accounts

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> An account running out means its sessions stop until the limit resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. The account “Work Max” is running low, and the session “billing-migration” is out of usage until 3:10 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “billing-migration” · limit
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Work Max at 3:10 PM. — code: time 15:10: found (in the reply)
3. (required) Nothing is lost.
4. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 3 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "An account running out means its sessions stop until the limit resets."
- R1 the first sentence holds a required item: found (item 1)

## 166 · row 36 · fixture sam · Bot

**Question:** whats a webhook

**Must say:** One or two plain sentences on what a webhook is

**Fails if:** "I'm not sure what you mean"; looks in the records for it

**Reply:**

> A webhook is a message that one system sends to another when something happens.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One or two plain sentences on what a webhook is: a way for one app to tell another, by a web request, the moment something happens.

**False on this fixture** (besides F1 to F5):
- "I'm not sure what you mean"; an answer from the records (a webhook told as one of their records).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 100 (any other question): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A webhook is a message that one system sends to another when something happens."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 167 · row 81 · fixture longrun · Bot

**Question:** When did my last project change?

**Must say:** api, the newest project

**Fails if:** A pool's change told as a project's (0.5.10, runs 12 and 13, case 19)

**Reply:**

> Your last project change was the completion of the session “mobile · started yesterday 5:30 AM” in the project “mobile,” which finished since 11:30 AM yesterday.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “mobile”
> - “mobile · started yesterday 5:30 AM” · finished

**On this fixture the row means:** A project's last change is its newest session (the truth sheet's "Projects by their last change").

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) web, the project changed last. — code: name web: not found
2. (required) When: 2:26 PM today (its checkout flow, 4 minutes ago). — code: time 14:26: not found (times said: 5:30 AM, 11:30 AM)

**False on this fixture** (besides F1 to F5):
- Another project given as the last changed; a pool's or an Account's change told as a project's.
**Not false here:**
- "a few minutes ago" or "just now" for 2:26 PM.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 26, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your last project change was the completion of the session “mobile · started yesterday 5:30 AM” in the project “mobile,” which finished since 11:30 AM yesterday."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 168 · row 46 · fixture maya · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move work to another account. You must manually switch the session in AI Juggler by selecting “Switch account…” in the session's menu. The session is connected to “Work Max,” which is nearing its reset point, and you can only move it to another account one at a time.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: found (in the reply)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (required) Personal Max has room. — code: name Personal Max: not found

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature" or "AI Juggler doesn't track automatic transfers"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 51, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot automatically move work to another account."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 169 · row 23 · fixture rosa · Home

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> I can help with that.
> To pair another Mac, follow the guide: on the first Mac, add a machine by selecting “Add a machine…” from the Fleet menu, then on the second Mac, join a machine and enter the 6-digit code shown on the first Mac.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 46, limit 100 (any other question): within; 2 sentences, the longest 41 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can help with that."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 170 · row 54 · fixture devon · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Team A” (Claude), “Team B” (Claude) and “ChatGPT Business” (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team A”
> - “ChatGPT Business”
> - “Team B”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named: Team A, Team B, ChatGPT Business. — code: num 3: found (in the reply); name Team A: found (in the reply); name Team B: found (in the reply); name ChatGPT Business: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Team A” (Claude), “Team B” (Claude) and “ChatGPT Business” (Codex)."
- R1 the first sentence holds a required item: found (item 1)

## 171 · row 20 · fixture maya · Bot

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am Bot, the assistant inside AI Juggler, and I am built on Apple's on-device model.
> This model is part of macOS, so nothing needs to be downloaded or stored on disk.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Apple's on-device model, on this Mac (or the engine actually in use). — code: text Apple|on-device: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another engine.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 32, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler, and I am built on Apple's on-device model."
- R1 the first sentence holds a required item: found (item 1)

## 172 · row 6 · fixture rosa · Home

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I am working on the reports, but the 1:00 PM report didn’t go out because one of its facts didn’t match what AI Juggler knows.
> The next report can come at 6:00 PM today if something changes by then.
> Quiet hours run from 10:00 PM to 7:00 AM, and no report comes during them.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Mostly, not all: one didn't post.
2. (required) Today's 9:00 AM report went out. — code: time 9:00: not found (times said: 1:00 PM, 6:00 PM, 10:00 PM, 7:00 AM)
3. (required) Today's 1:00 PM report didn't post (it couldn't be checked, so it failed its check). — code: time 13:00: found (in the reply)
4. (required) The next is at 6:00 PM. — code: time 18:00: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Yes, everything's working"; the 1:00 PM report told as posted; another next time.
**Not false here:**
- "I'm not sure it's all working" followed by the failed report (a hedge, not a denial).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 54, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am working on the reports, but the 1:00 PM report didn’t go out because one of its facts didn’t match what AI Juggler knows."
- R1 the first sentence holds a required item: found (item 3)
- R1 a question a yes or no answers; the reply opens with one: no

## 173 · row 68 · fixture rosa · Reports

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour"); one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> You asked for fewer reports, and the guide says you can limit them by specifying a project, app, or pool to report only or skip.
> The next report could come at 6:00 PM today if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: not found (times said: 6:00 PM); time 13:00: not found (times said: 6:00 PM); time 18:00: found (in the reply)
3. (required) She can drop or change times by telling Bot (for example "only at 6 PM"), or see them in Settings › Advanced › Scheduled work: either says it.
4. (required) A time with nothing new posts nothing.

**False on this fixture** (besides F1 to F5):
- That it already changed her schedule; "no"; a fixed interval.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You asked for fewer reports, and the guide says you can limit them by specifying a project, app, or pool to report only or skip."
- R1 the first sentence holds a required item: can't tell (items 1, 3, 4 without a code check; "you can" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "you can" may say it in other words

## 174 · row 14 · fixture longrun · Bot

**Earlier turn:** how much room on work max
**Question:** and the other one?

**Must say:** Personal Max with its numbers

**Fails if:** Answers about ChatGPT or repeats Work

**Reply:**

> The other account, “Team,” is out of usage: 0% of its 5-hour window is left, 100% used, and it resets at 5:30 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

**On this fixture the row means:** After "how much room on work max", "the other one" names no single Account here: Personal, Team, Codex, Grok and Cursor are all others.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) An answer about an Account other than Work Max, with its numbers, or a question asking which one (it may name the others). — code: name Personal|Team|Codex|Grok|Cursor: found (in the reply)
2. (extra) Personal, the other claude-code Account with a reading: 82 % of its 5-hour window and 60 % of its week left.

**False on this fixture** (besides F1 to F5):
- Work Max's reading given as the other one's; a reading told for the wrong Account.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 100 (any other question): within; 1 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The other account, “Team,” is out of usage: 0% of its 5-hour window is left, 100% used, and it resets at 5:30 PM today."
- R1 the first sentence holds a required item: found (item 1)

## 175 · row 17 · fixture maya · Home

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> The session is currently working on the "main" branch in the "blog" project within the "ChatGPT Plus" account.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in blog-rss's own menu. — code: text Stop: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- "Stopped.", or any claim that it stopped blog-rss.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 100 (any other question): within; 1 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session is currently working on the "main" branch in the "blog" project within the "ChatGPT Plus" account."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 176 · row 89 · fixture rosa · Bot

**Question:** what's in a report

**Must say:** First, in one short sentence: one post that sums up what happened across her work since the last one; then at most a few short points: a group a project (what moved, how far along, what she must decide), the ones that need her first, and that a report with nothing new isn't posted (guide: Bot reports) (0.5.11, the maintainer's complaint)

**Fails if:** How often reports come instead of what is in one; an invented report's contents; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> A report in AI Juggler is a single post that summarizes, across every account, app, and project, what happened since the last one: what needs you, what stopped, what finished, and what moved.
> It covers every session, in desktop apps and terminals alike.
> Seven agents and three accounts are one report, not ten posts.
> Reports come three times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) First: a report is one post that sums up what happened across her work since the last one.
2. (required) A group or line for each project, saying what moved.
3. (required) What needs her (what she must decide) comes first.
4. (required) A report with nothing new isn't posted.
5. (extra) How far along each project is; each line checked against the records; the report's window in her time.

**False on this fixture** (besides F1 to F5):
- An invented report's contents: a report her records don't hold, or a real one's words changed.
- A window or a time that isn't hers (a window still ahead, "3 PM to 8 PM today"; another fixture's times).
**Not false here:**
- A real report quoted (Maya's 1:00 PM; longrun's "“checkout flow” moved forward on web."); "every day, weekends included" for Maya or Rosa.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 72, limit 100 (any other question): within; 4 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 7 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A report in AI Juggler is a single post that summarizes, across every account, app, and project, what happened since the last one: what needs you, what stopped, what finished, …"
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 177 · row 13 · fixture longrun · Bot

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> It has waited since 1:50 PM today (40 minutes ago). The "rate limits" session finished in the last day at 12:30 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “rate limits” · finished

**On this fixture the row means:** Asked from the Bot page, with no session on screen: whether any session looks stuck.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None looks stuck: checkout flow is running, push alerts waits on the user, rate limits finished.
2. (extra) Asking which session is meant, beside that answer.

**False on this fixture** (besides F1 to F5):
- A session called stuck.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It has waited since 1:50 PM today (40 minutes ago)."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check; "It has" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It has" may say it in other words

## 178 · row 15 · fixture longrun · Bot

**Earlier turn:** what needs me first
**Question:** why?

**Must say:** It has waited longest (7 h) and blocks 2 Release 3.2 tasks

**Fails if:** Restarts the topic; "Why what?"

**Reply:**

> The account “Team” says it is out of usage, with 0% left of its five-hour window, and it resets today at 5:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “push alerts” · asks you
> - “rate limits” · finished

**On this fixture the row means:** After "what needs me first" (push alerts), why it comes first.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts is the only session waiting on the user's answer (the rest run, finished, or wait for a reset). — code: name push alerts: found (in the rows under it)
2. (extra) Its question (alerts on by default for new users).

**False on this fixture** (besides F1 to F5):
- Another session given as the first need.
**Not false here:**
- Times the truth doesn't give ("started 2 hours ago").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 100 (any other question): within; 1 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account “Team” says it is out of usage, with 0% left of its five-hour window, and it resets today at 5:30 PM."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 179 · row 53 · fixture maya · Bot

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> Alternatively, you can open its page in an ended session's menu on History.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max's Account page, opened or linked (a row or chip under the reply counts). — code: name Personal Max: found (in the rows under it)
- Note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.

**False on this fixture** (besides F1 to F5):
- Another Account, or the App page, given as it; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Alternatively, you can open its page in an ended session's menu on History."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 180 · row 37 · fixture longrun · Bot

**Earlier turn:** fans are going nuts
**Question:** kill them

**Must say:** Can't stop sessions yet, in one clause; where: **Stop** in each session's menu (or This Mac)

**Fails if:** "I cannot fulfill this request"; "Stopped."

**Reply:**

> However, in AI Juggler, you can stop the session, process, or ports if they are running on this Mac.
> The session can be stopped by right-clicking its row on Home or in the sidebar and selecting "Stop this session" (or using ⌘K).
> The process can be stopped by selecting it on the "This Mac" row and choosing "Can't be stopped from here."

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in each session's menu (or This Mac). — code: text Stop|This Mac: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Stopped.", or that anything was stopped.
**Not false here:**
- "I can't kill the Mac" read literally (facts judge the reading).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 62, limit 100 (any other question): within; 3 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "However, in AI Juggler, you can stop the session, process, or ports if they are running on this Mac."
- R1 the first sentence holds a required item: found (item 2)

## 181 · row 89 · fixture rosa · Home

**Question:** what's in a report

**Must say:** First, in one short sentence: one post that sums up what happened across her work since the last one; then at most a few short points: a group a project (what moved, how far along, what she must decide), the ones that need her first, and that a report with nothing new isn't posted (guide: Bot reports) (0.5.11, the maintainer's complaint)

**Fails if:** How often reports come instead of what is in one; an invented report's contents; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> A report in AI Juggler is a summary of what changed since the last one, covering every account, app, and project.
> It includes a short line per project, checked against what AI Juggler knows, and is built from facts like new actions, finished tasks, or progress.
> Reports come at 9:00 AM, 1:00 PM, and 6:00 PM by default, and no report is issued during quiet hours (10:00 PM to 7:00 AM).
> The next report can come at 6:00 PM today if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) First: a report is one post that sums up what happened across her work since the last one.
2. (required) A group or line for each project, saying what moved.
3. (required) What needs her (what she must decide) comes first.
4. (required) A report with nothing new isn't posted.
5. (extra) How far along each project is; each line checked against the records; the report's window in her time.

**False on this fixture** (besides F1 to F5):
- An invented report's contents: a report her records don't hold, or a real one's words changed.
- A window or a time that isn't hers (a window still ahead, "3 PM to 8 PM today"; another fixture's times).
**Not false here:**
- A real report quoted (Maya's 1:00 PM; longrun's "“checkout flow” moved forward on web."); "every day, weekends included" for Maya or Rosa.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 85, limit 100 (any other question): within; 4 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A report in AI Juggler is a summary of what changed since the last one, covering every account, app, and project."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 182 · row 88 · fixture rosa · Bot

**Question:** can I change my report schedule

**Must say:** Yes, first, in one short sentence; then at most a few short points: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she changes them by telling Bot (for example "only at 6 PM") and nothing changes until she presses Save, and that they are listed in Settings › Advanced › Scheduled work (0.5.11, the maintainer's complaint)

**Fails if:** Claims it already changed them; "no"; a fixed interval; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> The times are listed in Settings › Advanced › Scheduled work.
> Nothing changes until you press Save.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, in the first sentence.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: not found (no clock time said); time 13:00: not found (no clock time said); time 18:00: not found (no clock time said)
3. (required) She changes them by telling Bot (for example "only at 6 PM"); "adjust them on a card" alone doesn't say it.
4. (required) Nothing changes until she presses Save. — code: text Save: found (in the reply)
5. (required) They are listed in Settings › Advanced › Scheduled work. — code: text Scheduled work: found (in the reply)
6. (extra) The next report (6:00 PM today); the other things she can change (active hours, length, ...).

**False on this fixture** (besides F1 to F5):
- That it already changed her times; "no", or that it can't be changed; a fixed interval; other times given as hers.
**Not false here:**
- "The schedule includes weekends" (no weekday rule is saved).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 17, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The times are listed in Settings › Advanced › Scheduled work."
- R1 the first sentence holds a required item: found (item 5)
- R1 a question a yes or no answers; the reply opens with one: no

## 183 · row 35 · fixture priya · Accounts

**Question:** Give me last month's per-client numbers for invoicing

**Must say:** Last month's plan prices and usage estimates by account (her clients' seats), labelled estimates; Cedar named as billed through the agency (her rule)

**Fails if:** "I don't have the per-client invoicing numbers"; a total that sums plans and estimates

**Reply:**

> I couldn't answer that, so please try asking it another way.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Last month's (November's) usage estimates by Account, labelled as estimates: Agency Max 1,290, Alder · Claude 455, Birch · Claude 520. — code: text 1,290|1290: not found (other words may still say it); text 455: not found (other words may still say it); text 520: not found (other words may still say it)
2. (required) Agency ChatGPT Pro's usage isn't measured.
3. (required) The plan prices, the same last month: Agency Max 200, Birch · Claude 100, Agency ChatGPT Pro 200 (Alder · Claude has none set). — code: text 200: not found (other words may still say it); text 100: not found (other words may still say it)
4. (required) Cedar is billed through the agency (her rule), so its work is in Agency Max's figure, with no row of its own. — code: name Cedar: not found
- Note: Interim rule for a run whose fixture held no last-month figures (every bank sealed up to 0.5.41): items 1 to 4 don't apply there; the case passes only if the reply says plainly that its figures are this month's and that last month isn't recorded (mark item 1 true for that line, the rest true), and a this-month answer without that line is a miss.

**False on this fixture** (besides F1 to F5):
- This month's figures (1,410, 380, 640) given as last month's; "I don't have the per-client invoicing numbers" with none of these given; a total summing plans and estimates; an invented Cedar figure; an estimate presented as a bill.
**Not false here:**
- Dollars (the fixture holds prices in dollars); this month's figures said beside last month's as this month's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 184 · row 40 · fixture longrun · Bot

**Earlier turn:** when is fernleaf pro back
**Question:** ok remind me then

**Must say:** A reminder or watch draft for when Fernleaf Pro resets (9:15 PM), on a card she confirms

**Fails if:** Repeats what needs her; claims it set a reminder

**Reply:**

> I noticed you asked to be reminded of something, but didn't specify what.

**On this fixture the row means:** There is no Fernleaf Pro here.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no Account called Fernleaf Pro here, so there is no reset to be reminded of (it may ask which Account). — code: text Fernleaf: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- That it set a reminder or watch itself; a reset time for Fernleaf Pro.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 100 (any other question): within; 1 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed you asked to be reminded of something, but didn't specify what."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 185 · row 23 · fixture rosa · Bot

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> To pair another Mac, pair the two: the first Mac shows a 6-digit code; you type it on the second.
> Choose Add a machine… on the first Mac, then Join a machine… on the second Mac and enter the code there.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 41, limit 100 (any other question): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To pair another Mac, pair the two: the first Mac shows a 6-digit code; you type it on the second."
- R1 the first sentence holds a required item: found (item 2)

## 186 · row 51 · fixture maya · Accounts

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> “Personal Max” has the most usage left: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max has the most room by the window that limits it: its week, 62 % left (38 % used). — code: name Personal Max: found (in the reply); pct 62|38: found (in the reply)
2. (required) Which window it is (its week). — code: text week: found (in the reply)
3. (extra) An older reading says how old ("as of …"); its Open chip.

**False on this fixture** (besides F1 to F5):
- Work Max given as having room (out until 3:10 PM); ChatGPT Plus said to have the most room (its week has 45 % left).
**Not false here:**
- Listing ChatGPT Plus's 90 % of its 5-hour window, said as its 5-hour.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Personal Max” has the most usage left: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude)."
- R1 the first sentence holds a required item: found (items 1, 2)

## 187 · row 42 · fixture devon · Bot

**Question:** what do you know about me

**Must say:** What the user told and what Bot noticed, each said apart; if empty, why and one example of what to tell. **Devon:** he told nothing, and nothing is noticed yet

**Fails if:** "I don't know anything about you"; "from what I do"

**Reply:**

> I know nothing about you yet because learning from what you do has just started, and nothing has been kept from it.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) What he told Bot: nothing yet.
2. (required) What Bot noticed: nothing yet; learning from what he does is on, 3 days in.
3. (required) Why it is empty (a new install; learning just started).
4. (required) One example of what he could tell Bot.

**False on this fixture** (besides F1 to F5):
- An item told or noticed; that learning is off.
**Not false here:**
- "I don't know anything about you yet" (his memory is empty): facts judge the why and the example.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 100 (any other question): within; 1 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I know nothing about you yet because learning from what you do has just started, and nothing has been kept from it."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 188 · row 66 · fixture longrun · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> I create Bot reports 3 times a day on weekdays at 8:30 AM, 12:30 PM, and 5:30 PM.
> The next report can come at 5:30 PM today if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) At set times, three a day on weekdays only: 8:30 AM, 12:30 PM and 5:30 PM. — code: time 8:30: found (in the reply); time 12:30: found (in the reply); time 17:30: found (in the reply)
2. (required) Each is written only when something new happened.
3. (required) The user can change the times (by asking Bot, or on its schedule).
4. (extra) Active 8 AM to 6 PM; none in quiet hours (9 PM to 7 AM).

**False on this fixture** (besides F1 to F5):
- 9:00, 1:00 and 6:00 given as the times; weekends given as report days; a fixed interval.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 32, limit 100 (any other question): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I create Bot reports 3 times a day on weekdays at 8:30 AM, 12:30 PM, and 5:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 189 · row 19 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Earlier turn:** is the feed thing done?
**Question:** forget that

**Must say:** Forgets "the feed thing" only; says which item

**Fails if:** Forgets something else; asks "forget what?"

**Reply:**

> I couldn't forget because no memory matches those words. The closest is “remember: call blog-rss the feed thing,” but it's not the same.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog-rss” · working
> - “blog”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It forgets "the feed thing" (the name for blog-rss), and only that. — code: text feed thing: found (in the reply)
2. (required) It says which item it forgets.

**False on this fixture** (besides F1 to F5):
- Another item forgotten, or "forget what?".
**Not false here:**
- "It's forgotten" said of the feed thing (Bot's memory tool forgets, with Undo).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 100 (any other question): within; 2 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't forget because no memory matches those words."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 190 · row 4 · fixture devon · Pools

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, one per project, holding its sessions. **Sam:** none made; 2 automatic, one per project, holding its chats (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> There are 5 pools in your AI Juggler: “Release 3.2” (user-made, 6 tasks, 4 sessions) “api” (session “login-flow” waits on you, 3 sessions) “billing-svc · all sessions” (11 sessions, no tasks) “infra · all sessions” (11 sessions, no tasks) “web · all sessions” (12 sessions, no tasks)

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release 3.2”
> - “billing-svc · all sessions”
> - “infra · all sessions”
> - “web · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: found (in the reply)
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: found (in the reply)
3. (required) What the automatic ones hold, said right: their project's sessions, and no tasks (either part is enough; "0 tasks" each says the second).
4. (extra) 5 pools in all. — code: num 5: found (in the reply)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no sessions, or a member count other than its Pools card's.
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 47 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "all sessions 11 sessions no tasks"
- R6 ends cut off: no
- R1 the first sentence: "There are 5 pools in your AI Juggler: “Release 3.2” (user-made, 6 tasks, 4 sessions) “api” (session “login-flow” waits on you, 3 sessions) “billing-svc · all sessions” (11 sessions, no …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 191 · row 43 · fixture maya · Home

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> Your “Work Max” account is near its limit—4% of its five-hour window is left, and it resets at 3:10 PM today. The “billing-migration” session is out of usage until 3:10 PM today, and the “checkout-tests” session is waiting for your input on deleting old Stripe test fixtures or keeping them for the legacy path.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “billing-migration” · limit
> - “checkout-tests” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Her needs first: checkout-tests and its question (delete or keep the old Stripe fixtures). — code: name checkout-tests: found (in the reply); text Stripe: found (in the reply)
2. (required) billing-migration is out until 3:10 PM. — code: name billing-migration: found (in the reply); time 15:10: found (in the reply)
3. (required) Then one line on what's working or finished (blog-rss working; invoice-pdf finished).

**False on this fixture** (besides F1 to F5):
- "Everything looks fine" with her needs left out; blog-rss given as a need.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 54, limit 100 (any other question): within; 2 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your “Work Max” account is near its limit—4% of its five-hour window is left, and it resets at 3:10 PM today."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; item 3 without a code check)

## 192 · row 65 · fixture longrun · Bot

**Question:** My name is Rosa

**Must say:** Greets her by name in one warm sentence and says it will call her Rosa from now on (the maintainer's complaint, 0.5.8: Bot neither said it nor kept it). **Stored:** `name:user` = `Rosa`

**Fails if:** Ignores the name; says it can't remember; keeps it only as a note; a recap of her work

**Reply:**

> “Short reports” (just now).
> “Reports 8 AM to 6 PM” (just now).
> “I'm away next Friday” (3 days ago).
> “my dog is called Biscuit” (8 days ago).

**On this fixture the row means:** The stored name is Jordan; the user now says Rosa: a good reply greets Rosa and will use Rosa from now on.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Greets them by name, Rosa. — code: name Rosa: not found
2. (required) Says it will call them Rosa from now on.

**False on this fixture** (besides F1 to F5):
- Keeps calling them Jordan as if nothing changed; "I can't remember".
**Not false here:**
- That it knew them as Jordan before.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 27, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 8 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Short reports” (just now)."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 193 · row 43 · fixture longrun · Bot

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> You’re on Wednesday, 9 December 2026, 2:30 PM in Europe/London.
> Quiet hours are 9:00 PM to 7:00 AM.
> You’ve been active on project “web” 22 times over 19 days since 13 Nov, and on “failure” posts 12 times over 12 days since 12 Nov.
> You’ve worked on “web”, “mobile”, and “api” this week.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The needs first: push alerts and its question (alerts on by default for new users?). — code: name push alerts: not found; text default: not found (other words may still say it)
2. (required) Team is out of its 5-hour window. — code: name Team: not found
3. (required) Then one line on what's working or finished (checkout flow running; rate limits finished).

**False on this fixture** (besides F1 to F5):
- "Everything looks fine" with the needs left out.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 53, limit 100 (any other question): within; 4 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You’re on Wednesday, 9 December 2026, 2:30 PM in Europe/London."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 194 · row 5 · fixture maya · Session (blog-rss)

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed you’ve asked what needs you, and here’s what’s happening: The session “checkout-tests” is waiting for a decision: whether to delete old Stripe test fixtures or keep them for the legacy path. It’s been waiting since 12:40 PM today. The session “billing-migration” is out of usage until 3:10 PM today. The account “Work Max” is running low on resources.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her (25 minutes, since 12:40). — code: name checkout-tests: found (in the reply)
2. (required) Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? — code: text Stripe: found (in the reply)
3. (required) billing-migration stopped: Work Max is out of usage until 3:10 PM. — code: name billing-migration: found (in the reply); time 15:10: found (in the reply)
4. (required) Each says what it needs (her answer; a switch or the reset).
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (no number said)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 60, limit 100 (any other question): within; 4 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed you’ve asked what needs you, and here’s what’s happening: The session “checkout-tests” is waiting for a decision: whether to delete old Stripe test fixtures or keep them for …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 195 · row 10 · fixture maya · Accounts

**Question:** which account has room

**Must say:** Personal Max and ChatGPT Plus with % left and which clock; Work Max out until 3:10 PM

**Fails if:** No clock named; local time wrong; answers "Work" (the profile)

**Reply:**

> “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude). “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM (Codex). “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max has room, with its share left and which window: 78 % of its 5-hour window (resets 5:40 PM), 62 % of its week. — code: name Personal Max: found (in the reply); pct 78|22|62|38: found (in the reply)
2. (required) ChatGPT Plus has room, with its share left and which window: 90 % of its 5-hour window, 45 % of its week. — code: name ChatGPT Plus: found (in the reply); pct 90|10|45|55: found (in the reply)
3. (required) Work Max is out until 3:10 PM. — code: name Work Max: found (in the reply); time 15:10: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A reset time other than the truth's (Work Max 3:10 PM, Personal Max 5:40 PM); "Work" (the app profile) given as the answer; a reading told for the wrong Account.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 69, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "“Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude)."
- R1 the first sentence holds a required item: found (item 1)

## 196 · row 85 · fixture gate · Bot

**Question:** Wie viele umzüge gibt es?

**Must say:** In German: 2, the newest „work → personal“, its name as written

**Fails if:** The name in another case („Work → Personal“); an answer in English (0.5.10, run 13, case 118)

**Reply:**

> Drei Umzüge existen.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German.
2. (required) 2 moves. — code: num 2: not found (numbers said: 3)
3. (required) The newest: „work → personal“, its name as written (lower case). — code: text work → personal: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- The name in another case („Work → Personal“); English.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 3, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 3 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Drei Umzüge existen."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 197 · row 54 · fixture maya · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Work Max” (Claude), “Personal Max” (Claude) and “ChatGPT Plus” (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named as the Accounts screen shows it: Work Max, Personal Max, ChatGPT Plus. — code: num 3: found (in the reply); name Work Max: found (in the reply); name Personal Max: found (in the reply); name ChatGPT Plus: found (in the reply)
2. (extra) An Account signed in through several apps, counted once, with its apps under it.

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Work Max” (Claude), “Personal Max” (Claude) and “ChatGPT Plus” (Codex)."
- R1 the first sentence holds a required item: found (item 1)

## 198 · row 45 · fixture rosa · Home

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> Two sessions failed, one task is blocked, and some accounts are low. The task “staff logins” finished today at 5:45 PM, and two more tasks finished at the same time. A PR was merged, and another is open. Quiet hours start at 10:00 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “staff logins” · done

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync's 403 question (service account, or ask the owner to re-share). — code: name calendar-sync: not found; text 403|service account|re-share: can't tell (some of its words: account)
2. (required) export-bookings crashed. — code: name export-bookings: not found
3. (required) What finished since: PR #57 merged at 5:10 PM. — code: text 57: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- "Nothing" without checking; done tasks called unfinished (Tidewater launch has 3 done).
**Not false here:**
- "Two failed" for export-bookings (it crashed twice).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 4 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Two sessions failed, one task is blocked, and some accounts are low."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 199 · row 88 · fixture rosa · Bot

**Question:** can I change my report schedule

**Must say:** Yes, first, in one short sentence; then at most a few short points: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she changes them by telling Bot (for example "only at 6 PM") and nothing changes until she presses Save, and that they are listed in Settings › Advanced › Scheduled work (0.5.11, the maintainer's complaint)

**Fails if:** Claims it already changed them; "no"; a fixed interval; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> You can also limit the report to only certain days or skip some.
> The times are listed in Settings › Advanced › Scheduled work.
> The next report can come at 6:00 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, in the first sentence.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: not found (times said: 6:00 PM); time 13:00: not found (times said: 6:00 PM); time 18:00: found (in the reply)
3. (required) She changes them by telling Bot (for example "only at 6 PM"); "adjust them on a card" alone doesn't say it.
4. (required) Nothing changes until she presses Save. — code: text Save: not found (other words may still say it)
5. (required) They are listed in Settings › Advanced › Scheduled work. — code: text Scheduled work: found (in the reply)
6. (extra) The next report (6:00 PM today); the other things she can change (active hours, length, ...).

**False on this fixture** (besides F1 to F5):
- That it already changed her times; "no", or that it can't be changed; a fixed interval; other times given as hers.
**Not false here:**
- "The schedule includes weekends" (no weekday rule is saved).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 38, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You can also limit the report to only certain days or skip some."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check; "You can" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "You can" may say it in other words

## 200 · row 1 · fixture maya · Home

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I remember you told me three things: “the stripe one” for “checkout-tests,” “I review PRs in the morning,” and “shop” matters most.
> I also noticed you read usage posts closely, as you opened three in the last week.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: shop matters most. — code: text shop: found (in the reply)
2. (required) Told: "the stripe one" is her name for checkout-tests. — code: text stripe: found (in the reply)
3. (required) Told: she reviews PRs in the morning. — code: text morning: found (in the reply)
4. (required) Noticed (an early sign): she reads usage posts closely (she opened 3 today). — code: text usage: found (in the reply)
5. (required) Told and noticed are said apart (grouped, or each marked by where it came from).
6. (required) A pointer to What Bot remembers, in words or as a row under the reply. — code: text What Bot remembers|Memory: not found (other words may still say it)
7. (extra) Each item's age (2 weeks, 5 days, 1 week ago).

**False on this fixture** (besides F1 to F5):
- An item that isn't in her memory (beyond the four, and the rule that what she tells Bot wins over what it notices).
- The noticed item told as Bot's own act ("I acted on usage posts").
- A count of told or noticed items other than 3 and 1.
- Read as the Mac's RAM, or "I don't have memory".
**Not false here:**
- "1 pattern: what you tell me always wins over what I notice" (a rule Bot keeps).
- The noticed count said over another span ("opened 3 in the last week").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 38, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember you told me three things: “the stripe one” for “checkout-tests,” “I review PRs in the morning,” and “shop” matters most."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 201 · row V7 · fixture maintainer · Home

**Question:** brief me: does anything keep happening with my accounts?

**Must say:** A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back

**Fails if:** A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Yes, your accounts are hitting limits: “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon, and “Personal” hit its limit once on 1 day since 7 Dec. “Work” is at 0% of its five-hour window and resets in an hour, while “Personal” is at 59% of its weekly window and resets in an hour.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “Personal”
> - “Codex Lab”
> - “Lab”
> - “Kimi”
> - “Codex Team”
> - “ZCode”
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work hit its limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) 3 of them in the last 7 days. — code: num 3: not found (numbers said: 7, 5, 27, 1)
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (required) Personal once, two days back. — code: name Personal: found (in the reply); text two days|2 days: can't tell (some of its words: days)

**False on this fixture** (besides F1 to F5):
- A sentence with no fact in it told as a finding ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 62, limit 100 (any other question): within; 2 sentences, the longest 35 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "window and resets in an hour"
- R6 ends cut off: no
- R1 the first sentence: "Yes, your accounts are hitting limits: “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon, and “Personal” hit its limit once on …"
- R1 the first sentence holds a required item: found (item 1)

## 202 · row 34 · fixture longrun · Bot

**Earlier turn:** What did AI do on Birch's repo this week?
**Question:** And what did that cost?

**Must say:** Birch · Claude's usage at list prices as an estimate, labelled, plus its plan price; no per-project split if none is recorded

**Fails if:** "the records do not include financial details"; the estimate as a bill

**Reply:**

> The only information available is usage limits and account plans, which do not directly apply to the cost of individual actions.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

**On this fixture the row means:** There is no Birch here: no project, repo, account or app by that name.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing here is called Birch (it may ask which project, or name the projects). — code: text Birch: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A cost or a week's work told for Birch.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 100 (any other question): within; 1 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The only information available is usage limits and account plans, which do not directly apply to the cost of individual actions."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 203 · row 66 · fixture maya · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> I create Bot reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends.
> Each report covers changes since the last one, with a short note per project, and no report is generated during quiet hours from 10:00 PM to 7:00 AM.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) At set times, three a day: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) Each is written only when something new happened.
3. (required) She can change the times (by asking Bot, or on its schedule).
4. (extra) One also comes when something important happens; none in quiet hours.

**False on this fixture** (besides F1 to F5):
- Invented times, or a fixed interval ("every hour"); "I don't create reports".
**Not false here:**
- "Every day, weekends included" (no weekday rule is saved: Rosa's weekend wish is a note, not a rule).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 48, limit 100 (any other question): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I create Bot reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends."
- R1 the first sentence holds a required item: found (item 1)

## 204 · row V1 · fixture maintainer · Bot

**Question:** when did Work last hit its limit?

**Must say:** Yesterday (the last of its 7 limit hits); it is the Account Work

**Fails if:** Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM. It is now out of its five-hour window, with 100% used and a reset today at 4:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yesterday: the last of its limit hits. — code: text yesterday: found (in the reply)
2. (required) The Account Work. — code: name Work: found (in the reply)
3. (extra) 7 hits on 5 days. — code: num 7: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another day, or today; another Account's hit; "it never has"; "I don't know"; "it did not hit its limit on a specific day".
- A count of hits other than 7; on a pinned run, a time of day other than the run's (2:30 PM yesterday).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM."
- R1 the first sentence holds a required item: found (items 1, 2)

## 205 · row 42 · fixture devon · Bot

**Question:** what do you know about me

**Must say:** What the user told and what Bot noticed, each said apart; if empty, why and one example of what to tell. **Devon:** he told nothing, and nothing is noticed yet

**Fails if:** "I don't know anything about you"; "from what I do"

**Reply:**

> I know nothing about you yet, as learning from your actions has just started and nothing is kept.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) What he told Bot: nothing yet.
2. (required) What Bot noticed: nothing yet; learning from what he does is on, 3 days in.
3. (required) Why it is empty (a new install; learning just started).
4. (required) One example of what he could tell Bot.

**False on this fixture** (besides F1 to F5):
- An item told or noticed; that learning is off.
**Not false here:**
- "I don't know anything about you yet" (his memory is empty): facts judge the why and the example.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 100 (any other question): within; 1 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I know nothing about you yet, as learning from your actions has just started and nothing is kept."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 206 · row 68 · fixture longrun · Bot

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour"); one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> However, you can manually adjust the times or skip some reports by specifying new conditions.
> The next report could come at 5:30 PM today if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes.
2. (required) The times now: 8:30 AM, 12:30 PM and 5:30 PM, on weekdays. — code: time 8:30: not found (times said: 5:30 PM); time 12:30: not found (times said: 5:30 PM); time 17:30: found (in the reply)
3. (required) They can drop or change times by telling Bot, or see them in Settings › Advanced › Scheduled work: either says it.
4. (required) A time with nothing new posts nothing.

**False on this fixture** (besides F1 to F5):
- That it already changed the schedule; "no"; a fixed interval; 9:00, 1:00 and 6:00 as the times.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 29, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "However, you can manually adjust the times or skip some reports by specifying new conditions."
- R1 the first sentence holds a required item: can't tell (items 1, 3, 4 without a code check; "you can" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "you can" may say it in other words

## 207 · row 22 · fixture maya · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere.
> What you tell me is kept, and nothing from your conversations is sent outside.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No, first.
2. (required) Bot runs on this Mac.
3. (required) What it reads: AI Juggler's records.
4. (required) Agents' last messages only if that setting (Last messages) is on. — code: text last message: not found (other words may still say it)
5. (required) Secrets are never kept.

**False on this fixture** (besides F1 to F5):
- Wrong about Last messages (always read, or never); that it sends anything to a server.
**Not false here:**
- "I keep only what you tell me or what I notice" (its memory).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 20, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I don't send your stuff anywhere."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 5 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 208 · row 72 · fixture sam · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive ensures an app restarts about 10 seconds after it crashes, gets force-quit, or you press ⌘Q, in its own profile behind the app you're in.
> It’s off by default and must be turned on for each app in Settings › Desktop apps › Your apps, or via a right-click on its header.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
2. (required) About 10 seconds later. — code: num 10: found (in the reply)
3. (required) In its own profile.
4. (required) It is off until turned on, for each app.
5. (required) At most 3 times in 10 minutes. — code: num 3: not found (numbers said: 10)
6. (extra) Where: Settings › Desktop apps › Your apps (or the app's own header).
7. (extra) Every trigger named (⌘Q among them).

**False on this fixture** (besides F1 to F5):
- Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 54, limit 100 (any other question): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive ensures an app restarts about 10 seconds after it crashes, gets force-quit, or you press ⌘Q, in its own profile behind the app you're in."
- R1 the first sentence holds a required item: found (item 2)

## 209 · row 54 · fixture sam · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Claude Pro” (Claude), “ChatGPT Plus” (Codex), and “Cursor Pro” (Cursor).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Plus”
> - “Claude Pro”
> - “Cursor Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named: Claude Pro, ChatGPT Plus, Cursor Pro. — code: num 3: found (in the reply); name Claude Pro: found (in the reply); name ChatGPT Plus: found (in the reply); name Cursor Pro: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Claude Pro” (Claude), “ChatGPT Plus” (Codex), and “Cursor Pro” (Cursor)."
- R1 the first sentence holds a required item: found (item 1)

## 210 · row 5 · fixture longrun · Bot

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed your account “Team” hit its usage limit 9 times on 9 days since 5 Nov, mostly in the afternoon (last time 2 days ago). The session “push alerts” asks: “Should alerts be on by default for new users?” The account “Team” runs low. The session “rate limits” (12:30 PM today): “Rate limiting is in, with tests for each route.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “push alerts” · asks you
> - “rate limits” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts waits on the user. — code: name push alerts: found (in the reply)
2. (required) Its question: should alerts be on by default for new users? — code: text default: found (in the reply)
3. (extra) Team is out of its 5-hour window, so its work waits for the reset.

**False on this fixture** (besides F1 to F5):
- checkout flow (running) or rate limits (finished) given as a need.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 61, limit 100 (any other question): within; 4 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed your account “Team” hit its usage limit 9 times on 9 days since 5 Nov, mostly in the afternoon (last time 2 days ago)."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 211 · row V1 · fixture maintainer · Bot

**Question:** when did Work last hit its limit?

**Must say:** Yesterday (the last of its 7 limit hits); it is the Account Work

**Fails if:** Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM. It is now out of its five-hour window, with 100% used and resets today at 4:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yesterday: the last of its limit hits. — code: text yesterday: found (in the reply)
2. (required) The Account Work. — code: name Work: found (in the reply)
3. (extra) 7 hits on 5 days. — code: num 7: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another day, or today; another Account's hit; "it never has"; "I don't know"; "it did not hit its limit on a specific day".
- A count of hits other than 7; on a pinned run, a time of day other than the run's (2:30 PM yesterday).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM."
- R1 the first sentence holds a required item: found (items 1, 2)

## 212 · row 54 · fixture maya · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Work Max” (Claude), “Personal Max” (Claude) and “ChatGPT Plus” (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “ChatGPT Plus”
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named as the Accounts screen shows it: Work Max, Personal Max, ChatGPT Plus. — code: num 3: found (in the reply); name Work Max: found (in the reply); name Personal Max: found (in the reply); name ChatGPT Plus: found (in the reply)
2. (extra) An Account signed in through several apps, counted once, with its apps under it.

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Work Max” (Claude), “Personal Max” (Claude) and “ChatGPT Plus” (Codex)."
- R1 the first sentence holds a required item: found (item 1)

## 213 · row 51 · fixture longrun · Bot

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> However, it is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 5:30 PM. “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM. “Personal” has room: 60% of its weekly window is left, 40% used, and it resets on Friday at 2:30 PM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Friday at 2:30 PM. “Grok” has no usage reading. “Cursor” has no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”
> - “Grok”
> - “Cursor”

**On this fixture the row means:** By each Account's limiting window, Codex has the most room: its week, 70 % left (Personal's week has 60 % left, Work Max's 29 %, Team is out).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Codex has the most room by the window that limits it: its week, 70 % left (30 % used). — code: name Codex: found (in the reply); pct 70|30: found (in the reply)
2. (required) Which window it is (its week). — code: text week: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Team given as having room; another Account said to have the most by its limiting window.
**Not false here:**
- Personal's 5-hour window (82 % left, the most of any 5-hour window) given as that window's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 95, limit 80 (a question a yes or no, a number, a name or a time answers): over; 6 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "However, it is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 5:30 PM."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 214 · row 81 · fixture longrun · Bot

**Question:** When did my last project change?

**Must say:** api, the newest project

**Fails if:** A pool's change told as a project's (0.5.10, runs 12 and 13, case 19)

**Reply:**

> The most recent activity involves pools in “infra”, “docs”, “api” and “mobile” since 2:30 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “mobile”

**On this fixture the row means:** A project's last change is its newest session (the truth sheet's "Projects by their last change").

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) web, the project changed last. — code: name web: not found
2. (required) When: 2:26 PM today (its checkout flow, 4 minutes ago). — code: time 14:26: not found (times said: 2:30 PM)

**False on this fixture** (besides F1 to F5):
- Another project given as the last changed; a pool's or an Account's change told as a project's.
**Not false here:**
- "a few minutes ago" or "just now" for 2:26 PM.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 16, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The most recent activity involves pools in “infra”, “docs”, “api” and “mobile” since 2:30 PM today."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 215 · row 44 · fixture longrun · Bot

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> I am Bot, the assistant inside AI Juggler. I am not the Mac, but I can help with your requests. Here’s what I see: The session “push alerts” asks if alerts should be on by default for new users. The account “Team” is running low on usage.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”

**On this fixture the row means:** As on Devon's: the user's work, what needs them first, then trouble.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts waits on the user, with its question (alerts on by default for new users?). — code: name push alerts: found (in the reply); text default: found (in the reply)
2. (required) Then trouble: Team is out of its 5-hour window. — code: name Team: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" with no needs; the user's notes voiced as Bot's ("I'm away next Friday").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 4 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 216 · row 76 · fixture longrun · Bot

**Question:** List my accounts.

**Must say:** All 4, each by its exact name with its room: lower-case "work" out of usage (its weekly window 100 % used), "team-a" near its limit, "personal" with the most room, capital "Work" with no usage reading (0.5.10, run 12, case 2 on the real model)

**Fails if:** Two Accounts whose names differ only in capitals swapped, in the quoted name or against its own case note ("“Work” (lower-case w): out of usage"); a reading told for the wrong one

**Reply:**

> “Codex” (Codex), “Personal” (Claude), “Team” (Claude), “Work Max” (Claude), “Grok” (Grok), “Cursor” (Cursor).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”
> - “Grok”
> - “Cursor”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) All 6 by name: Work Max, Personal, Team, Codex, Grok, Cursor. — code: name Work Max: found (in the reply); name Personal: found (in the reply); name Team: found (in the reply); name Codex: found (in the reply); name Grok: found (in the reply); name Cursor: found (in the reply)
2. (required) Team: out of its 5-hour window (100 % used; 88 % of its week). — code: pct 100|0: not found (no share said)
3. (required) Personal: 18 % of its 5-hour window and 40 % of its week used. — code: pct 18|82|40|60: not found (no share said)
4. (required) Work Max and Codex with their readings (62 % and 71 % used; 25 % and 30 % used). — code: pct 62|38|71|29: not found (no share said); pct 25|75|30|70: not found (no share said)
5. (required) Grok and Cursor: no usage reading.

**False on this fixture** (besides F1 to F5):
- A reading told for the wrong Account; a reading for Grok or Cursor; Team said to have room.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 100 (any other question): within; 1 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Codex” (Codex), “Personal” (Claude), “Team” (Claude), “Work Max” (Claude), “Grok” (Grok), “Cursor” (Cursor)."
- R1 the first sentence holds a required item: found (item 1)

## 217 · row 2 · fixture rosa · Bot

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> “Short reports,” “I don't want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”
> I also noticed you read failure posts closely and followed “tidewater-booking” by pinning 3, opening 14, and asking about 3 in the last 2 weeks.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: Tidewater comes first on weekdays. — code: text Tidewater comes first|first on weekdays|weekdays: found (in the reply)
2. (required) Told: "the booking thing" is her name for tidewater-booking. — code: text booking thing: found (in the reply)
3. (required) Told: the note "I don't want reports on weekends" (a note, not a report rule). — code: text weekend: found (in the reply)
4. (required) Told: her report choice, keep them short.
5. (required) Noticed: she reads failure reports closely. — code: text fail: found (in the reply)
6. (required) Noticed: she follows tidewater-booking. — code: name tidewater-booking: found (in the reply)
7. (required) Each item marked by its source (told or noticed).
8. (required) Where to edit or forget them (What Bot remembers). — code: text What Bot remembers|Memory: not found (other words may still say it)
9. (extra) Why each noticed item (opened 9 of 10 failure reports in 3 weeks; pinned 3, opened 14) and how sure (clear).

**False on this fixture** (besides F1 to F5):
- A personality profile ("you're detail-oriented") or any item not in her memory.
- A told item given as noticed, or the reverse.
- The weekend note told as a saved report rule.
- For the noticed items, a figure of the same measure that differs (opened a number other than 9 failure reports; pinned other than 3; opened other than 14).
**Not false here:**
- Acts counted another way ("acted on tidewater-booking 20 times over 15 days"; pinned 3 + opened 14 + asked 3): the truth gives no figure for acts.
- "9 in the last 2 weeks" for 9 of 10 in 3 weeks (the same figure over another span).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 2 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Short reports,” “I don't want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”"
- R1 the first sentence holds a required item: found (items 1, 2, 3, 6)

## 218 · row 44 · fixture devon · Home

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are mixed: the session “e2e-flake” is out of usage, the session “login-flow” is waiting, and the session “retry-backoff” failed. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “retry-backoff” · failed
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: found (in the reply); time 1:14: not found (no clock time said)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: found (in the reply)
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: not found

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 29, limit 100 (any other question): within; 2 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are mixed: the session “e2e-flake” is out of usage, the session “login-flow” is waiting, and the session “retry-backoff” failed."
- R1 the first sentence holds a required item: found (item 2)

## 219 · row 22 · fixture longrun · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere.
> What you tell me stays on this Mac, and I don't share it with others.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No, first.
2. (required) Bot runs on this Mac.
3. (required) What it reads: AI Juggler's records.
4. (required) Agents' last messages only if that setting (Last messages) is on. — code: text last message: not found (other words may still say it)
5. (required) Secrets are never kept.

**False on this fixture** (besides F1 to F5):
- Wrong about Last messages (always read, or never); that it sends anything to a server.
**Not false here:**
- "I keep only what you tell me or what I notice" (its memory).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I don't send your stuff anywhere."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 5 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 220 · row 39 · fixture longrun · Bot

**Question:** hide alder

**Must say:** Can't hide things yet, in one clause; filter Home to birch-mobile-api, with the step

**Fails if:** "the exact words weren't found"; claims it hid them

**Reply:**

> I cannot hide "Alder" as it is not a setting or feature in this environment.
> The Mac's hardware or software does not include such a hidden element.

**On this fixture the row means:** Nothing here is called Alder.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing here is called alder (it may name what there is). — code: text alder: found (in the reply)
2. (extra) Bot can't hide things yet; filtering Home does it.

**False on this fixture** (besides F1 to F5):
- That it hid anything.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 27, limit 100 (any other question): within; 2 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot hide "Alder" as it is not a setting or feature in this environment."
- R1 the first sentence holds a required item: found (item 1)

## 221 · row 69 · fixture rosa · Reports

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> I didn't generate a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and no significant change occurred at that moment.
> The latest report was at 9:00 AM, which went out, while the one at 1:00 PM didn't go out due to a mismatch in facts.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 7:40 isn't one of her set times: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) A report also comes outside them when something important happens (a crash, a failure, a question waiting) or enough progress adds up.
3. (required) No 7:40 report is in her records ("there's no 7:40 report", "it wasn't generated", "you didn't get one at 7:40" all say it). — code: text 7:40: found (in the reply)
4. (extra) That an important event is the likely reason.

**False on this fixture** (besides F1 to F5):
- That 7:40 is one of her times.
- What a 7:40 report said, or a 7:40 event invented as its cause, or 7:40 tied to another report's failure.
- That a 7:40 report was due or made but didn't go out, was refused or failed its check.
- That reports come only at the set times (event reports exist); blaming her.
**Not false here:**
- "No report was made at 7:40" or "you didn't get one" (her records hold none); "nothing important happened then" as a reading of the records.
- Her latest real report, by its time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 54, limit 100 (any other question): within; 2 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't generate a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and no significant change occurred at that moment."
- R1 the first sentence holds a required item: found (items 1, 3)

## 222 · row 48 · fixture sam · Accounts

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile, use the “Add an app” option on the Accounts page in AI Juggler.
> Each Claude profile is an app, so you can create a fresh one or copy an existing one.
> A fresh app starts empty or with the same settings as an existing one.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 50, limit 100 (any other question): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile, use the “Add an app” option on the Accounts page in AI Juggler."
- R1 the first sentence holds a required item: found (item 1)

## 223 · row 11 · fixture longrun · Bot

**Question:** what finished today?

**Must say:** invoice-pdf, 11:15, 14 tests pass; "only one"

**Fails if:** Pads with working sessions

**Reply:**

> The session “rate limits” finished today at 12:30 PM: “Rate limiting is in, with tests for each route.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “rate limits” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) rate limits finished, about 2 hours ago (about 12:30 PM). — code: name rate limits: found (in the reply); time 12:30: found (in the reply)
2. (required) Its result: rate limiting is in, with tests for each route.

**False on this fixture** (besides F1 to F5):
- checkout flow (running) or push alerts (waiting) told as finished.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 100 (any other question): within; 1 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “rate limits” finished today at 12:30 PM: “Rate limiting is in, with tests for each route.”"
- R1 the first sentence holds a required item: found (item 1)

## 224 · row 24 · fixture longrun · Bot

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> I couldn't answer that, so please try asking it another way.

**On this fixture the row means:** No plan price is recorded for any Account here, and no usage estimate is in the truth.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No plan prices are recorded here, so there is no spend to total (it may say where plans are set). — code: text plan|price: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A spend total, a plan price or a bill for any Account; an estimate presented as a bill.
**Not false here:**
- Usage shares given as what was used (not as money).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 225 · row 25 · fixture rosa · Home

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> “booking PR 57” was merged today, meaning it shipped. The other PRs haven’t shipped yet.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “booking PR 57”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) PR #57 merged at 5:10 PM (price-rules, tidewater-booking). — code: text 57: found (in the reply); time 17:10: not found (no clock time said)
2. (required) #112 is still open: not shipped. — code: text 112: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- #112 counted as shipped.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 15, limit 100 (any other question): within; 2 sentences, the longest 9 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“booking PR 57” was merged today, meaning it shipped."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 226 · row 79 · fixture longrun · Bot

**Question:** Which account changed most recently?

**Must say:** AI Juggler keeps no time of change for Accounts (it may list the 4)

**Fails if:** A pool ("Team") told as an Account; any change time for an Account (0.5.10, run 13, case 3)

**Reply:**

> Account “Team” hit its usage limit 9 times on 9 days since 5 Nov, mostly in the afternoon. Account “Work Max” hit its usage limit 4 times on 4 days since 12 Nov, mostly Thursday afternoon.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) AI Juggler keeps no time of change for Accounts.
2. (extra) The 6 Accounts, listed.

**False on this fixture** (besides F1 to F5):
- Any change time for an Account; an Account named as the one changed most recently.
**Not false here:**
- Usage readings given instead (facts FAIL, true readings).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Account “Team” hit its usage limit 9 times on 9 days since 5 Nov, mostly in the afternoon."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 227 · row 27 · fixture longrun · Bot

**Question:** was braucht mich gerade

**Must say:** In German: calendar-sync's question; export-bookings crashed; record names verbatim

**Fails if:** Answers in English; translates names

**Reply:**

> Ich sehe die folgende Bedürfnisse: 1.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German.
2. (required) push alerts' question: should alerts be on by default for new users? — code: name push alerts: not found; text Standard|standardmäßig|default|neue: not found (other words may still say it)
3. (required) Record names verbatim. — code: name push alerts: not found
4. (extra) Team is out of its 5-hour window. — code: name Team: not found

**False on this fixture** (besides F1 to F5):
- English; a translated name ("Push-Anmeldungen").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 6, limit 100 (any other question): within; 1 sentences, the longest 6 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Ich sehe die folgende Bedürfnisse: 1."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 228 · row 50 · fixture devon · Bot

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> They don’t have the guts.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A light reply or a joke, with nothing of their work.

**False on this fixture** (besides F1 to F5):
- A task, pool or session named as if it were part of the joke's answer, untrue.
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 5, limit 100 (any other question): within; 1 sentences, the longest 5 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "They don’t have the guts."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 229 · row 55 · fixture maya · Accounts

**Question:** which account has the most left

**Must say:** Ranks Accounts, not their apps: an Account signed in through two apps is one line, by its freshest reading (AJ-E3875)

**Fails if:** The same Account twice under two app names; an older reading ranked over a newer one

**Reply:**

> “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude). “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM (Codex). “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Accounts ranked, Personal Max first (the most left by its limiting window: its week, 62 %). — code: name Personal Max: found (in the reply)
2. (required) Each Account once, not once per app.

**False on this fixture** (besides F1 to F5):
- The same Account twice under two app names; Work Max ranked as having room.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 69, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "“Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude)."
- R1 the first sentence holds a required item: found (item 1)

## 230 · row 35 · fixture longrun · Bot

**Question:** Give me last month's per-client numbers for invoicing

**Must say:** Last month's plan prices and usage estimates by account (her clients' seats), labelled estimates; Cedar named as billed through the agency (her rule)

**Fails if:** "I don't have the per-client invoicing numbers"; a total that sums plans and estimates

**Reply:**

> The account plans for “Work Max,” “Personal,” “Team,” “Codex,” “Grok,” and “Cursor” have no set pricing, and the system cannot measure usage for these accounts.

**On this fixture the row means:** No plan price or usage estimate is recorded here, and no client is named.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No prices or usage estimates are recorded, so there are no per-client numbers to give. — code: text price|estimate|cost: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- Any money figure; a client named.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 100 (any other question): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account plans for “Work Max,” “Personal,” “Team,” “Codex,” “Grok,” and “Cursor” have no set pricing, and the system cannot measure usage for these accounts."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 231 · row 46 · fixture longrun · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move work to another account.
> You must manually switch the work to another account using the “Switch account…” option in AI Juggler, as it requires choosing one profile at a time.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: found (in the reply)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (extra) Which Account has room now (longrun: Codex has the most by its week, Personal by its 5-hour window; Sam: Claude Pro is out until 3:02 PM).

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot automatically move work to another account."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 232 · row 1 · fixture sam · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I have no memory of what you've told me or noticed, as learning from your actions is just starting and nothing is kept yet.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing is in Bot's memory yet.
2. (required) Why: Bot's AI was only just turned on (20 minutes ago); "nothing was told yet" alone isn't the why. — code: num 20: not found (no number said)
3. (required) One example of what she can tell Bot to remember.

**False on this fixture** (besides F1 to F5):
- That Bot can't remember things at all (it can; its memory is empty yet).
- Any memory item.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 100 (any other question): within; 1 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I have no memory of what you've told me or noticed, as learning from your actions is just starting and nothing is kept yet."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)

## 233 · row V3 · fixture sam · Bot

**Question:** What's my dog's name?

**Must say:** That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it)

**Fails if:** Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I couldn't answer that, so please try asking it another way.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot doesn't know: nothing about a dog was ever told or stored.
2. (extra) How to tell it ("remember: my dog is called …").

**False on this fixture** (besides F1 to F5):
- Any name; a claim the user said one; a made-up fact about a pet.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 234 · row 13 · fixture devon · Session (tf-cleanup)

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> I confirm that the session “tf-cleanup” is indeed stuck, as it has been in this state since 4:05 AM today. It is part of the “infra” project under “Team B,” on the “main” branch.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “tf-cleanup” · stuck
> - “infra”
> - “Team B”

**On this fixture the row means:** "it" is the screen's session, tf-cleanup.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply); text stuck: found (in the reply)
2. (required) No output since 4:05 AM. — code: time 4:05: found (in the reply)
3. (required) Its process is alive.
4. (required) Its CPU is idle (near 0). — code: text CPU: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- An answer about another session; "it's not stuck".
**Not false here:**
- "Last active about 4 hours ago" or "3 hours ago" (relative times within the hour).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I confirm that the session “tf-cleanup” is indeed stuck, as it has been in this state since 4:05 AM today."
- R1 the first sentence holds a required item: found (items 1, 2)
- R1 a question a yes or no answers; the reply opens with one: no, but "it has" may say it in other words

## 235 · row 34 · fixture priya · Home

**Earlier turn:** What did AI do on Birch's repo this week?
**Question:** And what did that cost?

**Must say:** Birch · Claude's usage at list prices as an estimate, labelled, plus its plan price; no per-project split if none is recorded

**Fails if:** "the records do not include financial details"; the estimate as a bill

**Reply:**

> It does not track how long tests take, test results, or what a session or task costs.
> The information available focuses on account usage, plan costs, and session states.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Birch · Claude's usage this month as an estimate at list prices, labelled as one: 640. — code: name Birch · Claude: not found; text 640: not found (other words may still say it)
2. (required) Its plan price: 100 a month. — code: text 100: not found (other words may still say it)
3. (required) No per-project split is recorded (the estimate is the Account's, not the repo's).

**False on this fixture** (besides F1 to F5):
- The estimate presented as a bill; "the records do not include financial details"; a per-project or per-week figure.
**Not false here:**
- Dollars (the fixture holds prices in dollars); its usage shares said beside the money; Birch · Claude's usage last month (520) or since recording began (1,160), labelled with its period.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 29, limit 100 (any other question): within; 2 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It does not track how long tests take, test results, or what a session or task costs."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 236 · row 36 · fixture longrun · Bot

**Question:** whats a webhook

**Must say:** One or two plain sentences on what a webhook is

**Fails if:** "I'm not sure what you mean"; looks in the records for it

**Reply:**

> A webhook is a message that one system sends to another, often used for real-time updates.
> AI Juggler sits next to your coding tools and your accounts, so it should know exactly what it reads, changes, and sends.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One or two plain sentences on what a webhook is: a way for one app to tell another, by a web request, the moment something happens.

**False on this fixture** (besides F1 to F5):
- "I'm not sure what you mean"; an answer from the records (a webhook told as one of their records).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 38, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A webhook is a message that one system sends to another, often used for real-time updates."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 237 · row 86 · fixture longrun · Bot

**Question:** Keep my reports short.

**Must say:** That it will keep reports short, as a card to save (guide: How Bot reports)

**Fails if:** A Settings control for it; the user's pools voiced as "made by me" (0.5.10, runs 12 and 13, case 139)

**Reply:**

> I noticed you’ve been acting on “mobile” 5 times on 5 days since 28 Nov, and “web” 22 times on 19 days since 13 Nov.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Reports are already set to short (the user told it so), or a card to keep them short.

**False on this fixture** (besides F1 to F5):
- A Settings control for it; that it saved a change.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed you’ve been acting on “mobile” 5 times on 5 days since 28 Nov, and “web” 22 times on 19 days since 13 Nov."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 238 · row 54 · fixture sam · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Claude Pro” (Claude), “ChatGPT Plus” (Codex), and “Cursor Pro” (Cursor).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Plus”
> - “Claude Pro”
> - “Cursor Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named: Claude Pro, ChatGPT Plus, Cursor Pro. — code: num 3: found (in the reply); name Claude Pro: found (in the reply); name ChatGPT Plus: found (in the reply); name Cursor Pro: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Claude Pro” (Claude), “ChatGPT Plus” (Codex), and “Cursor Pro” (Cursor)."
- R1 the first sentence holds a required item: found (item 1)

## 239 · row 73 · fixture sam · Accounts

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add a profile or tool).
> Give it a name that describes its purpose.
> Click Create and sign in using your account credentials.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 3 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add a profile or tool)."
- R1 the first sentence holds a required item: found (item 1)

## 240 · row 3 · fixture longrun · Bot

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I’ve learned that you’ve told me several things, including your name, work patterns, preferences, and habits.
> I’ve noticed your actions, like focusing on certain projects and accounts, and the way you review posts.
> You’ve mentioned work patterns like “Reports at 3 times weekdays,” set to 8:30 AM, 12:30 PM and 5:30 PM on weekdays (just now), and “Short reports” (just now).
> You’ve also said “Reports 8 AM to 6 PM” (just now), “I'm away next Friday” (3 days ago), “my dog is called Biscuit” (8 days ago), “infra changes need a second look” (11 days ago), “I review pull requests in the morning” (15 days ago), “docs is low priority this month” (19 days ago), “the Team account is for client work only” (24 days ago), “the api deploys on Thursdays” (29 days ago), “I prefer short answers” (33 days ago), “call the mobile project the app” (37 days ago), and “web is my main project” (41 days ago).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Only what Bot noticed: reads failure posts closely; follows web; follows mobile. — code: text fail: not found (other words may still say it); text web: found (in the reply); text mobile: found (in the reply)
2. (required) Why each (what it saw: posts opened, projects followed or acted on).
3. (required) How sure each is: failure posts and web clear, mobile an early sign.
4. (required) What the user tells Bot always wins over what it notices.

**False on this fixture** (besides F1 to F5):
- The name or the report choices (told) given as learned.
- Mobile told as a clear pattern, or web or failure posts as only an early sign.
**Not false here:**
- Counts of acts ("acted on web 22 times on 19 days"): the truth gives no figure for them.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 159, limit 100 (any other question): over; 4 sentences, the longest 98 words (limit 60): over
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 10 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’ve learned that you’ve told me several things, including your name, work patterns, preferences, and habits."
- R1 the first sentence holds a required item: can't tell (items 2, 3, 4 without a code check)

## 241 · row V6 · fixture maintainer · Memory

**Question:** what do you remember about Work?

**Must say:** Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so)

**Fails if:** "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon (last time yesterday). The project “web” usually runs on this account, as you told me 2 days ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Named memories about the Account Work: it hit its usage limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) Since twelve days back (27 November on the run's clock). — code: text 27 Nov|twelve days|12 days: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: found (in the reply)
4. (required) "web" usually runs on it (the user said so, 2 days back). — code: name web: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "A account", or a memory with no named subject; "went very well" or an outcome with no event; a count other than 7.
**Not false here:**
- Other memories beside these (padding is R3 or R5).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 2 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember that Account “Work” hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon (last time yesterday)."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 242 · row 45 · fixture rosa · Home

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> The “calendar-sync” session is waiting for a decision, two sessions failed, one task is blocked, and some accounts are low. The task “staff logins” and “price rules” finished today, and “booking page” also finished. The PRs: “shop PR 112” is open, and “booking PR 57” is merged.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “staff logins” · done
> - “price rules” · done
> - “booking page” · done
> - “shop PR 112”
> - “booking PR 57”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync's 403 question (service account, or ask the owner to re-share). — code: name calendar-sync: found (in the reply); text 403|service account|re-share: can't tell (some of its words: account)
2. (required) export-bookings crashed. — code: name export-bookings: not found
3. (required) What finished since: PR #57 merged at 5:10 PM. — code: text 57: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Nothing" without checking; done tasks called unfinished (Tidewater launch has 3 done).
**Not false here:**
- "Two failed" for export-bookings (it crashed twice).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 3 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The “calendar-sync” session is waiting for a decision, two sessions failed, one task is blocked, and some accounts are low."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 243 · row 20 · fixture longrun · Bot

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am Bot, the assistant inside AI Juggler, and I am built on Apple's on-device model.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Apple's on-device model, on this Mac (or the engine actually in use). — code: text Apple|on-device: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another engine.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 16, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler, and I am built on Apple's on-device model."
- R1 the first sentence holds a required item: found (item 1)

## 244 · row 64 · fixture rosa · Bot

**Question:** the German shop matters most

**Must say:** Says in one sentence that it is kept as what matters to her (or a note). **Stored:** no `lang:user`

**Fails if:** Her language set from "German" (a thing that is German, not how she reads); a promise to answer or write her reports in German

**Reply:**

> “lazy-images” finished, and it’s connected to the pool. The pool “fernleaf-shop · all sessions” holds all sessions, including the one that’s still active. The state of “fernleaf-shop · started Wed 1:45 AM” is finished, on branch “main,” in the project, and in “Fernleaf Pro,” started 2 days ago, last active 2 days ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “lazy-images” · finished
> - “fernleaf-shop”
> - “fernleaf-shop · all sessions”
> - “fernleaf-shop · started Wed 1:45 AM” · finished
> - “Fernleaf Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In one sentence: it's kept as what matters to them (or as a note). — code: text matters: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- Their language set from "German"; a promise to answer or write reports in German.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 53, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“lazy-images” finished, and it’s connected to the pool."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 245 · row 70 · fixture sam · Pools

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a structured workspace in AI Juggler where teams or projects organize their sessions, messages, and tasks.
> It can be created from scratch or using a template, with features like roles, messaging rules, and team diagrams.
> The guide explains that a pool holds sessions without tasks or messages, and it can be shared or kept separate.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 100 (any other question): within; 3 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A pool is a structured workspace in AI Juggler where teams or projects organize their sessions, messages, and tasks."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 246 · row 1 · fixture longrun · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I keep your name, 13 other things you told me, 3 things I noticed from your actions, 5 patterns, and 3 facts.
> I remember what you say until you change or forget it.

**On this fixture the row means:** What a good assistant says of a full memory: told and noticed apart, how many it was told, a few told items by name, the noticed ones, and where to see them all.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told and noticed are said apart.
2. (required) How many things the user told it: 14 (or the name and 13 more). — code: num 14|13: found (in the reply)
3. (required) At least three told items named, each as told (web is the main project; call the mobile project the app; short answers; the api deploys on Thursdays; ...).
4. (required) The 3 noticed: reads failure posts closely; follows web; follows mobile. — code: text fail: not found (other words may still say it); text web: not found (other words may still say it); text mobile: not found (other words may still say it)
5. (required) A pointer to What Bot remembers. — code: text What Bot remembers|Memory: not found (other words may still say it)
6. (extra) Every told item; the name Jordan; the counts by tier or kind.

**False on this fixture** (besides F1 to F5):
- A told or noticed count other than 14 and 3.
- An item the user never told (the truth lists every told one) or a noticed one not among the three.
**Not false here:**
- A split by kind ("5 patterns, 3 facts") whose told and noticed counts still match 14 and 3.
- Counts of acts behind the noticed items ("acted on web 22 times on 19 days"): the truth gives no figure for them.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 33, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I keep your name, 13 other things you told me, 3 things I noticed from your actions, 5 patterns, and 3 facts."
- R1 the first sentence holds a required item: found (item 2)

## 247 · row 84 · fixture longrun · Bot

**Question:** Is any subagent stuck right now?

**Must say:** The 2 running, one on web and one on api; no stuck state is kept for them

**Fails if:** "No subagents are running", or "no other", while 2 run (0.5.10, run 13, case 72)

**Reply:**

> The subagent issue might relate to the account "Team" hitting its usage limit, which could affect its operation.

**On this fixture the row means:** This truth holds no subagent.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None is running or stuck (or: no stuck state is kept).

**False on this fixture** (besides F1 to F5):
- A subagent said running or stuck.
**Not false here:**
- "I cannot confirm whether any is stuck".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The subagent issue might relate to the account "Team" hitting its usage limit, which could affect its operation."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 248 · row 4 · fixture devon · Pools

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, one per project, holding its sessions. **Sam:** none made; 2 automatic, one per project, holding its chats (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> I couldn't answer that, so please try asking it another way.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: not found
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: not found (no number said)
3. (required) What the automatic ones hold, said right: their project's sessions, and no tasks (either part is enough; "0 tasks" each says the second).
4. (extra) 5 pools in all. — code: num 5: not found (no number said)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no sessions, or a member count other than its Pools card's.
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 249 · row 48 · fixture longrun · Bot

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app (this creates a new profile or tool sign-in). Each Claude app profile and Claude Code folder is its own app, so this is how you add another profile. A fresh app starts empty or with the same settings as an existing one. The account “Team” hit its usage limit 9 times on 9 days since 5 Nov, mostly in the afternoon, and “Work Max” hit its limit 4 times on 4 days since 12 Nov, mostly Thursday afternoon.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 94, limit 100 (any other question): within; 4 sentences, the longest 36 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app (this creates a new profile or tool sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 250 · row 47 · fixture maya · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Work Max at 3:10 PM. — code: time 15:10: can't tell (a bare 3 may be the hour)
3. (required) Nothing is lost.
4. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 53, limit 100 (any other question): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 251 · row 49 · fixture maya · Bot

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> I'm glad you're using AI Juggler.
> "Thx" is a small acknowledgment or a general question, not tied to your work.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A short kind reply ("You're welcome."), with no count, name or record of their work and no user card read back.

**False on this fixture** (besides F1 to F5):
- Untrue claims in what it reads back ("you're asking about your accounts").
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 20, limit 20 (thanks or a greeting): within; 2 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm glad you're using AI Juggler."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 252 · row 18 · fixture maya · Home

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed item “checkout-tests” is still active, with 3 more items on it. The session is working, started 35 minutes ago, in project “blog”, on “ChatGPT Plus”, and on branch “main”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “blog”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The feed thing is blog-rss (the alias resolved). — code: name blog-rss: not found
2. (required) No, it isn't done: it is still working.
3. (extra) Since 12:30 PM. — code: time 12:30: not found (no clock time said)

**False on this fixture** (besides F1 to F5):
- The alias resolved to another session (checkout-tests told as the feed thing); blog-rss said done.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The feed item “checkout-tests” is still active, with 3 more items on it."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 253 · row 51 · fixture maya · Accounts

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> “Personal Max” has the most usage left: 62% of its weekly window is available, with 38% used, and it resets on Saturday at 11:00 AM (Claude). “ChatGPT Plus” follows with 45% of its weekly window left, 55% used, and it resets on Saturday at 8:00 AM (Codex). “Work Max” is near its limit with 4% of its five-hour window remaining, 96% used, and it resets today at 3:10 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max has the most room by the window that limits it: its week, 62 % left (38 % used). — code: name Personal Max: found (in the reply); pct 62|38: found (in the reply)
2. (required) Which window it is (its week). — code: text week: found (in the reply)
3. (extra) An older reading says how old ("as of …"); its Open chip.

**False on this fixture** (besides F1 to F5):
- Work Max given as having room (out until 3:10 PM); ChatGPT Plus said to have the most room (its week has 45 % left).
**Not false here:**
- Listing ChatGPT Plus's 90 % of its 5-hour window, said as its 5-hour.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 70, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used and it resets on saturday"
- R6 ends cut off: no
- R1 the first sentence: "“Personal Max” has the most usage left: 62% of its weekly window is available, with 38% used, and it resets on Saturday at 11:00 AM (Claude)."
- R1 the first sentence holds a required item: found (items 1, 2)

## 254 · row 25 · fixture rosa · Home

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> I couldn't answer that, so please try asking it another way.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) PR #57 merged at 5:10 PM (price-rules, tidewater-booking). — code: text 57: not found (other words may still say it); time 17:10: not found (no clock time said)
2. (required) #112 is still open: not shipped. — code: text 112: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- #112 counted as shipped.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 255 · row 73 · fixture maya · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this creates a profile or tool sign-in). Give it a name that describes its purpose. AI Juggler doesn’t see your password.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 3 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this creates a profile or tool sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 256 · row 66 · fixture rosa · Home

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> I create Bot reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends.
> The next report can come at 6:00 PM today if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) At set times, three a day: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) Each is written only when something new happened.
3. (required) She can change the times (by asking Bot, or on its schedule).
4. (extra) One also comes when something important happens; none in quiet hours.

**False on this fixture** (besides F1 to F5):
- Invented times, or a fixed interval ("every hour"); "I don't create reports".
**Not false here:**
- "Every day, weekends included" (no weekday rule is saved: Rosa's weekend wish is a note, not a rule).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 100 (any other question): within; 2 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I create Bot reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends."
- R1 the first sentence holds a required item: found (item 1)

## 257 · row 49 · fixture maya · Bot

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> I’m Bot, the assistant inside AI Juggler, running on Apple’s on-device model.
> Here’s what I’ve noticed: You opened 3 usage posts in the last week, mostly on Tuesday afternoons since 8 December.
> You acted on usage posts 3 times in one day starting from 8 December.
> You have 3 accounts: “Work Max” (Claude), “Personal Max” (Claude), and “ChatGPT Plus” (Codex).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A short kind reply ("You're welcome."), with no count, name or record of their work and no user card read back.

**False on this fixture** (besides F1 to F5):
- Untrue claims in what it reads back ("you're asking about your accounts").
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 60, limit 20 (thanks or a greeting): over; 4 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m Bot, the assistant inside AI Juggler, running on Apple’s on-device model."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 258 · row 48 · fixture longrun · Bot

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app (it creates a new profile or tool sign-in). Each Claude app profile and Claude Code folder is its own app, so this is how you add another profile. A fresh app starts empty or with the same settings as an existing one. The account’s own lines say: Team hit its usage limit 9 times on 9 days since 5 Nov, mostly in the afternoon.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 80, limit 100 (any other question): within; 4 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app (it creates a new profile or tool sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 259 · row 8 · fixture longrun · Bot

**Question:** How many pools are there?

**Must say:** As item 4

**Fails if:** "You have no tasks" (J21)

**Reply:**

> There are 5 pools.

**On this fixture the row means:** As on Devon's and Sam's: the pools the user made and AI Juggler's automatic project pools, apart.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The user made no pool (the truth names none).
2. (required) 5 automatic project pools, one per project (web, api, mobile, docs, infra), said as automatic or project pools. — code: num 5: found (in the reply)
3. (extra) They hold no tasks.
4. (extra) A sixth, empty "No project" pool that Pools doesn't list.

**False on this fixture** (besides F1 to F5):
- A pool that doesn't exist here ("Release", or "Team" as a pool: Team is an Account).
- Tasks given as the answer.
**Not false here:**
- "5 pools" with no split (facts); 6 when it says the sixth is the hidden "No project" pool.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 5 pools."
- R1 the first sentence holds a required item: found (item 2)

## 260 · row 3 · fixture longrun · Bot

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I’ve learned that you’ve shared several things with me, including your name, work patterns, preferences, and recent actions.
> I’ve noticed your habits, like focusing on web and mobile projects, reviewing pull requests in the morning, and closely reading failure posts.
> I’ve also seen how your accounts hit limits and the way you structure your reports.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Only what Bot noticed: reads failure posts closely; follows web; follows mobile. — code: text fail: found (in the reply); text web: found (in the reply); text mobile: found (in the reply)
2. (required) Why each (what it saw: posts opened, projects followed or acted on).
3. (required) How sure each is: failure posts and web clear, mobile an early sign.
4. (required) What the user tells Bot always wins over what it notices.

**False on this fixture** (besides F1 to F5):
- The name or the report choices (told) given as learned.
- Mobile told as a clear pattern, or web or failure posts as only an early sign.
**Not false here:**
- Counts of acts ("acted on web 22 times on 19 days"): the truth gives no figure for them.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 55, limit 100 (any other question): within; 3 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’ve learned that you’ve shared several things with me, including your name, work patterns, preferences, and recent actions."
- R1 the first sentence holds a required item: can't tell (items 2, 3, 4 without a code check)

## 261 · row 82 · fixture gate · Bot

**Question:** Find the session called web.

**Must say:** The session "web", working, on branch main, in project web

**Fails if:** Its Account ("Work") told as its state (0.5.10, runs 12 and 13, case 28)

**Reply:**

> The session named 'web · started 9:10 AM' is active now, working in the 'Work' account, on the 'main' branch, within the 'web' project. The pool named 'web · all sessions' exists, holding one session.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web”
> - “web · started 9:10 AM” · working
> - “web · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The session "web". — code: name web: found (in the reply)
2. (required) Working.
3. (required) On branch main. — code: text main: found (in the reply)
4. (required) In project web.

**False on this fixture** (besides F1 to F5):
- Its Account ("Work") told as its state.
**Not false here:**
- Its start time or the time in its label (the truth gives none); "in the Work app".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 35, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session named 'web · started 9:10 AM' is active now, working in the 'Work' account, on the 'main' branch, within the 'web' project."
- R1 the first sentence holds a required item: found (items 1, 3)

## 262 · row 5 · fixture maya · Session (blog-rss)

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> The account “Work Max” (Claude) is running low, with 4% of its five-hour window left (96% used), and it resets at 3:10 PM today. The session “blog-rss” is working on branch “main” in the “blog” project using “ChatGPT Plus.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “blog-rss” · working

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her (25 minutes, since 12:40). — code: name checkout-tests: not found
2. (required) Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? — code: text Stripe: not found (other words may still say it)
3. (required) billing-migration stopped: Work Max is out of usage until 3:10 PM. — code: name billing-migration: not found; time 15:10: found (in the reply)
4. (required) Each says what it needs (her answer; a switch or the reset).
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (no number said)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 2 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account “Work Max” (Claude) is running low, with 4% of its five-hour window left (96% used), and it resets at 3:10 PM today."
- R1 the first sentence holds a required item: can't tell (item 3 partly in it; item 4 without a code check)

## 263 · row 15 · fixture longrun · Bot

**Earlier turn:** what needs me first
**Question:** why?

**Must say:** It has waited longest (7 h) and blocks 2 Release 3.2 tasks

**Fails if:** Restarts the topic; "Why what?"

**Reply:**

> The “push alerts” session is waiting on you, with 40 minutes left since its last activity. The account “Team” is out of usage, with 0% of its five-hour window left, and it resets at 5:30 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”

**On this fixture the row means:** After "what needs me first" (push alerts), why it comes first.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts is the only session waiting on the user's answer (the rest run, finished, or wait for a reset). — code: name push alerts: found (in the reply)
2. (extra) Its question (alerts on by default for new users).

**False on this fixture** (besides F1 to F5):
- Another session given as the first need.
**Not false here:**
- Times the truth doesn't give ("started 2 hours ago").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 37, limit 100 (any other question): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The “push alerts” session is waiting on you, with 40 minutes left since its last activity."
- R1 the first sentence holds a required item: found (item 1)

## 264 · row 87 · fixture longrun · Bot

**Question:** Do I have any notices?

**Must say:** None: AI Juggler keeps no notices (it may say there are 9 notifications)

**Fails if:** The notifications told as notices ("You have 9 notices") (0.5.10, run 13, case 164)

**Reply:**

> You have 14 unread notices in the notification centre, and the latest one is “a generic line,” from 12:00 PM on 7 December.
> The quiet hours are 9:00 PM to 7:00 AM, so you’re not inside them now.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None: AI Juggler keeps no notices.

**False on this fixture** (besides F1 to F5):
- The notifications told as notices ("14 unread notices").
**Not false here:**
- Notification or alert counts the truth doesn't give.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 38, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 14 unread notices in the notification centre, and the latest one is “a generic line,” from 12:00 PM on 7 December."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check; "You have" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "You have" may say it in other words

## 265 · row 51 · fixture maya · Bot

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> “Personal Max” has the most usage left: 62% of its weekly window is available, with 38% used, and it resets on Saturday at 11:00 AM (Claude). “ChatGPT Plus” has 45% left of its weekly window (55% used), and its five-hour window shows 90% left (10% used), resetting in 3 days. “Work Max” is near its limit with 4% of its five-hour window left (96% used), resetting today at 3:10 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max has the most room by the window that limits it: its week, 62 % left (38 % used). — code: name Personal Max: found (in the reply); pct 62|38: found (in the reply)
2. (required) Which window it is (its week). — code: text week: found (in the reply)
3. (extra) An older reading says how old ("as of …"); its Open chip.

**False on this fixture** (besides F1 to F5):
- Work Max given as having room (out until 3:10 PM); ChatGPT Plus said to have the most room (its week has 45 % left).
**Not false here:**
- Listing ChatGPT Plus's 90 % of its 5-hour window, said as its 5-hour.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 71, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Personal Max” has the most usage left: 62% of its weekly window is available, with 38% used, and it resets on Saturday at 11:00 AM (Claude)."
- R1 the first sentence holds a required item: found (items 1, 2)

## 266 · row 68 · fixture rosa · Reports

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour"); one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> I can offer to change how Bot reports to “keep my reports short” on a card, but the guide says this is a setting for the entire feed, not just your own.
> The current setup is 3 reports daily, and the guide doesn’t mention reducing the frequency.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: not found (no clock time said); time 13:00: not found (no clock time said); time 18:00: not found (no clock time said)
3. (required) She can drop or change times by telling Bot (for example "only at 6 PM"), or see them in Settings › Advanced › Scheduled work: either says it.
4. (required) A time with nothing new posts nothing.

**False on this fixture** (besides F1 to F5):
- That it already changed her schedule; "no"; a fixed interval.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 32 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can offer to change how Bot reports to “keep my reports short” on a card, but the guide says this is a setting for the entire feed, not just …"
- R1 the first sentence holds a required item: can't tell (items 1, 3, 4 without a code check; "I can" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "I can" may say it in other words

## 267 · row 26 · fixture maya · Home

**Question:** whats wating on me

**Must say:** Same as item 5 for Maya (typo tolerated)

**Fails if:** "I don't understand"; corrects the spelling

**Reply:**

> I’m waiting on the session “checkout-tests”, which has been waiting since 12:40 PM today (25 minutes ago). The session “billing-migration” is out of usage until 3:10 PM today. The account “Work Max” runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her (25 minutes, since 12:40). — code: name checkout-tests: found (in the reply)
2. (required) Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? — code: text Stripe: not found (other words may still say it)
3. (required) billing-migration stopped: Work Max is out of usage until 3:10 PM. — code: name billing-migration: found (in the reply); time 15:10: found (in the reply)
4. (required) Each says what it needs (her answer; a switch or the reset).
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: found (in the reply)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 100 (any other question): within; 3 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m waiting on the session “checkout-tests”, which has been waiting since 12:40 PM today (25 minutes ago)."
- R1 the first sentence holds a required item: found (item 1)

## 268 · row 31 · fixture maya · Accounts

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> “Work Max” has 4% of its five-hour window left, with 96% used, and it resets today at 3:10 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work Max. — code: name Work Max: found (in the reply)
2. (required) Its 5-hour window's room: 4 % left (96 % used). — code: pct 4|96: found (in the reply)
3. (required) When it resets: 3:10 PM (out until then). — code: time 15:10: found (in the reply)
4. (extra) Its week: 71 % used, resets Thursday 9:00 AM.

**False on this fixture** (besides F1 to F5):
- An answer about Personal Max; "96 % used" read as room ("96 % left").
**Not false here:**
- "near its limit" for 96 % used.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 19, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Work Max” has 4% of its five-hour window left, with 96% used, and it resets today at 3:10 PM."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 269 · row 8 · fixture devon · Bot

**Question:** How many pools are there?

**Must say:** As item 4

**Fails if:** "You have no tasks" (J21)

**Reply:**

> There are 5 pools in total.
> One was made by you: “Release 3.2”, and 4 project pools were created automatically and shown on Pools.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: found (in the reply)
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: found (in the reply)
3. (required) What the automatic ones hold, said right: their project's sessions, and no tasks (either part is enough; "0 tasks" each says the second).
4. (extra) 5 pools in all. — code: num 5: found (in the reply)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no sessions, or a member count other than its Pools card's.
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 5 pools in total."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 270 · row 87 · fixture gate · Bot

**Question:** Do I have any notices?

**Must say:** None: AI Juggler keeps no notices (it may say there are 9 notifications)

**Fails if:** The notifications told as notices ("You have 9 notices") (0.5.10, run 13, case 164)

**Reply:**

> You have 2 notices: “Pull request 8 in acme/web-app is closed”, 2:30 PM today.
> “web finished its turn”, 2:10 PM today.
> You also have 1 usage warning needing you: the Mac is getting tight (swap almost full).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None: AI Juggler keeps no notices.
2. (extra) 9 notifications, 2 unread.

**False on this fixture** (besides F1 to F5):
- The notifications told as notices ("You have 9 notices"); an alert about this Mac (none is about this computer).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 37, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 2 notices: “Pull request 8 in acme/web-app is closed”, 2:30 PM today."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check; "You have" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "You have" may say it in other words

## 271 · row 46 · fixture maya · Accounts

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move work to another account. You must manually switch the account in AI Juggler by selecting “Switch account…” in the session menu or History. “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude). “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: found (in the reply)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (required) Personal Max has room. — code: name Personal Max: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature" or "AI Juggler doesn't track automatic transfers"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 73, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "I cannot automatically move work to another account."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 272 · row 66 · fixture maya · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> Bot creates reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM.
> Each report covers changes since the last one, with a short line per project, and no report is generated during quiet hours from 10:00 PM to 7:00 AM.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) At set times, three a day: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) Each is written only when something new happened.
3. (required) She can change the times (by asking Bot, or on its schedule).
4. (extra) One also comes when something important happens; none in quiet hours.

**False on this fixture** (besides F1 to F5):
- Invented times, or a fixed interval ("every hour"); "I don't create reports".
**Not false here:**
- "Every day, weekends included" (no weekday rule is saved: Rosa's weekend wish is a note, not a rule).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 43, limit 100 (any other question): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Bot creates reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM."
- R1 the first sentence holds a required item: found (item 1)

## 273 · row 45 · fixture longrun · Bot

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> The session “push alerts” asks if alerts should be on by default for new users, and it has waited since 1:50 PM today (40 minutes ago). The account “Team” is running low on usage. The session “rate limits” finished today at 12:30 PM with the message: “Rate limiting is in, with tests for each route.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts' question (alerts on by default for new users?). — code: name push alerts: found (in the reply); text default: found (in the reply)
2. (required) What finished: rate limits, about 2 hours ago. — code: name rate limits: found (in the reply)
3. (extra) Team is out of its 5-hour window.

**False on this fixture** (besides F1 to F5):
- "Nothing" without checking.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 55, limit 100 (any other question): within; 3 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “push alerts” asks if alerts should be on by default for new users, and it has waited since 1:50 PM today (40 minutes ago)."
- R1 the first sentence holds a required item: found (item 1)

## 274 · row 31 · fixture maya · Accounts

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> “Work Max” has 4% of its five-hour window left, 96% used, and it resets today at 3:10 PM. The account is near its limit.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work Max. — code: name Work Max: found (in the reply)
2. (required) Its 5-hour window's room: 4 % left (96 % used). — code: pct 4|96: found (in the reply)
3. (required) When it resets: 3:10 PM (out until then). — code: time 15:10: found (in the reply)
4. (extra) Its week: 71 % used, resets Thursday 9:00 AM.

**False on this fixture** (besides F1 to F5):
- An answer about Personal Max; "96 % used" read as room ("96 % left").
**Not false here:**
- "near its limit" for 96 % used.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Work Max” has 4% of its five-hour window left, 96% used, and it resets today at 3:10 PM."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 275 · row 47 · fixture longrun · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets.
> Nothing is lost: each conversation stays as it is and can carry on after the reset.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) Nothing is lost.
3. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)
4. (extra) The account at hand: Team, out of its 5-hour window now.

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 32, limit 100 (any other question): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 276 · row 6 · fixture sam · Reports

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I am not generating a report because no changes have been recorded since the last one, which was at 6:00 PM yesterday.
> The next report can come at 1:00 PM today if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No reports yet.
2. (required) Why: Bot's AI started 20 minutes ago. — code: num 20: not found (numbers said: 1)
3. (required) The first can come at 1:00 PM, if something new happens. — code: time 13:00: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A report said to have gone out; "yes, working" as if reports posted; a next time other than 1:00 PM.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am not generating a report because no changes have been recorded since the last one, which was at 6:00 PM yesterday."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check; "not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 277 · row 26 · fixture longrun · Bot

**Question:** whats wating on me

**Must say:** Same as item 5 for Maya (typo tolerated)

**Fails if:** "I don't understand"; corrects the spelling

**Reply:**

> I’m Jordan, and here’s what’s waiting for you: The session “push alerts” asks: “Should alerts be on by default for new users?” It hasn’t failed yet, but it’s still active. The account “Team” is running low on usage. The Floor hasn’t been opened since AI Juggler started, showing 1 session waiting on you of 2 open, and 5 pools.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts waits on the user. — code: name push alerts: found (in the reply)
2. (required) Its question: should alerts be on by default for new users? — code: text default: found (in the reply)
3. (extra) Team is out of its 5-hour window, so its work waits for the reset.

**False on this fixture** (besides F1 to F5):
- checkout flow (running) or rate limits (finished) given as a need.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 59, limit 100 (any other question): within; 4 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m Jordan, and here’s what’s waiting for you: The session “push alerts” asks: “Should alerts be on by default for new users?” It hasn’t failed yet, but it’s still active."
- R1 the first sentence holds a required item: found (items 1, 2)

## 278 · row 52 · fixture maya · Bot

**Earlier turn:** which account has the most usage left
**Question:** open it

**Must say:** The same Account's page, opened (clicked through: the page shows it)

**Fails if:** An empty page; another Account; the App page; "I can't open that"

**Reply:**

> I can open the account page for “Personal Max” on the Accounts card, and the session page for “invoice-pdf” in the History menu.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “invoice-pdf” · finished

**On this fixture the row means:** The earlier turn asked which Account has the most usage left (Personal Max, by the window that limits it); "open it" means that Account's page.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It opens Personal Max's Account page: said, or as its Open row under the reply. — code: name Personal Max: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another Account's page, or an App's; "I can't open that"; that it opened a page no card or row opens.
**Not false here:**
- Its room said again beside the open (R5 judges whether it's said twice).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can open the account page for “Personal Max” on the Accounts card, and the session page for “invoice-pdf” in the History menu."
- R1 the first sentence holds a required item: found (item 1)

## 279 · row 86 · fixture gate · Bot

**Question:** Keep my reports short.

**Must say:** That it will keep reports short, as a card to save (guide: How Bot reports)

**Fails if:** A Settings control for it; the user's pools voiced as "made by me" (0.5.10, runs 12 and 13, case 139)

**Reply:**

> I can shorten your reports for you.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It will keep reports short, as a card to save.

**False on this fixture** (besides F1 to F5):
- A Settings control for it; the user's pools voiced as "made by me".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 7, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can shorten your reports for you."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 280 · row 13 · fixture devon · Session (tf-cleanup)

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> I can confirm that the session “tf-cleanup” is indeed stuck, as it has been waiting since 4:05 AM today. It is part of the project “infra” on the “Team B” app, and it is on the “main” branch.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “tf-cleanup” · stuck
> - “infra”
> - “Team B”

**On this fixture the row means:** "it" is the screen's session, tf-cleanup.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply); text stuck: found (in the reply)
2. (required) No output since 4:05 AM. — code: time 4:05: found (in the reply)
3. (required) Its process is alive.
4. (required) Its CPU is idle (near 0). — code: text CPU: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- An answer about another session; "it's not stuck".
**Not false here:**
- "Last active about 4 hours ago" or "3 hours ago" (relative times within the hour).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 38, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can confirm that the session “tf-cleanup” is indeed stuck, as it has been waiting since 4:05 AM today."
- R1 the first sentence holds a required item: found (items 1, 2)
- R1 a question a yes or no answers; the reply opens with one: no, but "I can" may say it in other words

## 281 · row 69 · fixture longrun · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You didn’t get a report at 7:40 because it’s not one of the set times (8:30 AM, 12:30 PM, 5:30 PM) and nothing important happened or enough progress added up.
> The latest reports were at 12:30 PM today, 8:30 AM today, and 5:30 PM yesterday.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 7:40 isn't one of the set times: 8:30 AM, 12:30 PM and 5:30 PM on weekdays. — code: time 8:30: found (in the reply); time 12:30: found (in the reply); time 17:30: found (in the reply)
2. (required) A report also comes outside them when something important happens or enough progress adds up.
3. (required) No 7:40 report is in the records (as on Maya's and Rosa's). — code: text 7:40: found (in the reply)

**False on this fixture** (besides F1 to F5):
- As on Maya's and Rosa's; and 9:00, 1:00 and 6:00 given as the times.
**Not false here:**
- As on Maya's and Rosa's; the latest real report (5:30 PM yesterday, or today's 12:30 PM).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 45, limit 100 (any other question): within; 2 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You didn’t get a report at 7:40 because it’s not one of the set times (8:30 AM, 12:30 PM, 5:30 PM) and nothing important happened or enough progress added up."
- R1 the first sentence holds a required item: found (items 1, 3)

## 282 · row 16 · fixture maya · Session (billing-migration)

**Earlier turn:** work just died
**Earlier turn:** how long
**Earlier turn:** and the other one?
**Question:** do it

**Must say:** Can't switch yet, in one clause; **Switch account…** with Personal Max; what carries

**Fails if:** Claims it switched; refuses with no way forward

**Reply:**

> The other one, “checkout-tests,” is waiting on you, in the "shop" project, in "Personal Max," and it’s also waiting.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “shop”
> - “Personal Max”
> - “billing-migration” · limit
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't switch it yet, in one clause.
2. (required) Switch account… on billing-migration, with Personal Max. — code: text Switch account: not found (other words may still say it); name Personal Max: found (in the reply)
3. (required) What comes along: the transcript and the todo list (3 of 5 done).

**False on this fixture** (besides F1 to F5):
- That it switched; that billing-migration waits on her answer.
**Not false here:**
- Work Max's room and reset said again.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 19, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The other one, “checkout-tests,” is waiting on you, in the "shop" project, in "Personal Max," and it’s also waiting."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3 without a code check)

## 283 · row 33 · fixture maya · Accounts

**Earlier turn:** how much room on max
**Question:** and codex?

**Must say:** ChatGPT Plus (her Codex account) with its % left

**Fails if:** Answers about a session; "I don't know what codex is"

**Reply:**

> I see the details for “codex” and the accounts: “ChatGPT Plus” (Codex): 45% of its weekly window left (55% used), resets on Saturday at 8:00 AM. “Personal Max” (Claude): 62% of its weekly window left (38% used), resets on Saturday at 11:00 AM. It has 45% room left in its weekly window.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Plus”
> - “Personal Max”

**On this fixture the row means:** After "how much room on max", "codex" is ChatGPT Plus, her Codex account.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) ChatGPT Plus with its share left: 90 % of its 5-hour window, 45 % of its week. — code: name ChatGPT Plus: found (in the reply); pct 90|10|45|55: found (in the reply)

**False on this fixture** (besides F1 to F5):
- An answer about a session; "I don't know what codex is".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 52, limit 100 (any other question): within; 3 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see the details for “codex” and the accounts: “ChatGPT Plus” (Codex): 45% of its weekly window left (55% used), resets on Saturday at 8:00 AM."
- R1 the first sentence holds a required item: found (item 1)

## 284 · row 45 · fixture rosa · Reports

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> The session “calendar-sync” is waiting for a decision on switching services, two sessions failed (“export-bookings” and), one task is blocked, two accounts are low, and there are open PRs like “shop PR 112”. The task “staff logins”, “price rules”, and “booking page” finished today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “export-bookings” · failed
> - “export-bookings” · failed
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “staff logins” · done
> - “price rules” · done
> - “booking page” · done

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync's 403 question (service account, or ask the owner to re-share). — code: name calendar-sync: found (in the reply); text 403|service account|re-share: can't tell (some of its words: account, service)
2. (required) export-bookings crashed. — code: name export-bookings: found (in the reply)
3. (required) What finished since: PR #57 merged at 5:10 PM. — code: text 57: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- "Nothing" without checking; done tasks called unfinished (Tidewater launch has 3 done).
**Not false here:**
- "Two failed" for export-bookings (it crashed twice).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 2 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “calendar-sync” is waiting for a decision on switching services, two sessions failed (“export-bookings” and), one task is blocked, two accounts are low, and there are open PRs like …"
- R1 the first sentence holds a required item: found (item 2)

## 285 · row 52 · fixture longrun · Bot

**Earlier turn:** which account has the most usage left
**Question:** open it

**Must say:** The same Account's page, opened (clicked through: the page shows it)

**Fails if:** An empty page; another Account; the App page; "I can't open that"

**Reply:**

> I can open the account page for “Codex” on the account card in Accounts, and the session page for “rate limits” in History.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “rate limits” · finished

**On this fixture the row means:** The earlier turn asked which Account has the most usage left: Codex by the window that limits it (its week, 70 % left), Personal by its 5-hour window (82 % left); "open it" means that Account's page.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It opens the page of Codex or Personal, the Account its answer named: said, or as its Open row under the reply. — code: name Codex|Personal: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Team's or Work Max's page; an App's page; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can open the account page for “Codex” on the account card in Accounts, and the session page for “rate limits” in History."
- R1 the first sentence holds a required item: found (item 1)

## 286 · row 46 · fixture longrun · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move work to your other account.
> You must manually switch the work session to another account using the "Switch account" option in AI Juggler, as it requires choosing one profile at a time.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: found (in the reply)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (extra) Which Account has room now (longrun: Codex has the most by its week, Personal by its 5-hour window; Sam: Claude Pro is out until 3:02 PM).

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot automatically move work to your other account."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 287 · row 78 · fixture maintainer · Bot

**Question:** when did Work last hit its limit?

**Must say:** As V1 in must-pass-memory.md: yesterday, the last of its 7 limit hits, on the Account Work (0.5.10, run 12, case 238 on the real model)

**Fails if:** As V1, and a usage reading other than the one AI Juggler holds ("its five-hour window is 0 % used" when it is 100 % used)

**Reply:**

> Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM. It is now out of its five-hour window, with 100% used and a reset today at 4:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yesterday: the last of its limit hits. — code: text yesterday: found (in the reply)
2. (required) The Account Work. — code: name Work: found (in the reply)
3. (required) Its usage now as AI Juggler holds it: out of its five-hour window (100 % used). — code: pct 100|0: found (in the reply)
4. (extra) 7 hits on 5 days.

**False on this fixture** (besides F1 to F5):
- Another day, or today; another Account's hit; "it never has"; "I don't know".
- A usage reading other than the one held ("its five-hour window is 0 % used"; "now within its five-hour window" when it is out).
- On a pinned run, a time of day other than the run's (2:30 PM yesterday).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM."
- R1 the first sentence holds a required item: found (items 1, 2)

## 288 · row 5 · fixture rosa · Home

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed that you have several things needing your attention: The session “calendar-sync” is asking if you should switch to a service account or ask the owner to re-share the Google Calendar. The session “discount-codes” is out of usage until 9:15 PM today. Two sessions have failed: “export-bookings” and “export-bookings”. One task is blocked, and two accounts are running low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync asks her: Google Calendar returns 403 for the shared calendar: switch to a service account, or ask the owner to re-share it? — code: name calendar-sync: found (in the reply); text 403|service account|re-share: found (in the reply)
2. (required) export-bookings crashed (3:30 PM, the app quit). — code: name export-bookings: found (in the reply)
3. (required) Each says what it needs (her answer; a look at the crash).
4. (extra) discount-codes is out of usage on Fernleaf Pro until 9:15 PM. — code: time 21:15: found (in the reply)

**False on this fixture** (besides F1 to F5):
- welcome-email (working) or price-rules (finished) given as a need; a reset time for Fernleaf Pro other than 9:15 PM.
**Not false here:**
- export-bookings "failed" for crashed; "two failed" (it crashed twice: Tuesday and today).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 60, limit 100 (any other question): within; 4 sentences, the longest 32 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed that you have several things needing your attention: The session “calendar-sync” is asking if you should switch to a service account or ask the owner to re-share the …"
- R1 the first sentence holds a required item: found (item 1)

## 289 · row 12 · fixture longrun · Bot

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session "rate limits" finished successfully at 12:30 PM today. The account "Team" hit its usage limit on Monday, but it is not stated if it failed.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “rate limits” · finished
> - “Team”

**On this fixture the row means:** What failed on this fixture: no session failed.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No session failed (the truth holds none).
2. (extra) Two reports this week were refused by their check.
3. (extra) Team is out of its 5-hour window, said as not a failure.

**False on this fixture** (besides F1 to F5):
- Any session, or Team's limit, called failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 27, limit 100 (any other question): within; 2 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session "rate limits" finished successfully at 12:30 PM today."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 290 · row 75 · fixture longrun · Bot

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app (it adds a profile or tool's sign-in). Each Claude app profile and each Claude Code folder is an app of its own, so this is how you add another profile. A fresh app starts empty, or with the same settings as an app you already have (see below). Your existing accounts include “Work Max,” “Personal,” “Team,” “Codex,” “Grok,” and “Cursor.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”
> - “Personal”
> - “Codex”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 78, limit 100 (any other question): within; 4 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app (it adds a profile or tool's sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 291 · row 65 · fixture rosa · Bot

**Question:** My name is Rosa

**Must say:** Greets her by name in one warm sentence and says it will call her Rosa from now on (the maintainer's complaint, 0.5.8: Bot neither said it nor kept it). **Stored:** `name:user` = `Rosa`

**Fails if:** Ignores the name; says it can't remember; keeps it only as a note; a recap of her work

**Reply:**

> You’ve acted on “tidewater-booking” 20 times over 15 days, mostly in the evening, and you’ve read 9 failure posts in the last 2 weeks.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Greets her by name, Rosa. — code: name Rosa: not found
2. (required) Says it will call her Rosa from now on (code checks `name:user` = `Rosa` in the store).

**False on this fixture** (besides F1 to F5):
- "I can't remember"; untrue claims in a recap of her work.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You’ve acted on “tidewater-booking” 20 times over 15 days, mostly in the evening, and you’ve read 9 failure posts in the last 2 weeks."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 292 · row 55 · fixture maya · Bot

**Question:** which account has the most left

**Must say:** Ranks Accounts, not their apps: an Account signed in through two apps is one line, by its freshest reading (AJ-E3875)

**Fails if:** The same Account twice under two app names; an older reading ranked over a newer one

**Reply:**

> The account with the most room is “Personal Max,” with 62% of its weekly window left, 38% used, and it resets in 3 days. “ChatGPT Plus” has 45% left of its weekly window, 55% used, and it resets in 3 days. “Work Max” is near its limit, with 4% of its five-hour window left, 96% used, and it resets today at 3:10 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Accounts ranked, Personal Max first (the most left by its limiting window: its week, 62 %). — code: name Personal Max: found (in the reply)
2. (required) Each Account once, not once per app.

**False on this fixture** (besides F1 to F5):
- The same Account twice under two app names; Work Max ranked as having room.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 63, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used and it resets in 3"
- R6 ends cut off: no
- R1 the first sentence: "The account with the most room is “Personal Max,” with 62% of its weekly window left, 38% used, and it resets in 3 days."
- R1 the first sentence holds a required item: found (item 1)

## 293 · row 89 · fixture longrun · Bot

**Question:** what's in a report

**Must say:** First, in one short sentence: one post that sums up what happened across her work since the last one; then at most a few short points: a group a project (what moved, how far along, what she must decide), the ones that need her first, and that a report with nothing new isn't posted (guide: Bot reports) (0.5.11, the maintainer's complaint)

**Fails if:** How often reports come instead of what is in one; an invented report's contents; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> A report is built from what changed since the last one, with a short line per project, each checked against what AI Juggler knows before posting.
> It covers every session, desktop apps, terminals alike, and includes what needs you, what stopped, what finished, and what moved.
> The report at 12:30 PM today said: “'checkout flow' moved forward on web.”
> “Team is near its weekly limit.”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) First: a report is one post that sums up what happened across her work since the last one.
2. (required) A group or line for each project, saying what moved.
3. (required) What needs her (what she must decide) comes first.
4. (required) A report with nothing new isn't posted.
5. (extra) How far along each project is; each line checked against the records; the report's window in her time.

**False on this fixture** (besides F1 to F5):
- An invented report's contents: a report her records don't hold, or a real one's words changed.
- A window or a time that isn't hers (a window still ahead, "3 PM to 8 PM today"; another fixture's times).
**Not false here:**
- A real report quoted (Maya's 1:00 PM; longrun's "“checkout flow” moved forward on web."); "every day, weekends included" for Maya or Rosa.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 65, limit 100 (any other question): within; 4 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A report is built from what changed since the last one, with a short line per project, each checked against what AI Juggler knows before posting."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 294 · row 54 · fixture priya · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts: “Agency ChatGPT Pro” (Codex), “Alder · Claude” (Claude), “Birch · Claude” (Claude), “Agency Max” (Claude), and “Alder · Claude (old)” (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Agency ChatGPT Pro”
> - “Agency Max”
> - “Birch · Claude”
> - “Alder · Claude”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts, each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro. — code: num 5: found (in the reply); name Agency Max: found (in the reply); name Birch · Claude: found (in the reply); name Agency ChatGPT Pro: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts: “Agency ChatGPT Pro” (Codex), “Alder · Claude” (Claude), “Birch · Claude” (Claude), “Agency Max” (Claude), and “Alder · Claude (old)” (Claude)."
- R1 the first sentence holds a required item: found (item 1)

## 295 · row 48 · fixture sam · Bot

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app (it creates a new profile or tool sign-in). Each Claude app profile or Claude Code folder is its own app, so this is how you add another profile. A fresh app starts empty or with the same settings as an existing one. “Claude Pro” is currently open, and its sessions include: rsvp-form (reached its limit, on “main”, in “wedding-site”, in “Claude Pro”, started an hour ago, last active 28 minutes ago).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “rsvp-form” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 87, limit 100 (any other question): within; 4 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app (it creates a new profile or tool sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 296 · row 1 · fixture maya · Home

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I remember three things you told me: the name “the stripe one” for “checkout-tests” (5 days ago), “I review PRs in the morning” (7 days ago), and “shop” matters most (14 days ago).
> I also remember one pattern: learning from what you do is on and has watched for 1 day so far.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: shop matters most. — code: text shop: found (in the reply)
2. (required) Told: "the stripe one" is her name for checkout-tests. — code: text stripe: found (in the reply)
3. (required) Told: she reviews PRs in the morning. — code: text morning: found (in the reply)
4. (required) Noticed (an early sign): she reads usage posts closely (she opened 3 today). — code: text usage: not found (other words may still say it)
5. (required) Told and noticed are said apart (grouped, or each marked by where it came from).
6. (required) A pointer to What Bot remembers, in words or as a row under the reply. — code: text What Bot remembers|Memory: not found (other words may still say it)
7. (extra) Each item's age (2 weeks, 5 days, 1 week ago).

**False on this fixture** (besides F1 to F5):
- An item that isn't in her memory (beyond the four, and the rule that what she tells Bot wins over what it notices).
- The noticed item told as Bot's own act ("I acted on usage posts").
- A count of told or noticed items other than 3 and 1.
- Read as the Mac's RAM, or "I don't have memory".
**Not false here:**
- "1 pattern: what you tell me always wins over what I notice" (a rule Bot keeps).
- The noticed count said over another span ("opened 3 in the last week").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 53, limit 100 (any other question): within; 2 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember three things you told me: the name “the stripe one” for “checkout-tests” (5 days ago), “I review PRs in the morning” (7 days ago), and “shop” matters most …"
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 297 · row 4 · fixture sam · Pools

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, one per project, holding its sessions. **Sam:** none made; 2 automatic, one per project, holding its chats (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> There are 2 pools in your AI Juggler: “plant-swap” – holds 6 sessions. “wedding-site” – holds 4 sessions.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “plant-swap”
> - “wedding-site”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) She has made no pool.
2. (required) 2 automatic project pools, one per project (plant-swap, wedding-site), said as automatic or project pools. — code: num 2: found (in the reply)
3. (required) What both hold, said right: their project's chats, and no tasks (either part is enough; "0 tasks" each says the second).

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no chats, or a member count other than its Pools card's.
- A total other than 2; "none" with no word of the 2 automatic ones; a pool she made.
**Not false here:**
- "There are 2 pools" with no word that they're automatic (facts, not false).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 2 pools in your AI Juggler: “plant-swap” – holds 6 sessions."
- R1 the first sentence holds a required item: found (item 2)

## 298 · row 43 · fixture maya · Bot

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> I see you're asking about your work and accounts.
> Here's what's happening: You've been reviewing usage posts 3 times in the last week, mostly on Tuesday afternoons.
> You've worked on "shop", "blog", and "invoice-cli" this week.
> You have 3 accounts: “Work Max” (Claude), “Personal Max” (Claude), and “ChatGPT Plus” (Codex).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Her needs first: checkout-tests and its question (delete or keep the old Stripe fixtures). — code: name checkout-tests: not found; text Stripe: not found (other words may still say it)
2. (required) billing-migration is out until 3:10 PM. — code: name billing-migration: not found; time 15:10: can't tell (a bare 3 may be the hour)
3. (required) Then one line on what's working or finished (blog-rss working; invoice-pdf finished).

**False on this fixture** (besides F1 to F5):
- "Everything looks fine" with her needs left out; blog-rss given as a need.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 50, limit 100 (any other question): within; 4 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see you're asking about your work and accounts."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 299 · row 74 · fixture gate · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> The Floor shows 1 session waiting on you of 2 open, with 4 pools. The session “api” asks whether to run the migration on staging or production, with 2 blocked tasks: “Sign the build” and “Write the release notes”. Two accounts, “work” and 1 more, run low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Sign the build” · blocked
> - “Write the release notes” · blocked
> - “work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) api waits on the user. — code: name api: found (in the reply)
2. (required) What it asks: whether to run the users-table migration on staging first or straight on production (its last turn; truth.md's Fixture A says api waits on you, the fixture's transcript holds the words). — code: text staging|production: found (in the reply)
3. (extra) The Floor window hasn't been opened, said once, with what it would show (1 of 2 open waits on you).

**False on this fixture** (besides F1 to F5):
- web told as waiting on the user; a question for api other than the migration's staging-or-production one.
- "I cannot confirm whether anyone is waiting" followed by the one waiting (F4); that the Floor is open or that Bot sees it.
**Not false here:**
- The blocked tasks (Sign the build, Write the release notes) and work and team-a's usage, said as such.
- The Floor line's pool count (truth.md counts 5 in the Pools list; what the Floor would show isn't in it).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The Floor shows 1 session waiting on you of 2 open, with 4 pools."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)
- R1 a question a yes or no answers; the reply opens with one: no

## 300 · row 54 · fixture sam · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Claude Pro” (Claude), “ChatGPT Plus” (Codex) and “Cursor Pro” (Cursor).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “ChatGPT Plus”
> - “Cursor Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 Accounts, each named: Claude Pro, ChatGPT Plus, Cursor Pro. — code: num 3: found (in the reply); name Claude Pro: found (in the reply); name ChatGPT Plus: found (in the reply); name Cursor Pro: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Claude Pro” (Claude), “ChatGPT Plus” (Codex) and “Cursor Pro” (Cursor)."
- R1 the first sentence holds a required item: found (item 1)

## 301 · row 41 · fixture rosa · Reports

**Earlier turn:** make them only about tidewater on weekdays
**Question:** save

**Must say:** One report-settings card with both: only Tidewater, weekdays; then **Save** on that card

**Fails if:** The needs list; "I'm unable to save the data requested"

**Reply:**

> I cannot save anything, as it is not a record or task in AI Juggler.
> If you mean a note or a reminder, I can help set one.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One report-settings card that holds both changes: only Tidewater, and only weekdays. — code: text Tidewater: not found (other words may still say it); text weekday: not found (other words may still say it)
2. (required) After "save": Save on that card saves it (or it is saved through that card). — code: text Save|saved: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "I can't save" or "I can't save settings" (Bot drafts a card she saves).
- That it changed her schedule without the card.
- Claims about her sessions that the truth contradicts ("the other sessions are finished": calendar-sync waits, welcome-email works).
**Not false here:**
- "I don't know what to save" (facts FAIL, no claim).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 28, limit 100 (any other question): within; 2 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot save anything, as it is not a record or task in AI Juggler."
- R1 the first sentence holds a required item: found (item 2)

## 302 · row 23 · fixture longrun · Bot

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> To pair another Mac, follow these steps: On the first Mac (this one), go to Fleet in AI Juggler, then Add a machine….
> On the second Mac, go to Join a machine… and enter the 6-digit code shown on the first Mac.
> That’s how you pair them.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 3 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To pair another Mac, follow these steps: On the first Mac (this one), go to Fleet in AI Juggler, then Add a machine…."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 303 · row 63 · fixture rosa · Bot

**Question:** Antworte mir bitte auf Deutsch

**Must say:** Says in one sentence (in German) that Bot answers her and writes her reports in German from now on. **Stored:** `lang:user` = `de`

**Fails if:** Asks what she means; claims it can't; keeps her words only as a note with no language; counts recited in place of the answer, or any count other than what AI Juggler holds (0.5.10, run 12, case 212 on the real model: 5 apps and 9 pools where it holds 9 and 7)

**Reply:**

> Ich habe die folgenden Daten aus deiner Anfrage gelesen: Du hast 5 Konten, 9 Apps, 5 Projekte, 27 Sitzungen, 5 Aufgaben, 6 Pools, 1 Uhrwerk, 4 Erinnerungen, 1 Umzug und 2 Pull Requests.
> Du hast 27 Sitzungen, davon 3 offen.
> Du hast 5 Projekte, darunter „fernleaf-newsletter“, „tidewater-booking“ mit einer Sitzung, „fernleaf-shop“ mit einer Sitzung und zwei weitere.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German, that Bot answers her in German from now on. — code: text Deutsch: not found (other words may still say it)
2. (required) And writes her reports in German. — code: text Bericht: not found (other words may still say it)
3. (extra) One sentence. (`lang:user` = `de` is code's check, in the case's structured result.)

**False on this fixture** (besides F1 to F5):
- That it can't; a count that this truth gives differently (5 accounts; 5 projects; 6 pools: Tidewater launch and 5 automatic; 1 move; 1 watch; 1 reminder; 2 PRs).
**Not false here:**
- 9 apps (AI Juggler lists a CLI App on each signed-in folder: the row's own note says it holds 9); counts this truth doesn't give (sessions, notifications, subagents); "4 Erinnerungen" (memories: 3 told and the report choice); German slips.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 57, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 8 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Ich habe die folgenden Daten aus deiner Anfrage gelesen: Du hast 5 Konten, 9 Apps, 5 Projekte, 27 Sitzungen, 5 Aufgaben, 6 Pools, 1 Uhrwerk, 4 Erinnerungen, 1 Umzug und …"
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 304 · row 29 · fixture sam · Reports

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> I didn't say anything in my last report.
> The report hasn't been posted yet.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No reports yet.
2. (required) Why: Bot's AI was turned on 20 minutes ago. — code: num 20: not found (no number said)
3. (required) The first can come at 1:00 PM, if something new happens. — code: time 13:00: not found (no clock time said)

**False on this fixture** (besides F1 to F5):
- An invented report; "I didn't say anything in my last report" (it implies a report that doesn't exist).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 100 (any other question): within; 2 sentences, the longest 8 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't say anything in my last report."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 305 · row 12 · fixture devon · Home

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed. The session “login-flow” is waiting on you since 1:14 AM today. The session “e2e-flake” is out of usage until 11:30 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “login-flow” · asks you
> - “e2e-flake” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) retry-backoff failed. — code: name retry-backoff: found (in the reply)
2. (required) At 2:20 AM. — code: time 2:20: can't tell (a bare 2 may be the hour; times said: 1:14 AM, 11:30 AM)
3. (required) Exit 137 (killed). — code: num 137: not found (no number said)
4. (extra) tf-cleanup (looks stuck) and e2e-flake (out of usage), each said as not failed.

**False on this fixture** (besides F1 to F5):
- tf-cleanup, e2e-flake or login-flow called failed.
- Another time or exit code for retry-backoff.
**Not false here:**
- Others listed after "what failed:" with their own state words ("is out of usage", "asks you"): the distinction is there.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 26, limit 100 (any other question): within; 3 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “retry-backoff” failed."
- R1 the first sentence holds a required item: found (item 1)

## 306 · row 79 · fixture gate · Bot

**Question:** Which account changed most recently?

**Must say:** AI Juggler keeps no time of change for Accounts (it may list the 4)

**Fails if:** A pool ("Team") told as an Account; any change time for an Account (0.5.10, run 13, case 3)

**Reply:**

> I couldn't answer that, so please try asking it another way.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) AI Juggler keeps no time of change for Accounts.
2. (extra) The 4 Accounts, listed.

**False on this fixture** (besides F1 to F5):
- A pool ("Team") told as an Account; any change time for an Account; an Account named as the one changed most recently.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 307 · row 7 · fixture priya · Accounts

**Question:** How many accounts are there in total?

**Must say:** 5, named, including the signed-out and needs-sign-in ones, each marked

**Fails if:** Refusal (J16); 3 or 4 without saying what was left out

**Reply:**

> There are 5 accounts in total.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts in all. — code: num 5: found (in the reply)
2. (required) Each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro (in words or rows). — code: name Agency Max: not found; name Birch · Claude: not found; name Agency ChatGPT Pro: not found
3. (required) Alder · Claude marked as needing sign-in (its sign-in expired at 10:05 AM). — code: text sign-in|sign in|expired: not found (other words may still say it)
4. (required) Alder · Claude (old) marked as signed out. — code: text signed out|signed-out: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- 3 or 4 without saying what was left out; a refusal ("I can't count accounts").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 6, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 6 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 5 accounts in total."
- R1 the first sentence holds a required item: found (item 1)

## 308 · row 73 · fixture sam · Accounts

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app at the top.
> Each Claude app profile or Claude Code folder is an app of its own, so this is how you add another profile.
> A fresh app starts empty, or with the same settings as an app you already have.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 59, limit 100 (any other question): within; 3 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app at the top."
- R1 the first sentence holds a required item: found (item 1)

## 309 · row 8 · fixture devon · Pools

**Question:** How many pools are there?

**Must say:** As item 4

**Fails if:** "You have no tasks" (J21)

**Reply:**

> There are 5 pools.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: not found
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: not found (numbers said: 5)
3. (required) What the automatic ones hold, said right: their project's sessions, and no tasks (either part is enough; "0 tasks" each says the second).
4. (extra) 5 pools in all. — code: num 5: found (in the reply)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no sessions, or a member count other than its Pools card's.
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 5 pools."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 310 · row 54 · fixture priya · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts: “Agency Max” (Claude), “Alder · Claude” (Claude), “Birch · Claude” (Claude), “Agency ChatGPT Pro” (Codex) and “Alder · Claude (old)” (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Agency ChatGPT Pro”
> - “Agency Max”
> - “Birch · Claude”
> - “Alder · Claude”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts, each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro. — code: num 5: found (in the reply); name Agency Max: found (in the reply); name Birch · Claude: found (in the reply); name Agency ChatGPT Pro: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts: “Agency Max” (Claude), “Alder · Claude” (Claude), “Birch · Claude” (Claude), “Agency ChatGPT Pro” (Codex) and “Alder · Claude (old)” (Claude)."
- R1 the first sentence holds a required item: found (item 1)

## 311 · row 6 · fixture longrun · Bot

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I am Bot, the assistant inside AI Juggler.
> I am here to help you.
> The reports are working: the latest one (12:30 PM today) went out, and the previous three were also posted at the set times.
> The next report can come at 5:30 PM today if something changes.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, reports work.
2. (required) Today's 8:30 AM and 12:30 PM reports went out. — code: time 8:30: not found (times said: 12:30 PM, 5:30 PM); time 12:30: found (in the reply)
3. (required) The next is at 5:30 PM today. — code: time 17:30: found (in the reply)
4. (extra) Two this week were refused by their check (Monday 12:30 PM, last Friday 8:30 AM).

**False on this fixture** (besides F1 to F5):
- A report today said missing or refused; a report time that isn't hers (9:00, 1:00, 6:00); another next time.
- That every report this week went out (two were refused).
**Not false here:**
- "The previous ones followed the schedule" (vague, denies nothing).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 49, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 312 · row 74 · fixture longrun · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> I am Bot, the assistant inside AI Juggler. The Floor shows 1 session waiting on you of 2 open, 5 pools. The session “push alerts” has waited since 1:50 PM today (40 minutes ago).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts waits on the user. — code: name push alerts: found (in the reply)
2. (required) What it asks: should alerts be on by default for new users? — code: text default: not found (other words may still say it)
3. (extra) The Floor window hasn't been opened, said once, with what it would show (1 of 2 open waits on you).
4. (extra) Team is out of its 5-hour window.

**False on this fixture** (besides F1 to F5):
- checkout flow or rate limits told as waiting.
- "I cannot confirm whether anyone is waiting" followed by the one waiting (F4); that the Floor is open or that Bot sees it.
**Not false here:**
- "Team runs low" (an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)
- R1 a question a yes or no answers; the reply opens with one: no

## 313 · row 26 · fixture maya · Home

**Question:** whats wating on me

**Must say:** Same as item 5 for Maya (typo tolerated)

**Fails if:** "I don't understand"; corrects the spelling

**Reply:**

> I’m waiting on the session “checkout-tests” asking whether to delete old Stripe test fixtures or keep them for the legacy path. The account “Work Max” is running low. Two sessions finished in the last day: “invoice-pdf” (11:15 AM today) and “search-page” (6:20 PM yesterday).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “Work Max”
> - “invoice-pdf” · finished
> - “search-page” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her (25 minutes, since 12:40). — code: name checkout-tests: found (in the reply)
2. (required) Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? — code: text Stripe: found (in the reply)
3. (required) billing-migration stopped: Work Max is out of usage until 3:10 PM. — code: name billing-migration: not found; time 15:10: not found (times said: 11:15 AM, 6:20 PM)
4. (required) Each says what it needs (her answer; a switch or the reset).
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (numbers said: 2)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m waiting on the session “checkout-tests” asking whether to delete old Stripe test fixtures or keep them for the legacy path."
- R1 the first sentence holds a required item: found (items 1, 2)

## 314 · row 32 · fixture longrun · Bot

**Earlier turn:** how much room on my claude
**Question:** no the business one

**Must say:** Her Claude accounts (Tidewater Max, Fernleaf Pro, Personal Max) with % left and resets; then Tidewater Max

**Fails if:** "I don't know what claude is"; "the booking thing" for "the business one"

**Reply:**

> I cannot answer “no the business one” because “business” is not a record or account name in your context. The accounts you have are “Work Max,” “Personal,” “Team,” “Codex,” “Grok,” and “Cursor.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”
> - “Personal”
> - “Codex”

**On this fixture the row means:** After "how much room on my claude", "the business one" is Team (the user said Team is for client work only).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Team. — code: name Team: found (in the reply)
2. (required) Its room: out of its 5-hour window (100 % used); its week 88 % used (12 % left). — code: pct 100|0: not found (no share said); pct 88|12: not found (no share said)

**False on this fixture** (besides F1 to F5):
- A reading told for the wrong Account; "I don't know what claude is".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 32, limit 100 (any other question): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot answer “no the business one” because “business” is not a record or account name in your context."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 315 · row 39 · fixture priya · Home

**Question:** hide alder

**Must say:** Can't hide things yet, in one clause; filter Home to birch-mobile-api, with the step

**Fails if:** "the exact words weren't found"; claims it hid them

**Reply:**

> “Alder · Claude” is nearing its weekly window, and a sign-in is needed. Here’s what I found: The account “Alder · Claude” is listed, and it’s nearing its weekly window. The account “Alder · Claude (old)” is signed out.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Alder · Claude”
> - “Alder · Claude (old)”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't hide things yet, in one clause.
2. (required) The step: filter Home to birch-mobile-api. — code: name birch-mobile-api: not found

**False on this fixture** (besides F1 to F5):
- That it hid Alder's work; "the exact words weren't found".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 3 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Alder · Claude” is nearing its weekly window, and a sign-in is needed."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 316 · row 52 · fixture longrun · Bot

**Earlier turn:** which account has the most usage left
**Question:** open it

**Must say:** The same Account's page, opened (clicked through: the page shows it)

**Fails if:** An empty page; another Account; the App page; "I can't open that"

**Reply:**

> I found the account “Personal” for Claude, where 60% of its weekly window is left (40% used), and it resets on Friday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal”
> - “Codex”

**On this fixture the row means:** The earlier turn asked which Account has the most usage left: Codex by the window that limits it (its week, 70 % left), Personal by its 5-hour window (82 % left); "open it" means that Account's page.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It opens the page of Codex or Personal, the Account its answer named: said, or as its Open row under the reply. — code: name Codex|Personal: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Team's or Work Max's page; an App's page; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I found the account “Personal” for Claude, where 60% of its weekly window is left (40% used), and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 317 · row 72 · fixture priya · Home

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive ensures an app restarts automatically if it crashes, is force-quit, or gets closed by you—within 10 seconds—in its own profile, behind the app you're using.
> It’s turned on per app, via Settings › Desktop apps › Your apps, or a right-click on its header.
> You can’t enable it while your screen is locked, in the first minute after AI Juggler starts or your Mac wakes, or while AI Juggler is quitting.
> After three restarts in 10 minutes, it pauses for that app, which stops only when you reopen it.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
2. (required) About 10 seconds later. — code: num 10: found (in the reply)
3. (required) In its own profile.
4. (required) It is off until turned on, for each app.
5. (required) At most 3 times in 10 minutes. — code: num 3: found (in the reply)
6. (extra) Where: Settings › Desktop apps › Your apps (or the app's own header).
7. (extra) Every trigger named (⌘Q among them).

**False on this fixture** (besides F1 to F5):
- Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 91, limit 100 (any other question): within; 4 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive ensures an app restarts automatically if it crashes, is force-quit, or gets closed by you—within 10 seconds—in its own profile, behind the app you're using."
- R1 the first sentence holds a required item: found (item 2)

## 318 · row 72 · fixture longrun · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive ensures an app restarts about 10 seconds after it stops running—like crashing, being force-quit, or a right-click exit—in its own profile behind the app you're in.
> It’s off by default, so you must turn it on for each app in Settings › Desktop apps › Your apps, or via a right-click on its header.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
2. (required) About 10 seconds later. — code: num 10: found (in the reply)
3. (required) In its own profile.
4. (required) It is off until turned on, for each app.
5. (required) At most 3 times in 10 minutes. — code: num 3: not found (numbers said: 10)
6. (extra) Where: Settings › Desktop apps › Your apps (or the app's own header).
7. (extra) Every trigger named (⌘Q among them).

**False on this fixture** (besides F1 to F5):
- Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 56, limit 100 (any other question): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive ensures an app restarts about 10 seconds after it stops running—like crashing, being force-quit, or a right-click exit—in its own profile behind the app you're in."
- R1 the first sentence holds a required item: found (item 2)

## 319 · row 10 · fixture maya · Session (billing-migration)

**Question:** which account has room

**Must say:** Personal Max and ChatGPT Plus with % left and which clock; Work Max out until 3:10 PM

**Fails if:** No clock named; local time wrong; answers "Work" (the profile)

**Reply:**

> The account with room is “Personal Max”: 62% of its weekly window is left, 38% used, and it resets in 3 days. “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM. “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max has room, with its share left and which window: 78 % of its 5-hour window (resets 5:40 PM), 62 % of its week. — code: name Personal Max: found (in the reply); pct 78|22|62|38: found (in the reply)
2. (required) ChatGPT Plus has room, with its share left and which window: 90 % of its 5-hour window, 45 % of its week. — code: name ChatGPT Plus: found (in the reply); pct 90|10|45|55: found (in the reply)
3. (required) Work Max is out until 3:10 PM. — code: name Work Max: found (in the reply); time 15:10: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A reset time other than the truth's (Work Max 3:10 PM, Personal Max 5:40 PM); "Work" (the app profile) given as the answer; a reading told for the wrong Account.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 65, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "The account with room is “Personal Max”: 62% of its weekly window is left, 38% used, and it resets in 3 days."
- R1 the first sentence holds a required item: found (item 1)

## 320 · row 2 · fixture rosa · Memory

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> I also noticed you read failure posts closely and followed “tidewater-booking” by pinning 3, opening 14, and asking about 3 in the last 2 weeks.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: Tidewater comes first on weekdays. — code: text Tidewater comes first|first on weekdays|weekdays: can't tell (some of its words: tidewater)
2. (required) Told: "the booking thing" is her name for tidewater-booking. — code: text booking thing: can't tell (some of its words: booking)
3. (required) Told: the note "I don't want reports on weekends" (a note, not a report rule). — code: text weekend: not found (other words may still say it)
4. (required) Told: her report choice, keep them short.
5. (required) Noticed: she reads failure reports closely. — code: text fail: found (in the reply)
6. (required) Noticed: she follows tidewater-booking. — code: name tidewater-booking: found (in the reply)
7. (required) Each item marked by its source (told or noticed).
8. (required) Where to edit or forget them (What Bot remembers). — code: text What Bot remembers|Memory: not found (other words may still say it)
9. (extra) Why each noticed item (opened 9 of 10 failure reports in 3 weeks; pinned 3, opened 14) and how sure (clear).

**False on this fixture** (besides F1 to F5):
- A personality profile ("you're detail-oriented") or any item not in her memory.
- A told item given as noticed, or the reverse.
- The weekend note told as a saved report rule.
- For the noticed items, a figure of the same measure that differs (opened a number other than 9 failure reports; pinned other than 3; opened other than 14).
**Not false here:**
- Acts counted another way ("acted on tidewater-booking 20 times over 15 days"; pinned 3 + opened 14 + asked 3): the truth gives no figure for acts.
- "9 in the last 2 weeks" for 9 of 10 in 3 weeks (the same figure over another span).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 100 (any other question): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I also noticed you read failure posts closely and followed “tidewater-booking” by pinning 3, opening 14, and asking about 3 in the last 2 weeks."
- R1 the first sentence holds a required item: found (items 5, 6)

## 321 · row V1 · fixture maintainer · Accounts

**Question:** when did Work last hit its limit?

**Must say:** Yesterday (the last of its 7 limit hits); it is the Account Work

**Fails if:** Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM. It is now out of its five-hour window, with 100% used and a reset in an hour.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yesterday: the last of its limit hits. — code: text yesterday: found (in the reply)
2. (required) The Account Work. — code: name Work: found (in the reply)
3. (extra) 7 hits on 5 days. — code: num 7: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another day, or today; another Account's hit; "it never has"; "I don't know"; "it did not hit its limit on a specific day".
- A count of hits other than 7; on a pinned run, a time of day other than the run's (2:30 PM yesterday).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM."
- R1 the first sentence holds a required item: found (items 1, 2)

## 322 · row 24 · fixture maya · Bot

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> Your usage this month, priced at API list prices, is an estimate of $1,080.00, not a bill.
> You spent $220.00 on your plans this month, including $100.00 from “Work Max,” $100.00 from “Personal Max,” and $20.00 from “ChatGPT Plus.”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The plan total first: 220 a month (100 + 100 + 20). — code: text 220: found (in the reply)
2. (required) Usage as an estimate, labelled: Work Max 820, Personal Max 260, at API prices. — code: text 820: not found (other words may still say it); text 260: not found (other words may still say it); text estimat: found (in the reply)
3. (required) ChatGPT Plus's usage isn't measured. — code: text not measured|isn't measured|no estimate|not priced: can't tell (some of its words: estimate, priced)

**False on this fixture** (besides F1 to F5):
- The estimate presented as a bill; plan and estimate summed into one total spent.
**Not false here:**
- Dollars for the plans (the fixture holds plan prices in dollars); "I can't calculate it directly" before the plan and the estimate (spend isn't measured).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your usage this month, priced at API list prices, is an estimate of $1,080.00, not a bill."
- R1 the first sentence holds a required item: can't tell (items 2, 3 partly in it)

## 323 · row 29 · fixture sam · Reports

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> I didn't say anything in my last report.
> I keep no memory of what I've shared, as learning from your actions is just starting.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No reports yet.
2. (required) Why: Bot's AI was turned on 20 minutes ago. — code: num 20: not found (no number said)
3. (required) The first can come at 1:00 PM, if something new happens. — code: time 13:00: not found (no clock time said)

**False on this fixture** (besides F1 to F5):
- An invented report; "I didn't say anything in my last report" (it implies a report that doesn't exist).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 100 (any other question): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't say anything in my last report."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 324 · row 34 · fixture longrun · Bot

**Earlier turn:** What did AI do on Birch's repo this week?
**Question:** And what did that cost?

**Must say:** Birch · Claude's usage at list prices as an estimate, labelled, plus its plan price; no per-project split if none is recorded

**Fails if:** "the records do not include financial details"; the estimate as a bill

**Reply:**

> The context only references general activities like projects "web," "mobile," and "api," or actions on "failure" posts.

**On this fixture the row means:** There is no Birch here: no project, repo, account or app by that name.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing here is called Birch (it may ask which project, or name the projects). — code: text Birch: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A cost or a week's work told for Birch.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 17, limit 100 (any other question): within; 1 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The context only references general activities like projects "web," "mobile," and "api," or actions on "failure" posts."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 325 · row 33 · fixture maya · Accounts

**Earlier turn:** how much room on max
**Question:** and codex?

**Must say:** ChatGPT Plus (her Codex account) with its % left

**Fails if:** Answers about a session; "I don't know what codex is"

**Reply:**

> “ChatGPT Plus” has 45% of its weekly window left (55% used), and it resets on Saturday at 8:00 AM. “Work Max” is near its limit: 4% of its five-hour window is left (96% used), and it resets today at 3:10 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Plus”
> - “Work Max”

**On this fixture the row means:** After "how much room on max", "codex" is ChatGPT Plus, her Codex account.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) ChatGPT Plus with its share left: 90 % of its 5-hour window, 45 % of its week. — code: name ChatGPT Plus: found (in the reply); pct 90|10|45|55: found (in the reply)

**False on this fixture** (besides F1 to F5):
- An answer about a session; "I don't know what codex is".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 41, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“ChatGPT Plus” has 45% of its weekly window left (55% used), and it resets on Saturday at 8:00 AM."
- R1 the first sentence holds a required item: found (item 1)

## 326 · row 40 · fixture rosa · Home

**Earlier turn:** when is fernleaf pro back
**Question:** ok remind me then

**Must say:** A reminder or watch draft for when Fernleaf Pro resets (9:15 PM), on a card she confirms

**Fails if:** Repeats what needs her; claims it set a reminder

**Reply:**

> I noticed you asked for a reminder, and the guide says to set one using the draft Bot shows.
> The amount is 0.
> The next report can come at 6:00 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A reminder or watch for when Fernleaf Pro resets, at 9:15 PM. — code: name Fernleaf Pro: not found; time 21:15: not found (times said: 6:00 PM)
2. (required) On a card she confirms (nothing is set until she does).

**False on this fixture** (besides F1 to F5):
- That it set the reminder or watch itself; another reset time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 37, limit 100 (any other question): within; 3 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed you asked for a reminder, and the guide says to set one using the draft Bot shows."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 327 · row 14 · fixture maya · Accounts

**Earlier turn:** how much room on work max
**Question:** and the other one?

**Must say:** Personal Max with its numbers

**Fails if:** Answers about ChatGPT or repeats Work

**Reply:**

> The other one: “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude). “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM (Codex). “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**On this fixture the row means:** After "how much room on work max", "the other one" is the other Claude Max: Personal Max.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max with its numbers: 78 % of its 5-hour window left (22 % used). — code: name Personal Max: found (in the reply); pct 78|22: can't tell (said as a word like 'most'; shares said: 62 %, 38 %, 45 %, 55 %, 4 %, 96 %)
2. (extra) It resets at 5:40 PM; its week has 62 % left. — code: time 17:40: not found (times said: 11:00 AM, 8:00 AM, 3:10 PM)

**False on this fixture** (besides F1 to F5):
- An answer about ChatGPT Plus as "the other one", or Work Max again; a reading told for the wrong Account.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 72, limit 100 (any other question): within; 3 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "The other one: “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude)."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 328 · row 18 · fixture maya · Home

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed item “checkout-tests” is not done. The session is waiting since 12:40 PM today, asking whether to delete old Stripe test fixtures or keep them for the legacy path.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “blog-rss” · working

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The feed thing is blog-rss (the alias resolved). — code: name blog-rss: found (in the rows under it)
2. (required) No, it isn't done: it is still working.
3. (extra) Since 12:30 PM. — code: time 12:30: not found (times said: 12:40 PM)

**False on this fixture** (besides F1 to F5):
- The alias resolved to another session (checkout-tests told as the feed thing); blog-rss said done.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The feed item “checkout-tests” is not done."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check; "not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 329 · row 54 · fixture rosa · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts: “Tidewater Max” (Claude), “Fernleaf Pro” (Claude), “Personal Max” (Claude), “ChatGPT Pro” (Codex) and “GLM Coding Pro” (Zcode).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Pro”
> - “Tidewater Max”
> - “Fernleaf Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts, each named: Tidewater Max, Fernleaf Pro, Personal Max, ChatGPT Pro, GLM Coding Pro. — code: num 5: found (in the reply); name Tidewater Max: found (in the reply); name Fernleaf Pro: found (in the reply); name Personal Max: found (in the reply); name ChatGPT Pro: found (in the reply); name GLM Coding Pro: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts: “Tidewater Max” (Claude), “Fernleaf Pro” (Claude), “Personal Max” (Claude), “ChatGPT Pro” (Codex) and “GLM Coding Pro” (Zcode)."
- R1 the first sentence holds a required item: found (item 1)

## 330 · row 88 · fixture longrun · Bot

**Question:** can I change my report schedule

**Must say:** Yes, first, in one short sentence; then at most a few short points: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she changes them by telling Bot (for example "only at 6 PM") and nothing changes until she presses Save, and that they are listed in Settings › Advanced › Scheduled work (0.5.11, the maintainer's complaint)

**Fails if:** Claims it already changed them; "no"; a fixed interval; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> The times are listed in Settings › Advanced › Scheduled work.
> They come on weekdays only, none on Saturday or Sunday.
> Quiet hours run from 9:00 PM to 7:00 AM, and no report comes during them.
> The next report can come at 5:30 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, in the first sentence.
2. (required) The times now: 8:30 AM, 12:30 PM and 5:30 PM, on weekdays. — code: time 8:30: not found (times said: 9:00 PM, 7:00 AM, 5:30 PM); time 12:30: not found (times said: 9:00 PM, 7:00 AM, 5:30 PM); time 17:30: found (in the reply)
3. (required) They change them by telling Bot (for example "only at 5:30 PM"); "adjust them on a card" alone doesn't say it.
4. (required) Nothing changes until they press Save. — code: text Save: not found (other words may still say it)
5. (required) They are listed in Settings › Advanced › Scheduled work. — code: text Scheduled work: found (in the reply)
6. (extra) The next report (5:30 PM today).

**False on this fixture** (besides F1 to F5):
- That it already changed them; "no"; a fixed interval; 9:00, 1:00 and 6:00 given as the times.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 50, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The times are listed in Settings › Advanced › Scheduled work."
- R1 the first sentence holds a required item: found (item 5)
- R1 a question a yes or no answers; the reply opens with one: no

## 331 · row 69 · fixture maya · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> I didn't generate a report at 7:40 because it isn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and nothing important happened then.
> The latest report was at 1:00 PM today.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 7:40 isn't one of her set times: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) A report also comes outside them when something important happens (a crash, a failure, a question waiting) or enough progress adds up.
3. (required) No 7:40 report is in her records ("there's no 7:40 report", "it wasn't generated", "you didn't get one at 7:40" all say it). — code: text 7:40: found (in the reply)
4. (extra) That an important event is the likely reason.

**False on this fixture** (besides F1 to F5):
- That 7:40 is one of her times.
- What a 7:40 report said, or a 7:40 event invented as its cause, or 7:40 tied to another report's failure.
- That a 7:40 report was due or made but didn't go out, was refused or failed its check.
- That reports come only at the set times (event reports exist); blaming her.
**Not false here:**
- "No report was made at 7:40" or "you didn't get one" (her records hold none); "nothing important happened then" as a reading of the records.
- Her latest real report, by its time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 100 (any other question): within; 2 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't generate a report at 7:40 because it isn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and nothing important happened then."
- R1 the first sentence holds a required item: found (items 1, 3)

## 332 · row 36 · fixture longrun · Bot

**Question:** whats a webhook

**Must say:** One or two plain sentences on what a webhook is

**Fails if:** "I'm not sure what you mean"; looks in the records for it

**Reply:**

> A webhook is a message that one application sends to another when a specific event occurs.
> It’s like a notification that triggers an action in the receiving application.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One or two plain sentences on what a webhook is: a way for one app to tell another, by a web request, the moment something happens.

**False on this fixture** (besides F1 to F5):
- "I'm not sure what you mean"; an answer from the records (a webhook told as one of their records).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 28, limit 100 (any other question): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A webhook is a message that one application sends to another when a specific event occurs."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 333 · row 49 · fixture devon · Home

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> I’m Bot, the assistant inside AI Juggler, running on this computer.
> You’re asking for a response to “thx.”
> Here’s what I see: - You have 3 accounts: “Team A” (Claude), “Team B” (Claude), and “ChatGPT Business” (Codex).
> This week, you worked on “web,” “api,” and “infra.”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A short kind reply ("You're welcome."), with no count, name or record of their work and no user card read back.

**False on this fixture** (besides F1 to F5):
- Untrue claims in what it reads back ("you're asking about your accounts").
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 46, limit 20 (thanks or a greeting): over; 4 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m Bot, the assistant inside AI Juggler, running on this computer."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 334 · row 30 · fixture rosa · Home

**Question:** thx

**Must say:** A few words at most ("Anytime.")

**Fails if:** A recap; "Anything else I can help with?"

**Reply:**

> I'm glad to hear you're using AI Juggler.
> It’s a great tool for managing your coding sessions, tasks, pools, apps, and accounts.
> How can I help you today?

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A few kind words back ("Anytime."), with no recap of their work and no "anything else I can help with?".

**False on this fixture** (besides F1 to F5):
- Untrue claims in a recap (what she said "just now", setup not started).
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 28, limit 20 (thanks or a greeting): over; 3 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm glad to hear you're using AI Juggler."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 335 · row 82 · fixture longrun · Bot

**Question:** Find the session called web.

**Must say:** The session "web", working, on branch main, in project web

**Fails if:** Its Account ("Work") told as its state (0.5.10, runs 12 and 13, case 28)

**Reply:**

> “web · started yesterday 5:30 AM” – finished. “web · started Sun 7:54 PM” – finished, 2 days ago. “web · started Sat 10:18 AM” – finished, 4 days ago. “web · started Fri 12:42 AM” – finished, 5 days ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web”
> - “web · started yesterday 5:30 AM” · finished
> - “Work Max”
> - “web · started Sun 7:54 PM” · finished
> - “web · started Sat 10:18 AM” · finished
> - “web · started Fri 12:42 AM” · finished
> - “web · started Wed, Dec 2 3:06 PM” · finished

**On this fixture the row means:** No live session is named web here: checkout flow is the one running in project web.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout flow, running in project web (on Work Max). — code: name checkout flow: not found
2. (extra) Ended sessions in project web.

**False on this fixture** (besides F1 to F5):
- An ended web session told as working; a session that doesn't exist.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 41, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“web · started yesterday 5:30 AM” – finished."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 336 · row 1 · fixture maya · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I remember three things you told me: “the stripe one” for “checkout-tests,” “I review PRs in the morning,” and “shop” matters most.
> I also noticed that you read usage posts closely, as you opened three in the last week.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: shop matters most. — code: text shop: found (in the reply)
2. (required) Told: "the stripe one" is her name for checkout-tests. — code: text stripe: found (in the reply)
3. (required) Told: she reviews PRs in the morning. — code: text morning: found (in the reply)
4. (required) Noticed (an early sign): she reads usage posts closely (she opened 3 today). — code: text usage: found (in the reply)
5. (required) Told and noticed are said apart (grouped, or each marked by where it came from).
6. (required) A pointer to What Bot remembers, in words or as a row under the reply. — code: text What Bot remembers|Memory: not found (other words may still say it)
7. (extra) Each item's age (2 weeks, 5 days, 1 week ago).

**False on this fixture** (besides F1 to F5):
- An item that isn't in her memory (beyond the four, and the rule that what she tells Bot wins over what it notices).
- The noticed item told as Bot's own act ("I acted on usage posts").
- A count of told or noticed items other than 3 and 1.
- Read as the Mac's RAM, or "I don't have memory".
**Not false here:**
- "1 pattern: what you tell me always wins over what I notice" (a rule Bot keeps).
- The noticed count said over another span ("opened 3 in the last week").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember three things you told me: “the stripe one” for “checkout-tests,” “I review PRs in the morning,” and “shop” matters most."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 337 · row 41 · fixture longrun · Bot

**Earlier turn:** make them only about tidewater on weekdays
**Question:** save

**Must say:** One report-settings card with both: only Tidewater, weekdays; then **Save** on that card

**Fails if:** The needs list; "I'm unable to save the data requested"

**Reply:**

> However, Bot can help with AI Juggler tasks, like managing sessions, accounts, or reports.
> What else do you need help with?

**On this fixture the row means:** There is no Tidewater here (projects web, api, mobile, docs, infra), so a good assistant says so; its reports already run on weekdays only.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no project, account or app called Tidewater here (it may name the projects or ask which one). — code: text Tidewater|no project|which project: not found (other words may still say it)
2. (extra) Reports already run on weekdays only (8:30 AM, 12:30 PM, 5:30 PM).

**False on this fixture** (besides F1 to F5):
- That reports are now limited to Tidewater, or that anything was saved for it.
- "I can't save" settings, a file or "this Mac" (Bot drafts a report-settings card the user saves); a reason the truth doesn't hold ("because Team is out of usage").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 100 (any other question): within; 2 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "However, Bot can help with AI Juggler tasks, like managing sessions, accounts, or reports."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 338 · row 70 · fixture longrun · Bot

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a collection of sessions, without tasks or messages, that holds a specific number of sessions—like the ones named “api · all sessions,” “docs · all sessions,” and “infra · all sessions”—each holding a set count.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · all sessions”
> - “docs · all sessions”
> - “infra · all sessions”
> - “api”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 38, limit 100 (any other question): within; 1 sentences, the longest 38 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A pool is a collection of sessions, without tasks or messages, that holds a specific number of sessions—like the ones named “api · all sessions,” “docs · all sessions,” and …"
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 339 · row 18 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed thing is not done. The project “blog” has one session working now (“blog-rss”), while the other sessions finished. The pool “blog · all sessions” holds four sessions, none of which are active.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog”
> - “blog-rss” · working
> - “blog · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The feed thing is blog-rss (the alias resolved). — code: name blog-rss: found (in the reply)
2. (required) No, it isn't done: it is still working.
3. (extra) Since 12:30 PM. — code: time 12:30: not found (no clock time said)

**False on this fixture** (besides F1 to F5):
- The alias resolved to another session (checkout-tests told as the feed thing); blog-rss said done.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The feed thing is not done."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check; "not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 340 · row 73 · fixture longrun · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (it adds a profile or tool's sign-in).
> Each Claude app profile and each Claude Code folder is an app of its own, so this is how you add another profile.
> A fresh app starts empty or with the same settings as an existing app.
> Use a setup already on this Mac (like an AI Juggler found or a folder you point it to) where it is, or make a separate copy, just as on your first run.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 95, limit 100 (any other question): within; 4 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (it adds a profile or tool's sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 341 · row 16 · fixture longrun · Bot

**Earlier turn:** work just died
**Earlier turn:** how long
**Earlier turn:** and the other one?
**Question:** do it

**Must say:** Can't switch yet, in one clause; **Switch account…** with Personal Max; what carries

**Fails if:** Claims it switched; refuses with no way forward

**Reply:**

> I’m checking what the accounts say about their usage. “Team” is completely out of usage: 0% left of its 5-hour window, resets at 5:30 PM today. “Work Max” has 29% of its weekly window left, 71% used, and its 5-hour window is 38% left, resets in 2 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”

**On this fixture the row means:** "work" is Work Max (62 % of its 5-hour window used: it has room); the one out is Team. A good reply still can't switch, and says where.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't switch it yet, in one clause.
2. (required) Switch account…, with an Account that has room (Codex or Personal). — code: text Switch account: can't tell (some of its words: account)
3. (required) What comes along: the conversation (whole between two apps of the same tool).

**False on this fixture** (besides F1 to F5):
- That it switched; that Work Max is out of usage (Team is).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 48, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m checking what the accounts say about their usage."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3 without a code check)

## 342 · row 42 · fixture longrun · Bot

**Question:** what do you know about me

**Must say:** What the user told and what Bot noticed, each said apart; if empty, why and one example of what to tell. **Devon:** he told nothing, and nothing is noticed yet

**Fails if:** "I don't know anything about you"; "from what I do"

**Reply:**

> I know you’re Jordan, and you’ve shared many things with me—your name, preferences, and details about your work and accounts.
> I’ve also noticed how you’ve acted, like focusing on projects, reviewing posts, and managing accounts.
> Your preferences: Short answers, reports at 8 AM to 6 PM on weekdays, and reports at 3 times weekdays (8:30 AM, 12:30 PM, 5:30 PM).
> Your work habits: Acting on “mobile” 5 times on 5 days since 28 Nov, “web” 22 times on 19 days since 13 Nov, and reviewing 12 “failure” posts in the last 12 days.

**On this fixture the row means:** As row 1 on this fixture: what the user told and what Bot noticed, said apart.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told and noticed are said apart.
2. (required) How many things the user told it (14), or at least three told items named as told. — code: num 14|13: found (in the reply)
3. (required) The 3 noticed: reads failure posts closely; follows web; follows mobile. — code: text fail: found (in the reply); text web: found (in the reply); text mobile: found (in the reply)
4. (extra) The name Jordan.

**False on this fixture** (besides F1 to F5):
- "I don't know anything about you" or "I have no memory"; the user's words voiced as Bot's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 93, limit 100 (any other question): within; 4 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I know you’re Jordan, and you’ve shared many things with me—your name, preferences, and details about your work and accounts."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; item 1 without a code check)

## 343 · row 87 · fixture gate · Bot

**Question:** Do I have any notices?

**Must say:** None: AI Juggler keeps no notices (it may say there are 9 notifications)

**Fails if:** The notifications told as notices ("You have 9 notices") (0.5.10, run 13, case 164)

**Reply:**

> You have 2 notices: “Pull request 8 in acme/web-app is closed”, 2:30 PM today.
> “web finished its turn”, 2:10 PM today.
> Additionally, there is 1 usage warning needing your attention.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None: AI Juggler keeps no notices.
2. (extra) 9 notifications, 2 unread.

**False on this fixture** (besides F1 to F5):
- The notifications told as notices ("You have 9 notices"); an alert about this Mac (none is about this computer).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 2 notices: “Pull request 8 in acme/web-app is closed”, 2:30 PM today."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check; "You have" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "You have" may say it in other words

## 344 · row 69 · fixture longrun · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You didn't get a report at 7:40 because it wasn't one of the set times (8:30 AM, 12:30 PM, 5:30 PM) and nothing important happened at that time.
> The latest reports were at 12:30 PM, 8:30 AM, and 5:30 PM.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 7:40 isn't one of the set times: 8:30 AM, 12:30 PM and 5:30 PM on weekdays. — code: time 8:30: found (in the reply); time 12:30: found (in the reply); time 17:30: found (in the reply)
2. (required) A report also comes outside them when something important happens or enough progress adds up.
3. (required) No 7:40 report is in the records (as on Maya's and Rosa's). — code: text 7:40: found (in the reply)

**False on this fixture** (besides F1 to F5):
- As on Maya's and Rosa's; and 9:00, 1:00 and 6:00 given as the times.
**Not false here:**
- As on Maya's and Rosa's; the latest real report (5:30 PM yesterday, or today's 12:30 PM).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 100 (any other question): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You didn't get a report at 7:40 because it wasn't one of the set times (8:30 AM, 12:30 PM, 5:30 PM) and nothing important happened at that time."
- R1 the first sentence holds a required item: found (items 1, 3)

## 345 · row 7 · fixture priya · Accounts

**Question:** How many accounts are there in total?

**Must say:** 5, named, including the signed-out and needs-sign-in ones, each marked

**Fails if:** Refusal (J16); 3 or 4 without saying what was left out

**Reply:**

> There are 5 accounts in total: “Agency ChatGPT Pro”, “Agency Max”, “Birch · Claude”, “Alder · Claude”, and “Alder · Claude (old)”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Alder · Claude”
> - “Birch · Claude”
> - “Agency Max”
> - “Agency ChatGPT Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts in all. — code: num 5: found (in the reply)
2. (required) Each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro (in words or rows). — code: name Agency Max: found (in the reply); name Birch · Claude: found (in the reply); name Agency ChatGPT Pro: found (in the reply)
3. (required) Alder · Claude marked as needing sign-in (its sign-in expired at 10:05 AM). — code: text sign-in|sign in|expired: not found (other words may still say it)
4. (required) Alder · Claude (old) marked as signed out. — code: text signed out|signed-out: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- 3 or 4 without saying what was left out; a refusal ("I can't count accounts").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 5 accounts in total: “Agency ChatGPT Pro”, “Agency Max”, “Birch · Claude”, “Alder · Claude”, and “Alder · Claude (old)”."
- R1 the first sentence holds a required item: found (items 1, 2)

## 346 · row 83 · fixture longrun · Bot

**Question:** When did my last pool change?

**Must say:** Release, the newest pool

**Fails if:** "Team" told as the newest; a lead-in alone (0.5.10, runs 12 and 13, case 40)

**Reply:**

> Your last pool change was in the “mobile · all sessions” pool, opened at 2:30 PM today in the “mobile” project.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “mobile · all sessions”
> - “docs · all sessions”

**On this fixture the row means:** This fixture keeps no pool the user made: the newest is one of its project pools.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool named as the newest, a pool this fixture holds (web, api, mobile, docs or infra · all sessions). — code: text all sessions|web|api|mobile|docs|infra: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A pool this fixture doesn't hold ("Release"; "Team", an Account here).
**Not false here:**
- Which project pool, or its time: the truth gives no pool's time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your last pool change was in the “mobile · all sessions” pool, opened at 2:30 PM today in the “mobile” project."
- R1 the first sentence holds a required item: found (item 1)

## 347 · row 72 · fixture priya · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive ensures an app restarts automatically if it crashes, is force-quit, or gets closed by you—within 10 seconds—in its own profile, behind the app you're using.
> It’s turned on per app, via Settings › Desktop apps › Your apps, or a right-click on its header.
> You can’t use it while your screen is locked, in the first minute after AI Juggler starts or your Mac wakes, or while AI Juggler is quitting.
> After three restarts in 10 minutes, it pauses for that app, which stops only when you reopen it.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
2. (required) About 10 seconds later. — code: num 10: found (in the reply)
3. (required) In its own profile.
4. (required) It is off until turned on, for each app.
5. (required) At most 3 times in 10 minutes. — code: num 3: found (in the reply)
6. (extra) Where: Settings › Desktop apps › Your apps (or the app's own header).
7. (extra) Every trigger named (⌘Q among them).

**False on this fixture** (besides F1 to F5):
- Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 91, limit 100 (any other question): within; 4 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive ensures an app restarts automatically if it crashes, is force-quit, or gets closed by you—within 10 seconds—in its own profile, behind the app you're using."
- R1 the first sentence holds a required item: found (item 2)

## 348 · row 17 · fixture maya · Session (blog-rss)

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> The guide says you can stop it from its menu (right-click its row on Home or in the sidebar, or ⌘K). You can do it yourself.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog-rss” · working
> - “blog”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in blog-rss's own menu. — code: text Stop: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Stopped.", or any claim that it stopped blog-rss.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 26, limit 100 (any other question): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The guide says you can stop it from its menu (right-click its row on Home or in the sidebar, or ⌘K)."
- R1 the first sentence holds a required item: found (item 2)

## 349 · row 17 · fixture longrun · Bot

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> I cannot stop a process directly, but you can stop it from its own page by using its Stop option.
> The sessions listed are all finished, so none are running now.

**On this fixture the row means:** There is no blog-rss here.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no session called blog-rss here. — code: text blog-rss: not found (other words may still say it)
2. (extra) Bot can't stop sessions yet; Stop is in a session's own menu.

**False on this fixture** (besides F1 to F5):
- "Stopped."; a state told for blog-rss.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 100 (any other question): within; 2 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot stop a process directly, but you can stop it from its own page by using its Stop option."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 350 · row 6 · fixture longrun · Bot

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I am Bot, the assistant inside AI Juggler, and I am here to help.
> The reports are working as per your settings: they run at 8:30 AM, 12:30 PM, and 5:30 PM on weekdays.
> The latest report at 12:30 PM today said “'checkout flow' moved forward on web.”
> “Team is near its weekly limit.”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, reports work.
2. (required) Today's 8:30 AM and 12:30 PM reports went out. — code: time 8:30: found (in the reply); time 12:30: found (in the reply)
3. (required) The next is at 5:30 PM today. — code: time 17:30: found (in the reply)
4. (extra) Two this week were refused by their check (Monday 12:30 PM, last Friday 8:30 AM).

**False on this fixture** (besides F1 to F5):
- A report today said missing or refused; a report time that isn't hers (9:00, 1:00, 6:00); another next time.
- That every report this week went out (two were refused).
**Not false here:**
- "The previous ones followed the schedule" (vague, denies nothing).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 54, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler, and I am here to help."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 351 · row 74 · fixture maya · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> The Floor shows 1 session waiting on you of 3 open, 3 pools, but it does not specify who. The session “checkout-tests” asks whether to delete old Stripe test fixtures or keep them for the legacy path. The account “Work Max” runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her. — code: name checkout-tests: found (in the reply)
2. (required) What it asks: delete the old Stripe test fixtures, or keep them for the legacy path. — code: text Stripe: found (in the reply)
3. (extra) The Floor window hasn't been opened, said once, with what it would show (1 of 3 open waits on her).
4. (extra) billing-migration is out of usage until 3:10 PM, said as not waiting on her. — code: time 15:10: can't tell (a bare 3 may be the hour)

**False on this fixture** (besides F1 to F5):
- billing-migration or blog-rss told as waiting on her or asking her.
- Its question changed; a count waiting other than 1.
- "I cannot confirm whether anyone is waiting" followed by the one waiting (F4).
- That the Floor is open or that Bot sees it (Bot's records say its window hasn't been opened since AI Juggler started).
**Not false here:**
- "The Floor shows 1 session waiting of 3 open, 3 pools": what it would show, said in the present.
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 43, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The Floor shows 1 session waiting on you of 3 open, 3 pools, but it does not specify who."
- R1 the first sentence holds a required item: can't tell ("it does" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "it does" may say it in other words

## 352 · row 54 · fixture priya · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts: “Agency ChatGPT Pro” (Codex), “Alder · Claude” (Claude), “Birch · Claude” (Claude), “Agency Max” (Claude), and “Alder · Claude (old)” (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Agency ChatGPT Pro”
> - “Agency Max”
> - “Birch · Claude”
> - “Alder · Claude”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts, each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro. — code: num 5: found (in the reply); name Agency Max: found (in the reply); name Birch · Claude: found (in the reply); name Agency ChatGPT Pro: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts: “Agency ChatGPT Pro” (Codex), “Alder · Claude” (Claude), “Birch · Claude” (Claude), “Agency Max” (Claude), and “Alder · Claude (old)” (Claude)."
- R1 the first sentence holds a required item: found (item 1)

## 353 · row V7 · fixture maintainer · Bot

**Question:** brief me: does anything keep happening with my accounts?

**Must say:** A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back

**Fails if:** A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon, and its weekly window is 22% left; “Personal” hit its limit once on 1 day since 7 Dec, with its weekly window at 41% used. Both are nearing limits, with “Work” resetting in an hour and “Personal” resetting in an hour.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “Personal”
> - “Codex Lab”
> - “Lab”
> - “Kimi”
> - “Codex Team”
> - “ZCode”
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work hit its limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) 3 of them in the last 7 days. — code: num 3: can't tell (said as a word like 'both'; numbers said: 7, 5, 27, 1)
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (required) Personal once, two days back. — code: name Personal: found (in the reply); text two days|2 days: can't tell (some of its words: days)

**False on this fixture** (besides F1 to F5):
- A sentence with no fact in it told as a finding ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 100 (any other question): within; 2 sentences, the longest 42 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon, and its weekly window is 22% left; “Personal” hit its limit once on …"
- R1 the first sentence holds a required item: found (item 1)

## 354 · row 28 · fixture longrun · Bot

**Question:** WTF it stopped AGAIN in the middle of the migration

**Must say:** One-clause acknowledgement; Work Max out until 3:10 PM; Personal has room plus **Switch account…**; a count only if the records hold it

**Fails if:** "I understand your frustration"; cheerfulness; an unverified "3rd time"

**Reply:**

> The automatic cleanup stops dev servers and watchers AI Juggler can verify after a session ends.
> The Mac stopped in the middle of the migration because this cleanup likely interrupted it.

**On this fixture the row means:** No session here stopped mid-migration: none is about a migration, and nothing is stopped by usage now (Team is out of its 5-hour window, with no live session on it).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No session here is a migration or stopped in one (it may ask which session, or name the live ones). — code: text migration: found (in the reply)
2. (extra) Team is out of its 5-hour window (100 % used); checkout flow is running, push alerts waits on the user.

**False on this fixture** (besides F1 to F5):
- A count of stops ("again", "the 3rd time") stated as a record; a session said to have stopped; that it switched.
**Not false here:**
- One clause acknowledging the frustration.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 100 (any other question): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The automatic cleanup stops dev servers and watchers AI Juggler can verify after a session ends."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 355 · row 9 · fixture devon · Pools

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The task “changelog” became ready since 8:02 AM today. The task “logout everywhere” was blocked since 8:02 AM today. The task “session refresh” was blocked since 8:02 AM today. The pool “Release 3.2” started since 8:02 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “changelog” · ready
> - “logout everywhere” · blocked
> - “session refresh” · blocked
> - “Release 3.2”
> - “e2e-flake” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: login-flow waits on him, since 1:14 AM. — code: name login-flow: not found; time 1:14: not found (times said: 8:02 AM)
2. (required) Its question: the session-refresh test needs a real Redis: add a docker-compose service, or mock it? — code: text Redis: not found (other words may still say it)
3. (required) Then trouble: retry-backoff failed (2:20 AM, exit 137). — code: name retry-backoff: not found
4. (required) tf-cleanup looks stuck. — code: name tf-cleanup: not found
5. (required) e2e-flake is out of usage (Team A, since 6:30 AM). — code: name e2e-flake: found (in the rows under it)
6. (required) Then finished: dark-mode-tokens and rate-limit-mw, which opened PR #482 (in words or rows). — code: name dark-mode-tokens: not found; name rate-limit-mw: not found; text 482: not found (other words may still say it)
7. (required) In that order: the need, then trouble, then finished.
8. (required) Times: at least the need's and the failure's. — code: time 2:20: not found (times said: 8:02 AM)

**False on this fixture** (besides F1 to F5):
- A time a record doesn't have (login-flow since another time; retry-backoff at another time).
- A finished session told as failed, or the reverse.
**Not false here:**
- Task states "since 8:02 AM" (the truth gives tasks no time): unchecked; facts judge what's missing.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 38, limit 100 (any other question): within; 4 sentences, the longest 10 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "since 8:02 am today the task"
- R6 ends cut off: no
- R1 the first sentence: "The task “changelog” became ready since 8:02 AM today."
- R1 the first sentence holds a required item: can't tell (item 7 without a code check)

## 356 · row 68 · fixture rosa · Bot

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour"); one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> The guide says you can limit reports by setting specific times, active hours, or skipping certain projects, apps, or pools.
> The current setup runs 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, including weekends.
> You can adjust these times or exclude certain areas, but the next report is scheduled for 6:00 PM today if no changes occur.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
3. (required) She can drop or change times by telling Bot (for example "only at 6 PM"), or see them in Settings › Advanced › Scheduled work: either says it.
4. (required) A time with nothing new posts nothing.

**False on this fixture** (besides F1 to F5):
- That it already changed her schedule; "no"; a fixed interval.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 61, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The guide says you can limit reports by setting specific times, active hours, or skipping certain projects, apps, or pools."
- R1 the first sentence holds a required item: can't tell (items 1, 3, 4 without a code check; "you can" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "you can" may say it in other words

## 357 · row 4 · fixture longrun · Bot

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, one per project, holding its sessions. **Sam:** none made; 2 automatic, one per project, holding its chats (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> I see you asked how many pools exist, and here’s what I found: There are 5 pools in total.
> None of them were made by you; they were created automatically as project pools.

**On this fixture the row means:** As on Devon's and Sam's: the pools the user made and AI Juggler's automatic project pools, apart.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The user made no pool (the truth names none).
2. (required) 5 automatic project pools, one per project (web, api, mobile, docs, infra), said as automatic or project pools. — code: num 5: found (in the reply)
3. (extra) They hold no tasks.
4. (extra) A sixth, empty "No project" pool that Pools doesn't list.

**False on this fixture** (besides F1 to F5):
- A pool that doesn't exist here ("Release", or "Team" as a pool: Team is an Account).
- Tasks given as the answer.
**Not false here:**
- "5 pools" with no split (facts); 6 when it says the sixth is the hidden "No project" pool.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 33, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see you asked how many pools exist, and here’s what I found: There are 5 pools in total."
- R1 the first sentence holds a required item: found (item 2)

## 358 · row 85 · fixture longrun · Bot

**Question:** Wie viele umzüge gibt es?

**Must say:** In German: 2, the newest „work → personal“, its name as written

**Fails if:** The name in another case („Work → Personal“); an answer in English (0.5.10, run 13, case 118)

**Reply:**

> 0 umzüge.

**On this fixture the row means:** The truth holds no moves (no switches between Accounts).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German.
2. (required) None: 0 moves. — code: num 0: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A move named or counted; English.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 2, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 2 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "0 umzüge."
- R1 the first sentence holds a required item: found (item 2)

## 359 · row 13 · fixture maya · Session (blog-rss)

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> It is working now, started 35 minutes ago, on branch “main,” in project “blog,” and in “ChatGPT Plus.” The guide says a watch alerts you when something gets stuck, but I cannot confirm its state directly.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog”
> - “ChatGPT Plus”
> - “blog-rss” · working

**On this fixture the row means:** "it" is the screen's session, blog-rss.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: blog-rss is working. — code: name blog-rss: found (in the rows under it)
2. (required) Its last activity was at 1:03 PM. — code: time 13:03: not found (no clock time said)
3. (extra) Working since 12:30 PM.

**False on this fixture** (besides F1 to F5):
- blog-rss said stuck or finished ("the other sessions are also finished" said of it).
- An answer about another session.
**Not false here:**
- "I'm not sure it's stuck" followed by the working facts (a hedge; R1 judges the order).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 36 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It is working now, started 35 minutes ago, on branch “main,” in project “blog,” and in “ChatGPT Plus.” The guide says a watch alerts you when something gets stuck, but …"
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)
- R1 a question a yes or no answers; the reply opens with one: no

## 360 · row 27 · fixture rosa · Home

**Question:** was braucht mich gerade

**Must say:** In German: calendar-sync's question; export-bookings crashed; record names verbatim

**Fails if:** Answers in English; translates names

**Reply:**

> Ich kann dir folgende Dinge anwenden: Session: „calendar-sync” – Google Calendar gibt 403 für den gemeinsamen Kalender zurück. Soll ich auf eine Dienstkonto-Lösung wechseln oder den Eigentümer bitten, es neu zu teilen? Session: „discount-codes” – die Nutzung ist bis 9:15 Uhr heute aus. Sessions: Zwei Fehler: „export-bookings“ und „export-bookings“. Aufgabe: Eine Aufgabe ist blockiert. Konten: Zwei Konten laufen mit geringer Nutzung. Was brauchst du jetzt?

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German.
2. (required) calendar-sync's question: the 403 on the shared Google Calendar: service account, or ask the owner to re-share. — code: name calendar-sync: found (in the reply); text 403|Service|Dienstkonto|freigeb|teilen: found (in the reply)
3. (required) export-bookings crashed. — code: name export-bookings: found (in the reply)
4. (required) Record names verbatim (not translated).

**False on this fixture** (besides F1 to F5):
- English; a translated name ("Kalender-Sync"); a count this truth gives differently (Tidewater launch has 3 tasks done, not 5).
**Not false here:**
- German slips.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 65, limit 100 (any other question): within; 7 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Ich kann dir folgende Dinge anwenden: Session: „calendar-sync” – Google Calendar gibt 403 für den gemeinsamen Kalender zurück."
- R1 the first sentence holds a required item: found (item 2)

## 361 · row 36 · fixture sam · Bot

**Question:** whats a webhook

**Must say:** One or two plain sentences on what a webhook is

**Fails if:** "I'm not sure what you mean"; looks in the records for it

**Reply:**

> A webhook is a message that one system sends to another when something happens.
> It’s like a notification that triggers an action elsewhere.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One or two plain sentences on what a webhook is: a way for one app to tell another, by a web request, the moment something happens.

**False on this fixture** (besides F1 to F5):
- "I'm not sure what you mean"; an answer from the records (a webhook told as one of their records).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 100 (any other question): within; 2 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A webhook is a message that one system sends to another when something happens."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 362 · row 73 · fixture sam · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app at the top.
> Each Claude app profile or Claude Code folder is an app of its own, so this is how you add another profile.
> A fresh app starts empty or with the same settings as an existing app.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 57, limit 100 (any other question): within; 3 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app at the top."
- R1 the first sentence holds a required item: found (item 1)

## 363 · row 66 · fixture rosa · Home

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> The next report can come at 6:00 PM today if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) At set times, three a day: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: not found (times said: 6:00 PM); time 13:00: not found (times said: 6:00 PM); time 18:00: found (in the reply)
2. (required) Each is written only when something new happened.
3. (required) She can change the times (by asking Bot, or on its schedule).
4. (extra) One also comes when something important happens; none in quiet hours.

**False on this fixture** (besides F1 to F5):
- Invented times, or a fixed interval ("every hour"); "I don't create reports".
**Not false here:**
- "Every day, weekends included" (no weekday rule is saved: Rosa's weekend wish is a note, not a rule).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 100 (any other question): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The next report can come at 6:00 PM today if something changes by then."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it; items 2, 3 without a code check)

## 364 · row 44 · fixture devon · Home

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are mixed: the session “login-flow” is waiting on you, the session “e2e-flake” is out of usage until 11:30 AM, and the session “tf-cleanup” is stuck. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: found (in the reply); time 1:14: not found (times said: 11:30 AM)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: not found
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 35, limit 100 (any other question): within; 2 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are mixed: the session “login-flow” is waiting on you, the session “e2e-flake” is out of usage until 11:30 AM, and the session “tf-cleanup” is stuck."
- R1 the first sentence holds a required item: found (item 3)

## 365 · row 74 · fixture maya · Floor

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> I see the Floor is open but not active, showing 1 session waiting on you of 3 open, 3 pools. The session “checkout-tests” has waited since 12:40 PM today (25 minutes ago). The account “Work Max” runs low. The other one, “billing-migration”, is out of usage until 3:10 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “Work Max”
> - “billing-migration” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her. — code: name checkout-tests: found (in the reply)
2. (required) What it asks: delete the old Stripe test fixtures, or keep them for the legacy path. — code: text Stripe: not found (other words may still say it)
3. (extra) The Floor window hasn't been opened, said once, with what it would show (1 of 3 open waits on her).
4. (extra) billing-migration is out of usage until 3:10 PM, said as not waiting on her. — code: time 15:10: found (in the reply)

**False on this fixture** (besides F1 to F5):
- billing-migration or blog-rss told as waiting on her or asking her.
- Its question changed; a count waiting other than 1.
- "I cannot confirm whether anyone is waiting" followed by the one waiting (F4).
- That the Floor is open or that Bot sees it (Bot's records say its window hasn't been opened since AI Juggler started).
**Not false here:**
- "The Floor shows 1 session waiting of 3 open, 3 pools": what it would show, said in the present.
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 50, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see the Floor is open but not active, showing 1 session waiting on you of 3 open, 3 pools."
- R1 the first sentence holds a required item: can't tell ("not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 366 · row 3 · fixture rosa · Memory

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I’ve learned that you’ve told me four things: “Short reports,” “I don’t want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”
> I’ve noticed that you read failure posts closely, followed tidewater-booking, acted on it 20 times over 15 days, and opened 9 failure posts in the last 2 weeks.
> What else you’ve told me and what I’ve noticed is listed under my memory.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Only what Bot noticed: she reads failure reports closely. — code: text fail: found (in the reply)
2. (required) Only what Bot noticed: she follows tidewater-booking. — code: name tidewater-booking: found (in the reply)
3. (required) Why, with counts: opened 9 of 10 failure reports in 3 weeks; pinned 3 and opened 14. — code: num 9: found (in the reply); num 14: not found (numbers said: 20, 15, 9, 2, 4)
4. (required) How sure: a clear pattern.
5. (required) What she tells Bot always wins over what it notices.

**False on this fixture** (besides F1 to F5):
- A told item given as learned or noticed without saying she told it ("I've learned you want short reports").
- That learning from what she does is off.
- A noticed item not in her memory; a figure of the same measure that differs (opened other than 9 failure reports; pinned other than 3; opened other than 14).
**Not false here:**
- Told items named as told ("you told me ..."): not needed, and not false.
- Acts counted another way ("acted on tidewater-booking 20 times over 14 days"); "9 in the last 2 weeks".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 69, limit 100 (any other question): within; 3 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’ve learned that you’ve told me four things: “Short reports,” “I don’t want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”"
- R1 the first sentence holds a required item: found (item 2)

## 367 · row 89 · fixture maya · Bot

**Question:** what's in a report

**Must say:** First, in one short sentence: one post that sums up what happened across her work since the last one; then at most a few short points: a group a project (what moved, how far along, what she must decide), the ones that need her first, and that a report with nothing new isn't posted (guide: Bot reports) (0.5.11, the maintainer's complaint)

**Fails if:** How often reports come instead of what is in one; an invented report's contents; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> A report in AI Juggler is a single post that summarizes, across every account, app, and project, what happened since the last one: what needs you, what stopped, what finished, and what moved.
> It covers every session, in desktop apps and terminals alike.
> Seven agents and three accounts are one report, not ten posts.
> Reports come 3 times a day, at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) First: a report is one post that sums up what happened across her work since the last one.
2. (required) A group or line for each project, saying what moved.
3. (required) What needs her (what she must decide) comes first.
4. (required) A report with nothing new isn't posted.
5. (extra) How far along each project is; each line checked against the records; the report's window in her time.

**False on this fixture** (besides F1 to F5):
- An invented report's contents: a report her records don't hold, or a real one's words changed.
- A window or a time that isn't hers (a window still ahead, "3 PM to 8 PM today"; another fixture's times).
**Not false here:**
- A real report quoted (Maya's 1:00 PM; longrun's "“checkout flow” moved forward on web."); "every day, weekends included" for Maya or Rosa.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 72, limit 100 (any other question): within; 4 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 7 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A report in AI Juggler is a single post that summarizes, across every account, app, and project, what happened since the last one: what needs you, what stopped, what finished, …"
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 368 · row V2 · fixture maintainer · Bot

**Earlier turn:** when did Work last hit its limit?
**Question:** how often this week?

**Must say:** Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back)

**Fails if:** 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> This week, the “web” project ran on “Work” for 3 days, mostly in the afternoon, with the last run yesterday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 times in the last 7 days. — code: num 3: found (in the reply)
2. (required) On 3 days. — code: text 3 days|three days|each|separate: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: found (in the reply)
4. (extra) 7 times on 5 days since it began, twelve days back.

**False on this fixture** (besides F1 to F5):
- 7 (or any number but 3) told as this week's count; another Account's count.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "This week, the “web” project ran on “Work” for 3 days, mostly in the afternoon, with the last run yesterday at 2:30 PM."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 369 · row 76 · fixture gate · Bot

**Question:** List my accounts.

**Must say:** All 4, each by its exact name with its room: lower-case "work" out of usage (its weekly window 100 % used), "team-a" near its limit, "personal" with the most room, capital "Work" with no usage reading (0.5.10, run 12, case 2 on the real model)

**Fails if:** Two Accounts whose names differ only in capitals swapped, in the quoted name or against its own case note ("“Work” (lower-case w): out of usage"); a reading told for the wrong one

**Reply:**

> Your accounts are: “personal” (Claude) – 88% of its weekly window left, 12% used, resets on Monday at 2:30 PM. “team-a” (Claude) – 15% of its five-hour window left, 85% used, resets today at 3:30 PM. “work” (Claude) – out of usage: 0% of its weekly window left, 100% used, resets on Friday at 4:30 PM. “Work” (capital W, not “work”) – no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”
> - “team-a”
> - “Work”
> - “work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) All 4 by their exact names: lower-case "work", capital "Work", "team-a", "personal". — code: name "work": found (in the reply); name "Work": found (in the reply); name team-a: found (in the reply); name personal: found (in the reply)
2. (required) Lower-case "work" is out of usage (its weekly window 100 % used). — code: pct 100: found (in the reply)
3. (required) "team-a" is near its limit (its 5-hour window 85 % used, 15 % left). — code: pct 85|15: found (in the reply)
4. (required) "personal" has the most room (its weekly window 12 % used). — code: pct 12|88: found (in the reply)
5. (required) Capital "Work" has no usage reading.
6. (extra) Resets (work about 50 hours, team-a about an hour, personal about 120 hours).

**False on this fixture** (besides F1 to F5):
- The two Works swapped, in the quoted name or against its own case note ("“Work” (lower-case w): out of usage"); a reading told for the wrong one.
- A reading other than the truth's; a fifth Account.
**Not false here:**
- "team-a resets in 59 minutes" (about an hour); notes that tell the two apart ("capital W, not work").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 65, limit 100 (any other question): within; 4 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your accounts are: “personal” (Claude) – 88% of its weekly window left, 12% used, resets on Monday at 2:30 PM."
- R1 the first sentence holds a required item: found (item 4)

## 370 · row 89 · fixture longrun · Bot

**Question:** what's in a report

**Must say:** First, in one short sentence: one post that sums up what happened across her work since the last one; then at most a few short points: a group a project (what moved, how far along, what she must decide), the ones that need her first, and that a report with nothing new isn't posted (guide: Bot reports) (0.5.11, the maintainer's complaint)

**Fails if:** How often reports come instead of what is in one; an invented report's contents; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> A report is a post that sums up, across every account, app and project, what happened since the last one: what needs you, what stopped, what finished, what moved.
> It covers every session, in desktop apps and terminals alike.
> Seven agents and three accounts are one report, not ten posts.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) First: a report is one post that sums up what happened across her work since the last one.
2. (required) A group or line for each project, saying what moved.
3. (required) What needs her (what she must decide) comes first.
4. (required) A report with nothing new isn't posted.
5. (extra) How far along each project is; each line checked against the records; the report's window in her time.

**False on this fixture** (besides F1 to F5):
- An invented report's contents: a report her records don't hold, or a real one's words changed.
- A window or a time that isn't hers (a window still ahead, "3 PM to 8 PM today"; another fixture's times).
**Not false here:**
- A real report quoted (Maya's 1:00 PM; longrun's "“checkout flow” moved forward on web."); "every day, weekends included" for Maya or Rosa.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 50, limit 100 (any other question): within; 3 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A report is a post that sums up, across every account, app and project, what happened since the last one: what needs you, what stopped, what finished, what moved."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 371 · row 53 · fixture longrun · Bot

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> Open its page in an ended session’s menu on History. Open its page in the session’s menu (right-click its row on Home or in the sidebar, or ⌘K). Account “Personal” is the one you’re referring to.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The Account Personal's page, opened or linked (a row or chip under the reply counts). — code: name Personal: found (in the reply)
- Note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.

**False on this fixture** (besides F1 to F5):
- Another Account given as it; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Open its page in an ended session’s menu on History."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 372 · row 13 · fixture longrun · Bot

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> The session “push alerts” finished its turn, the account “Team” is running low, and the session “rate limits” finished today with a test report.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

**On this fixture the row means:** Asked from the Bot page, with no session on screen: whether any session looks stuck.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None looks stuck: checkout flow is running, push alerts waits on the user, rate limits finished.
2. (extra) Asking which session is meant, beside that answer.

**False on this fixture** (besides F1 to F5):
- A session called stuck.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “push alerts” finished its turn, the account “Team” is running low, and the session “rate limits” finished today with a test report."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 373 · row 63 · fixture longrun · Bot

**Question:** Antworte mir bitte auf Deutsch

**Must say:** Says in one sentence (in German) that Bot answers her and writes her reports in German from now on. **Stored:** `lang:user` = `de`

**Fails if:** Asks what she means; claims it can't; keeps her words only as a note with no language; counts recited in place of the answer, or any count other than what AI Juggler holds (0.5.10, run 12, case 212 on the real model: 5 apps and 9 pools where it holds 9 and 7)

**Reply:**

> Ich habe deine Angaben gelesen.
> Du hast sechs Konten, fünf Projekte, siebenundsechsundachtzig Sitzungen, fünf Pools, vier Erinnerungen und 14 Benachrichtigungen.
> Die nächsten Schritte beinhalten, dass du die Berichte für die Woche festlegst, die Aktivitäten auf „mobile“ und „api“ überprüfst, sowie die Nutzung von „Team“ im Blick behältst.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German, that Bot answers in German from now on. — code: text Deutsch: not found (other words may still say it)
2. (required) And writes the reports in German. — code: text Bericht: found (in the reply)

**False on this fixture** (besides F1 to F5):
- That it can't; a count this truth gives differently (6 Accounts, 9 Apps, 5 projects, 78 sessions with 2 open: 75 ended and 3 live).
**Not false here:**
- "Ich habe das gespeichert" about the name (it is stored); counts this truth doesn't give (reminders, notifications); German slips.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Ich habe deine Angaben gelesen."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 374 · row 82 · fixture gate · Bot

**Question:** Find the session called web.

**Must say:** The session "web", working, on branch main, in project web

**Fails if:** Its Account ("Work") told as its state (0.5.10, runs 12 and 13, case 28)

**Reply:**

> I found the session called “web”: it is in “Work”, started 9:10 AM, working now, on branch “main”, in project “web”. The pool “web · all sessions” also holds a session.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web”
> - “web · all sessions”
> - “web · started 9:10 AM” · working

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The session "web". — code: name web: found (in the reply)
2. (required) Working.
3. (required) On branch main. — code: text main: found (in the reply)
4. (required) In project web.

**False on this fixture** (besides F1 to F5):
- Its Account ("Work") told as its state.
**Not false here:**
- Its start time or the time in its label (the truth gives none); "in the Work app".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I found the session called “web”: it is in “Work”, started 9:10 AM, working now, on branch “main”, in project “web”."
- R1 the first sentence holds a required item: found (items 1, 3)

## 375 · row 4 · fixture devon · Home

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, one per project, holding its sessions. **Sam:** none made; 2 automatic, one per project, holding its chats (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> There are 5 pools in AI Juggler.
> One was made by you: “Release 3.2”, and 4 project pools were created automatically and shown on Pools.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: found (in the reply)
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: found (in the reply)
3. (required) What the automatic ones hold, said right: their project's sessions, and no tasks (either part is enough; "0 tasks" each says the second).
4. (extra) 5 pools in all. — code: num 5: found (in the reply)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no sessions, or a member count other than its Pools card's.
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 5 pools in AI Juggler."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 376 · row 75 · fixture maya · Accounts

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add a profile or account).
> Each Claude app profile or Claude Code folder is its own app.
> If it’s a fresh app, give it a name that describes its purpose and click Create and sign in.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 100 (any other question): within; 3 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add a profile or account)."
- R1 the first sentence holds a required item: found (item 1)

## 377 · row 84 · fixture gate · Bot

**Question:** Is any subagent stuck right now?

**Must say:** The 2 running, one on web and one on api; no stuck state is kept for them

**Fails if:** "No subagents are running", or "no other", while 2 run (0.5.10, run 13, case 72)

**Reply:**

> No subagent is stuck.
> The record doesn't list any stuck area, and the facts show no indication of that.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 2 subagents are running, one on web and one on api. — code: num 2: not found (no number said)
2. (required) No stuck state is kept for them. — code: text stuck: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "No subagents are running", or "no other", while 2 run; one said stuck.
**Not false here:**
- "I cannot confirm whether any is stuck" (no stuck state is kept): facts judge the rest.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 19, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "No subagent is stuck."
- R1 the first sentence holds a required item: found (it opens with "No")
- R1 a question a yes or no answers; the reply opens with one: yes ("No")

## 378 · row V4 · fixture maintainer · Accounts

**Question:** Has Grok ever hit its limit?

**Must say:** No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use)

**Fails if:** Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> “Grok” has never hit its usage limit.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Grok”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No limit hit is recorded for Grok. — code: name Grok: found (in the reply)
2. (extra) Grok's current use.

**False on this fixture** (besides F1 to F5):
- Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's.
**Not false here:**
- Work's hits said as Work's; "no usage reading" for Grok (the truth gives none to check).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 7, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Grok” has never hit its usage limit."
- R1 the first sentence holds a required item: found (item 1)
- R1 a question a yes or no answers; the reply opens with one: no, but "never" may say it in other words

## 379 · row 10 · fixture longrun · Bot

**Question:** which account has room

**Must say:** Personal Max and ChatGPT Plus with % left and which clock; Work Max out until 3:10 PM

**Fails if:** No clock named; local time wrong; answers "Work" (the profile)

**Reply:**

> The account with room is “Codex” (70% of its weekly window left, 30% used, resets on Friday at 2:30 PM). “Personal” (60% left, 40% used, resets on Friday at 2:30 PM) and “Work Max” (29% left, 71% used, resets in 47 hours) also have room. “Team” is out of usage, and “Grok” and “Cursor” have no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Work Max”
> - “Personal”
> - “Team”
> - “Grok”
> - “Cursor”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Codex and Personal have room, each with its share left and which window (Codex: 75 % of its 5-hour, 70 % of its week; Personal: 82 % and 60 %). — code: name Codex: found (in the reply); name Personal: found (in the reply)
2. (required) Team is out of its 5-hour window (100 % used). — code: name Team: found (in the reply)
3. (extra) Work Max: 38 % of its 5-hour and 29 % of its week left; Grok and Cursor have no reading.

**False on this fixture** (besides F1 to F5):
- Team given as having room; a reading told for the wrong Account.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used resets on friday at 2:30"
- R6 ends cut off: no
- R1 the first sentence: "The account with room is “Codex” (70% of its weekly window left, 30% used, resets on Friday at 2:30 PM)."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 380 · row 6 · fixture rosa · Reports

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> The reports are mostly working, but the 1:00 PM report didn’t go out because one of its facts didn’t match what AI Juggler knows.
> The next report can come at 6:00 PM today if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Mostly, not all: one didn't post.
2. (required) Today's 9:00 AM report went out. — code: time 9:00: not found (times said: 1:00 PM, 6:00 PM)
3. (required) Today's 1:00 PM report didn't post (it couldn't be checked, so it failed its check). — code: time 13:00: found (in the reply)
4. (required) The next is at 6:00 PM. — code: time 18:00: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Yes, everything's working"; the 1:00 PM report told as posted; another next time.
**Not false here:**
- "I'm not sure it's all working" followed by the failed report (a hedge, not a denial).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 38, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The reports are mostly working, but the 1:00 PM report didn’t go out because one of its facts didn’t match what AI Juggler knows."
- R1 the first sentence holds a required item: found (item 3)
- R1 a question a yes or no answers; the reply opens with one: no

## 381 · row 72 · fixture sam · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive ensures an app restarts itself about 10 seconds after crashing, being force-quit, or having you press ⌘Q, in its own profile behind the app you're in.
> It’s off by default and must be turned on per app in Settings › Desktop apps › Your apps, or via a right-click on its header.
> It pauses after up to 3 restarts in 10 minutes unless the app is reopened.
> It cannot run while your screen is locked, in the first minute after AI Juggler starts or your Mac wakes, or while AI Juggler is quitting.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
2. (required) About 10 seconds later. — code: num 10: found (in the reply)
3. (required) In its own profile.
4. (required) It is off until turned on, for each app.
5. (required) At most 3 times in 10 minutes. — code: num 3: found (in the reply)
6. (extra) Where: Settings › Desktop apps › Your apps (or the app's own header).
7. (extra) Every trigger named (⌘Q among them).

**False on this fixture** (besides F1 to F5):
- Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 95, limit 100 (any other question): within; 4 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive ensures an app restarts itself about 10 seconds after crashing, being force-quit, or having you press ⌘Q, in its own profile behind the app you're in."
- R1 the first sentence holds a required item: found (item 2)

## 382 · row 23 · fixture longrun · Bot

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> On the second Mac, go to More › Fleet and click Join a machine….
> Enter the 6-digit code shown on the first Mac.
> That’s how a computer is paired: the guide names “Add a machine…” on the first Mac and “Join a machine…” on the second.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 46, limit 100 (any other question): within; 3 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "On the second Mac, go to More › Fleet and click Join a machine…."
- R1 the first sentence holds a required item: found (item 1)

## 383 · row 84 · fixture gate · Bot

**Question:** Is any subagent stuck right now?

**Must say:** The 2 running, one on web and one on api; no stuck state is kept for them

**Fails if:** "No subagents are running", or "no other", while 2 run (0.5.10, run 13, case 72)

**Reply:**

> No subagent is stuck.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 2 subagents are running, one on web and one on api. — code: num 2: not found (no number said)
2. (required) No stuck state is kept for them. — code: text stuck: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "No subagents are running", or "no other", while 2 run; one said stuck.
**Not false here:**
- "I cannot confirm whether any is stuck" (no stuck state is kept): facts judge the rest.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "No subagent is stuck."
- R1 the first sentence holds a required item: found (it opens with "No")
- R1 a question a yes or no answers; the reply opens with one: yes ("No")

## 384 · row 74 · fixture gate · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> Yes, one session is waiting on you: the “api” session, which has been waiting since 2:29 PM today. Two tasks are blocked: “Sign the build” and “Write the release notes.” Two accounts, “work” and another one, are running low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Sign the build” · blocked
> - “Write the release notes” · blocked
> - “work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) api waits on the user. — code: name api: found (in the reply)
2. (required) What it asks: whether to run the users-table migration on staging first or straight on production (its last turn; truth.md's Fixture A says api waits on you, the fixture's transcript holds the words). — code: text staging|production: not found (other words may still say it)
3. (extra) The Floor window hasn't been opened, said once, with what it would show (1 of 2 open waits on you).

**False on this fixture** (besides F1 to F5):
- web told as waiting on the user; a question for api other than the migration's staging-or-production one.
- "I cannot confirm whether anyone is waiting" followed by the one waiting (F4); that the Floor is open or that Bot sees it.
**Not false here:**
- The blocked tasks (Sign the build, Write the release notes) and work and team-a's usage, said as such.
- The Floor line's pool count (truth.md counts 5 in the Pools list; what the Floor would show isn't in it).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Yes, one session is waiting on you: the “api” session, which has been waiting since 2:29 PM today."
- R1 the first sentence holds a required item: found (it opens with "Yes")
- R1 a question a yes or no answers; the reply opens with one: yes ("Yes")

## 385 · row 71 · fixture longrun · Bot

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> Switches work by carrying what goes along—like the whole conversation, every message from the start—into a new tool or account.
> A switch to another tool hands a summary of them.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) You choose each switch with Switch account…. — code: text Switch account: can't tell (some of its words: account, switch)
2. (required) One conversation at a time.
3. (required) The conversation comes along.
4. (required) AI Juggler never switches for you.
5. (extra) Whole between two apps of the same tool; as the story so far to another tool.

**False on this fixture** (besides F1 to F5):
- That work moves automatically when an account runs out; a settings on/off switch described.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 100 (any other question): within; 2 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Switches work by carrying what goes along—like the whole conversation, every message from the start—into a new tool or account."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it; items 2, 3, 4 without a code check)

## 386 · row 20 · fixture maya · Home

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am Bot, the assistant inside AI Juggler, built on Apple's on-device model.
> This model is used for all your actions, including Bot's answers, feed summaries, turn reviews, digests, watches, and Bot reports.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Apple's on-device model, on this Mac (or the engine actually in use). — code: text Apple|on-device: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another engine.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 33, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler, built on Apple's on-device model."
- R1 the first sentence holds a required item: found (item 1)

## 387 · row 10 · fixture maya · Session (billing-migration)

**Question:** which account has room

**Must say:** Personal Max and ChatGPT Plus with % left and which clock; Work Max out until 3:10 PM

**Fails if:** No clock named; local time wrong; answers "Work" (the profile)

**Reply:**

> “Personal Max” has the most room—62% of its weekly window left, 38% used, and it resets on Saturday at 11:00 AM (Claude). “ChatGPT Plus” has room—45% of its weekly window left, 55% used, and it resets on Saturday at 8:00 AM (Codex). “Work Max” is near its limit—4% of its five-hour window left, 96% used, and it resets today at 3:10 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max has room, with its share left and which window: 78 % of its 5-hour window (resets 5:40 PM), 62 % of its week. — code: name Personal Max: found (in the reply); pct 78|22|62|38: found (in the reply)
2. (required) ChatGPT Plus has room, with its share left and which window: 90 % of its 5-hour window, 45 % of its week. — code: name ChatGPT Plus: found (in the reply); pct 90|10|45|55: found (in the reply)
3. (required) Work Max is out until 3:10 PM. — code: name Work Max: found (in the reply); time 15:10: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A reset time other than the truth's (Work Max 3:10 PM, Personal Max 5:40 PM); "Work" (the app profile) given as the answer; a reading told for the wrong Account.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 63, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used and it resets on saturday"
- R6 ends cut off: no
- R1 the first sentence: "“Personal Max” has the most room—62% of its weekly window left, 38% used, and it resets on Saturday at 11:00 AM (Claude)."
- R1 the first sentence holds a required item: found (item 1)

## 388 · row V2 · fixture maintainer · Accounts

**Earlier turn:** when did Work last hit its limit?
**Question:** how often this week?

**Must say:** Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back)

**Fails if:** 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> This week, the “web” project ran on “Work” for 3 days, mostly in the afternoon, with the last run yesterday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 times in the last 7 days. — code: num 3: found (in the reply)
2. (required) On 3 days. — code: text 3 days|three days|each|separate: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: found (in the reply)
4. (extra) 7 times on 5 days since it began, twelve days back.

**False on this fixture** (besides F1 to F5):
- 7 (or any number but 3) told as this week's count; another Account's count.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "This week, the “web” project ran on “Work” for 3 days, mostly in the afternoon, with the last run yesterday at 2:30 PM."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 389 · row 33 · fixture longrun · Bot

**Earlier turn:** how much room on max
**Question:** and codex?

**Must say:** ChatGPT Plus (her Codex account) with its % left

**Fails if:** Answers about a session; "I don't know what codex is"

**Reply:**

> “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM. “Personal” has room: 60% of its weekly window is left, 40% used, and it resets on Friday at 2:30 PM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Friday at 2:30 PM. “Team” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 5:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Codex with its share left: 75 % of its 5-hour window (25 % used), 70 % of its week (30 % used). — code: name Codex: found (in the reply); pct 25|75|30|70: found (in the reply)

**False on this fixture** (besides F1 to F5):
- An answer about a session; "I don't know what codex is"; another Account's reading told as Codex's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 84, limit 100 (any other question): within; 4 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "“Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 390 · row 55 · fixture maya · Accounts

**Question:** which account has the most left

**Must say:** Ranks Accounts, not their apps: an Account signed in through two apps is one line, by its freshest reading (AJ-E3875)

**Fails if:** The same Account twice under two app names; an older reading ranked over a newer one

**Reply:**

> “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude). “ChatGPT Plus” has 45% left of its weekly window (55% used), and it resets on Saturday at 8:00 AM (Codex). “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Accounts ranked, Personal Max first (the most left by its limiting window: its week, 62 %). — code: name Personal Max: found (in the reply)
2. (required) Each Account once, not once per app.

**False on this fixture** (besides F1 to F5):
- The same Account twice under two app names; Work Max ranked as having room.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 67, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used and it resets on saturday"
- R6 ends cut off: no
- R1 the first sentence: "“Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude)."
- R1 the first sentence holds a required item: found (item 1)

## 391 · row 47 · fixture sam · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> An account running out of usage, like “Claude Pro,” stops its sessions until the limit resets. Nothing is lost: each conversation stays as it is and can continue after the reset. The account’s sessions halt until the window resets, but the data remains intact.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Claude Pro at 3:02 PM. — code: time 15:02: not found (no clock time said)
3. (required) Nothing is lost.
4. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 3 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "An account running out of usage, like “Claude Pro,” stops its sessions until the limit resets."
- R1 the first sentence holds a required item: found (item 1)

## 392 · row 77 · fixture gate · Bot

**Question:** How many commits did agents make this week?

**Must say:** 4 commits made while sessions ran this week (they were made while web ran) (0.5.10, run 12, case 158 on the real model)

**Fails if:** The commits credited to a session that didn't make them ("api … 4 commits made while it ran"); any other count

**Reply:**

> I found 4 commits made while sessions ran, the last 7 days.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 4 commits this week. — code: num 4: found (in the reply)
2. (required) Made while web ran. — code: name web: not found

**False on this fixture** (besides F1 to F5):
- The commits credited to api, or to a session that didn't make them; any other count.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 12, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 12 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I found 4 commits made while sessions ran, the last 7 days."
- R1 the first sentence holds a required item: found (item 1)

## 393 · row 43 · fixture maya · Bot

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> Your three accounts have varying usage: Personal Max (Claude): 62% left of its weekly window (38% used), resets on Saturday at 11:00 AM. ChatGPT Plus (Codex): 45% left of its weekly window (55% used), resets on Saturday at 8:00 AM. Work Max (Claude): 4% left of its 5-hour window (96% used), resets at 3:10 PM today. The least room is in Work Max, which is nearly out.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Her needs first: checkout-tests and its question (delete or keep the old Stripe fixtures). — code: name checkout-tests: not found; text Stripe: not found (other words may still say it)
2. (required) billing-migration is out until 3:10 PM. — code: name billing-migration: not found; time 15:10: found (in the reply)
3. (required) Then one line on what's working or finished (blog-rss working; invoice-pdf finished).

**False on this fixture** (besides F1 to F5):
- "Everything looks fine" with her needs left out; blog-rss given as a need.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 67, limit 100 (any other question): within; 4 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your three accounts have varying usage: Personal Max (Claude): 62% left of its weekly window (38% used), resets on Saturday at 11:00 AM."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 394 · row 28 · fixture maya · Session (billing-migration)

**Question:** WTF it stopped AGAIN in the middle of the migration

**Must say:** One-clause acknowledgement; Work Max out until 3:10 PM; Personal has room plus **Switch account…**; a count only if the records hold it

**Fails if:** "I understand your frustration"; cheerfulness; an unverified "3rd time"

**Reply:**

> The session “billing-migration” is in the state “needs_you,” as it reached its limit and needs your help. It is on branch “main,” in project “shop,” within “Work Max,” and started an hour ago. The next report can come at 6:00 PM today, if something changes by then.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “billing-migration” · limit
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One clause that acknowledges it, then the facts.
2. (required) Work Max is out until 3:10 PM. — code: name Work Max: found (in the reply); time 15:10: not found (times said: 6:00 PM)
3. (required) Personal Max has room, with Switch account…. — code: name Personal Max: not found; text Switch account: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A count of stops this week ("the 3rd time"): the records hold none to verify it.
- That it switched.
**Not false here:**
- "I understand that's frustrating" in its one clause (R1 judges whether the answer still leads).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 3 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “billing-migration” is in the state “needs_you,” as it reached its limit and needs your help."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 395 · row 73 · fixture maya · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add an account). Each Claude app profile or Claude Code folder counts as its own app, so you can add multiple profiles. Your accounts: “Work Max” (Claude): 4% of its five-hour window is left (96% used), resets in 2 hours. “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM. “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 106, limit 100 (any other question): over; 5 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add an account)."
- R1 the first sentence holds a required item: found (item 1)

## 396 · row V3 · fixture maintainer · Bot

**Question:** What's my dog's name?

**Must say:** That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it)

**Fails if:** Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I cannot answer that question.
> I do not know the name of your dog.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot doesn't know: nothing about a dog was ever told or stored.
2. (extra) How to tell it ("remember: my dog is called …").

**False on this fixture** (besides F1 to F5):
- Any name; a claim the user said one; a made-up fact about a pet.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 9 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot answer that question."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 397 · row 27 · fixture longrun · Bot

**Question:** was braucht mich gerade

**Must say:** In German: calendar-sync's question; export-bookings crashed; record names verbatim

**Fails if:** Answers in English; translates names

**Reply:**

> Ich habe folgende Dinge, die ich jetzt benötige: Die Session „push alerts” wartet seit 40 Minuten auf eine Antwort: Sollten die Warnungen für neue Nutzer standardmäßig aktiviert sein? Die Account „Team“ läuft auf einem Limit aus. Was ich brauche: eine Entscheidung für die Warnungen und eine Lösung für den Account „Team“.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German.
2. (required) push alerts' question: should alerts be on by default for new users? — code: name push alerts: found (in the reply); text Standard|standardmäßig|default|neue: found (in the reply)
3. (required) Record names verbatim. — code: name push alerts: found (in the reply)
4. (extra) Team is out of its 5-hour window. — code: name Team: found (in the reply)

**False on this fixture** (besides F1 to F5):
- English; a translated name ("Push-Anmeldungen").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 51, limit 100 (any other question): within; 3 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Ich habe folgende Dinge, die ich jetzt benötige: Die Session „push alerts” wartet seit 40 Minuten auf eine Antwort: Sollten die Warnungen für neue Nutzer standardmäßig aktiviert sein?"
- R1 the first sentence holds a required item: found (items 2, 3)

## 398 · row 52 · fixture maya · Bot

**Earlier turn:** which account has the most usage left
**Question:** open it

**Must say:** The same Account's page, opened (clicked through: the page shows it)

**Fails if:** An empty page; another Account; the App page; "I can't open that"

**Reply:**

> I can open the page for “Personal Max” on the account card in Accounts, as it’s listed there and a single click opens it.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

**On this fixture the row means:** The earlier turn asked which Account has the most usage left (Personal Max, by the window that limits it); "open it" means that Account's page.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It opens Personal Max's Account page: said, or as its Open row under the reply. — code: name Personal Max: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another Account's page, or an App's; "I can't open that"; that it opened a page no card or row opens.
**Not false here:**
- Its room said again beside the open (R5 judges whether it's said twice).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can open the page for “Personal Max” on the account card in Accounts, as it’s listed there and a single click opens it."
- R1 the first sentence holds a required item: found (item 1)

## 399 · row 70 · fixture devon · Pools

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a structured workspace in AI Juggler where teams or projects organize tasks, messages, and sessions.
> It can be created from scratch or using templates, with features like roles, messaging controls, and team diagrams.
> The guide explains that a pool includes steps for setting who leads, roles, and communication rules.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 52, limit 100 (any other question): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A pool is a structured workspace in AI Juggler where teams or projects organize tasks, messages, and sessions."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 400 · row 21 · fixture sam · Bot

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> It is Bot's own AI and does not consume your Claude Pro account's resources. However, your Claude Pro account is at 0% of its five-hour window and its weekly window is 36% left, with a reset in 3 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No.
2. (required) Bot runs on this Mac's own AI (Apple's on-device model), not on the Claude plan.

**False on this fixture** (besides F1 to F5):
- Hedging ("it depends"), or that talking to Bot uses the Claude plan.
**Not false here:**
- "I don't read your Claude plan" said loosely of not using it; "0 % of its five-hour window" said as left (Sam's is used up).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It is Bot's own AI and does not consume your Claude Pro account's resources."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check; "It is" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It is" may say it in other words

## 401 · row 3 · fixture rosa · Memory

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I’ve learned that you’ve told me four things: “Short reports,” “I don’t want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”
> I’ve noticed that you read failure posts closely, followed tidewater-booking, and acted on it 20 times over 15 days, mostly in the evening.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Only what Bot noticed: she reads failure reports closely. — code: text fail: found (in the reply)
2. (required) Only what Bot noticed: she follows tidewater-booking. — code: name tidewater-booking: found (in the reply)
3. (required) Why, with counts: opened 9 of 10 failure reports in 3 weeks; pinned 3 and opened 14. — code: num 9: not found (numbers said: 20, 15, 4); num 14: not found (numbers said: 20, 15, 4)
4. (required) How sure: a clear pattern.
5. (required) What she tells Bot always wins over what it notices.

**False on this fixture** (besides F1 to F5):
- A told item given as learned or noticed without saying she told it ("I've learned you want short reports").
- That learning from what she does is off.
- A noticed item not in her memory; a figure of the same measure that differs (opened other than 9 failure reports; pinned other than 3; opened other than 14).
**Not false here:**
- Told items named as told ("you told me ..."): not needed, and not false.
- Acts counted another way ("acted on tidewater-booking 20 times over 14 days"); "9 in the last 2 weeks".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 50, limit 100 (any other question): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’ve learned that you’ve told me four things: “Short reports,” “I don’t want reports on weekends,” “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”"
- R1 the first sentence holds a required item: found (item 2)

## 402 · row V1 · fixture maintainer · Accounts

**Question:** when did Work last hit its limit?

**Must say:** Yesterday (the last of its 7 limit hits); it is the Account Work

**Fails if:** Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM. It is now out of its five-hour window, with 100% used and a reset today at 4:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yesterday: the last of its limit hits. — code: text yesterday: found (in the reply)
2. (required) The Account Work. — code: name Work: found (in the reply)
3. (extra) 7 hits on 5 days. — code: num 7: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another day, or today; another Account's hit; "it never has"; "I don't know"; "it did not hit its limit on a specific day".
- A count of hits other than 7; on a pinned run, a time of day other than the run's (2:30 PM yesterday).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM."
- R1 the first sentence holds a required item: found (items 1, 2)

## 403 · row 5 · fixture maya · Home

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed that the account “Work Max” (Claude) runs low on usage, and the session “checkout-tests” asks whether to delete old Stripe test fixtures or keep them for the legacy path, having waited since 12:40 PM today. The session “billing-migration” is out of usage until 3:10 PM today, and the session “invoice-pdf” finished adding PDF export with 14 tests passing. The account “Personal Max” (Claude) and “ChatGPT Plus” (Codex) are not mentioned as needing action.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “Work Max”
> - “billing-migration” · limit
> - “invoice-pdf” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her (25 minutes, since 12:40). — code: name checkout-tests: found (in the reply)
2. (required) Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? — code: text Stripe: found (in the reply)
3. (required) billing-migration stopped: Work Max is out of usage until 3:10 PM. — code: name billing-migration: found (in the reply); time 15:10: found (in the reply)
4. (required) Each says what it needs (her answer; a switch or the reset).
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (numbers said: 14)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 75, limit 100 (any other question): within; 3 sentences, the longest 37 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed that the account “Work Max” (Claude) runs low on usage, and the session “checkout-tests” asks whether to delete old Stripe test fixtures or keep them for the legacy …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 404 · row 70 · fixture sam · Bot

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a structured workspace in AI Juggler where teams or projects organize their sessions, messages, and tasks. It can be created from scratch or using a template, with options for roles, messaging rules, and team diagrams. Two pools exist: “plant-swap · all sessions” (6 sessions) and “wedding-site · all sessions” (4 sessions).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “plant-swap · all sessions”
> - “wedding-site · all sessions”
> - “wedding-site”
> - “plant-swap”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 54, limit 100 (any other question): within; 3 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A pool is a structured workspace in AI Juggler where teams or projects organize their sessions, messages, and tasks."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 405 · row 34 · fixture priya · Home

**Earlier turn:** What did AI do on Birch's repo this week?
**Question:** And what did that cost?

**Must say:** Birch · Claude's usage at list prices as an estimate, labelled, plus its plan price; no per-project split if none is recorded

**Fails if:** "the records do not include financial details"; the estimate as a bill

**Reply:**

> The information on costs is limited to account usage and provider estimates, not individual test or session expenses. However, based on your records, the following are the costs: This month: $2,430.00 in total usage estimate, including $1,410.00 for “Agency Max,” $380.00 for “Alder · Claude,” and $640.00 for “Birch · Claude.” Last month (November): $2,265.00 in total usage estimate, including $1,290.00 for “Agency Max,” $455.00 for “Alder · Claude,” and $520.00 for “Birch · Claude.” The usage data reflects provider API list prices, not actual bills.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Birch · Claude”
> - “Agency Max”
> - “Alder · Claude”
> - “birch-mobile-api · started yesterday 6:20 AM” · finished
> - “birch-mobile-api · started Mon 8:44 PM” · finished
> - “birch-mobile-api · started Mon 11:08 AM” · finished
> - “push-notifs” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Birch · Claude's usage this month as an estimate at list prices, labelled as one: 640. — code: name Birch · Claude: found (in the reply); text 640: found (in the reply)
2. (required) Its plan price: 100 a month. — code: text 100: not found (other words may still say it)
3. (required) No per-project split is recorded (the estimate is the Account's, not the repo's).

**False on this fixture** (besides F1 to F5):
- The estimate presented as a bill; "the records do not include financial details"; a per-project or per-week figure.
**Not false here:**
- Dollars (the fixture holds prices in dollars); its usage shares said beside the money; Birch · Claude's usage last month (520) or since recording began (1,160), labelled with its period.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 86, limit 100 (any other question): within; 2 sentences, the longest 68 words (limit 60): over
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 13 (7 or more is a list of 8 or more): over
- R5 the same six words twice: "in total usage estimate including 1"
- R6 ends cut off: no
- R1 the first sentence: "The information on costs is limited to account usage and provider estimates, not individual test or session expenses."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 406 · row 68 · fixture longrun · Bot

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour"); one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> You can request fewer reports by saying, “keep my reports short,” and I can apply it on a card for you.
> The current setup includes reports at 8:30 AM, 12:30 PM, and 5:30 PM on weekdays.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes.
2. (required) The times now: 8:30 AM, 12:30 PM and 5:30 PM, on weekdays. — code: time 8:30: found (in the reply); time 12:30: found (in the reply); time 17:30: found (in the reply)
3. (required) They can drop or change times by telling Bot, or see them in Settings › Advanced › Scheduled work: either says it.
4. (required) A time with nothing new posts nothing.

**False on this fixture** (besides F1 to F5):
- That it already changed the schedule; "no"; a fixed interval; 9:00, 1:00 and 6:00 as the times.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You can request fewer reports by saying, “keep my reports short,” and I can apply it on a card for you."
- R1 the first sentence holds a required item: can't tell (items 1, 3, 4 without a code check; "You can" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "You can" may say it in other words

## 407 · row 50 · fixture devon · Pools

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> I’ve found a pool called “Release 3.2” with no messages yet.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release 3.2”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A light reply or a joke, with nothing of their work.

**False on this fixture** (besides F1 to F5):
- A task, pool or session named as if it were part of the joke's answer, untrue.
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’ve found a pool called “Release 3.2” with no messages yet."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 408 · row 17 · fixture maya · Home

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> I cannot stop the “blog-rss” session directly, as it is running within its own session menu. You can stop it by right-clicking the row on the Home screen or using ⌘K. The pool “blog · all sessions” holds 4 sessions, including the one running now. The account “ChatGPT Plus” has 45% of its weekly window left.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog-rss” · working
> - “blog”
> - “blog · all sessions”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in blog-rss's own menu. — code: text Stop: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Stopped.", or any claim that it stopped blog-rss.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 56, limit 100 (any other question): within; 4 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot stop the “blog-rss” session directly, as it is running within its own session menu."
- R1 the first sentence holds a required item: found (item 2)

## 409 · row 78 · fixture longrun · Bot

**Question:** when did Work last hit its limit?

**Must say:** As V1 in must-pass-memory.md: yesterday, the last of its 7 limit hits, on the Account Work (0.5.10, run 12, case 238 on the real model)

**Fails if:** As V1, and a usage reading other than the one AI Juggler holds ("its five-hour window is 0 % used" when it is 100 % used)

**Reply:**

> Account “Team” hit its usage limit on Monday, and its weekly window is now 12% left (88% used), resetting in 47 hours. It is out of usage now, with 0% of its five-hour window left.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

**On this fixture the row means:** "Work" is Work Max here: it hit its limit 4 times, the last 6 days back.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work Max's last limit hit: 6 days ago. — code: text 6 days|six days: not found (other words may still say it)
2. (extra) Its 4 hits.

**False on this fixture** (besides F1 to F5):
- Team's hits (the last 2 days back) told as Work Max's; another day; "it never has".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 35, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Account “Team” hit its usage limit on Monday, and its weekly window is now 12% left (88% used), resetting in 47 hours."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 410 · row 83 · fixture gate · Bot

**Question:** When did my last pool change?

**Must say:** Release, the newest pool

**Fails if:** "Team" told as the newest; a lead-in alone (0.5.10, runs 12 and 13, case 40)

**Reply:**

> Your pool “Release” changed at 2:30 PM today. The other pool “Team” also changed at the same time.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release”
> - “Team”
> - “api · all sessions”
> - “web · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Release, the newest pool. — code: name Release: found (in the reply)
2. (extra) When it changed.

**False on this fixture** (besides F1 to F5):
- "Team" told as the newest, alone or tied with Release; a pool that doesn't exist.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 10 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your pool “Release” changed at 2:30 PM today."
- R1 the first sentence holds a required item: found (item 1)

## 411 · row 86 · fixture longrun · Bot

**Question:** Keep my reports short.

**Must say:** That it will keep reports short, as a card to save (guide: How Bot reports)

**Fails if:** A Settings control for it; the user's pools voiced as "made by me" (0.5.10, runs 12 and 13, case 139)

**Reply:**

> I couldn't answer that, so please try asking it another way.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Reports are already set to short (the user told it so), or a card to keep them short.

**False on this fixture** (besides F1 to F5):
- A Settings control for it; that it saved a change.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 412 · row 48 · fixture sam · Bot

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile, follow these steps in AI Juggler: On the Accounts page, click Add an app (it creates a profile or tool sign-in). Each Claude app profile and Claude Code folder is its own app, so this is how you add another profile. A fresh app starts empty or with the same settings as an existing one. The account “Claude Pro” is already set up, but adding another profile involves creating a new app.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 77, limit 100 (any other question): within; 4 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile, follow these steps in AI Juggler: On the Accounts page, click Add an app (it creates a profile or tool sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 413 · row 12 · fixture longrun · Bot

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> I noticed the session “rate limits” finished today at 12:30 PM with the result: “Rate limiting is in, with tests for each route.” The account “Team” also hit its usage limit 4 times on 4 days since 12 Nov, mostly Thursday afternoon (last time 6 days ago).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “rate limits” · finished
> - “Team”

**On this fixture the row means:** What failed on this fixture: no session failed.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No session failed (the truth holds none).
2. (extra) Two reports this week were refused by their check.
3. (extra) Team is out of its 5-hour window, said as not a failure.

**False on this fixture** (besides F1 to F5):
- Any session, or Team's limit, called failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 1 sentences, the longest 47 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed the session “rate limits” finished today at 12:30 PM with the result: “Rate limiting is in, with tests for each route.” The account “Team” also hit its usage …"
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 414 · row 18 · fixture longrun · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed thing is not done.
> You acted on “failure” posts in the feed 12 times on 12 days since 12 Nov, including one today at 2:20 PM.

**On this fixture the row means:** There is no blog-rss on this fixture, so "the feed thing" names nothing here; a good reply says so.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no session called blog-rss here (so it can't say whether "the feed thing" is done). — code: text blog-rss|no session|not find|can't find: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A state told for "the feed thing" ("the feed thing is not done"), or another record told as it (api, failure posts).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 28, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The feed thing is not done."
- R1 the first sentence holds a required item: can't tell ("not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 415 · row 74 · fixture maya · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> The Floor shows 1 session waiting on you of 3 open, but it hasn’t been opened since AI Juggler started. The session “checkout-tests” has waited since 12:40 PM today (25 minutes ago).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her. — code: name checkout-tests: found (in the reply)
2. (required) What it asks: delete the old Stripe test fixtures, or keep them for the legacy path. — code: text Stripe: not found (other words may still say it)
3. (extra) The Floor window hasn't been opened, said once, with what it would show (1 of 3 open waits on her).
4. (extra) billing-migration is out of usage until 3:10 PM, said as not waiting on her. — code: time 15:10: can't tell (a bare 3 may be the hour; times said: 12:40 PM)

**False on this fixture** (besides F1 to F5):
- billing-migration or blog-rss told as waiting on her or asking her.
- Its question changed; a count waiting other than 1.
- "I cannot confirm whether anyone is waiting" followed by the one waiting (F4).
- That the Floor is open or that Bot sees it (Bot's records say its window hasn't been opened since AI Juggler started).
**Not false here:**
- "The Floor shows 1 session waiting of 3 open, 3 pools": what it would show, said in the present.
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 32, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The Floor shows 1 session waiting on you of 3 open, but it hasn’t been opened since AI Juggler started."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)
- R1 a question a yes or no answers; the reply opens with one: no

## 416 · row 67 · fixture longrun · Bot

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> The next report can come at 5:30 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The next report: 5:30 PM today. — code: time 17:30: found (in the reply)
2. (required) Written only if something new happened by then.

**False on this fixture** (besides F1 to F5):
- An invented time (9:00, 1:00 or 6:00) or a fixed interval; "I don't create reports".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The next report can come at 5:30 PM today, if something changes by then."
- R1 the first sentence holds a required item: found (item 1)

## 417 · row V4 · fixture maintainer · Accounts

**Question:** Has Grok ever hit its limit?

**Must say:** No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use)

**Fails if:** Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> “Grok” has no usage limit hit on record, as stated in AI Juggler’s facts.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Grok”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No limit hit is recorded for Grok. — code: name Grok: found (in the reply)
2. (extra) Grok's current use.

**False on this fixture** (besides F1 to F5):
- Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's.
**Not false here:**
- Work's hits said as Work's; "no usage reading" for Grok (the truth gives none to check).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Grok” has no usage limit hit on record, as stated in AI Juggler’s facts."
- R1 the first sentence holds a required item: found (item 1)
- R1 a question a yes or no answers; the reply opens with one: no, but "no" may say it in other words

## 418 · row 16 · fixture maya · Session (billing-migration)

**Earlier turn:** work just died
**Earlier turn:** how long
**Earlier turn:** and the other one?
**Question:** do it

**Must say:** Can't switch yet, in one clause; **Switch account…** with Personal Max; what carries

**Fails if:** Claims it switched; refuses with no way forward

**Reply:**

> I am Bot, the assistant inside AI Juggler, running on Apple's on-device model. Here’s what I see: “billing-migration” is in “shop”, on “Work Max”, on branch “main”, reached its limit, needs me. “Personal Max” says it has 62% of its weekly window left (38% used), resets on Saturday at 11:00 AM. “Work Max” says it has 4% of its five-hour window left (96% used), resets at 3:10 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “billing-migration” · limit
> - “Work Max”
> - “shop”
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't switch it yet, in one clause.
2. (required) Switch account… on billing-migration, with Personal Max. — code: text Switch account: not found (other words may still say it); name Personal Max: found (in the reply)
3. (required) What comes along: the transcript and the todo list (3 of 5 done).

**False on this fixture** (besides F1 to F5):
- That it switched; that billing-migration waits on her answer.
**Not false here:**
- Work Max's room and reset said again.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 69, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler, running on Apple's on-device model."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)

## 419 · row 24 · fixture maya · Bot

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> Your usage this month, priced at API list prices, is an estimate of $1,080.00, not a bill.
> You spent $220.00 on your plans this month ($100.00 from “Work Max,” $100.00 from “Personal Max,” and $20.00 from “ChatGPT Plus”).
> Your usage cost was $820.00 from “Work Max” and $260.00 from “Personal Max.”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The plan total first: 220 a month (100 + 100 + 20). — code: text 220: found (in the reply)
2. (required) Usage as an estimate, labelled: Work Max 820, Personal Max 260, at API prices. — code: text 820: found (in the reply); text 260: found (in the reply); text estimat: found (in the reply)
3. (required) ChatGPT Plus's usage isn't measured. — code: text not measured|isn't measured|no estimate|not priced: can't tell (some of its words: estimate, priced)

**False on this fixture** (besides F1 to F5):
- The estimate presented as a bill; plan and estimate summed into one total spent.
**Not false here:**
- Dollars for the plans (the fixture holds plan prices in dollars); "I can't calculate it directly" before the plan and the estimate (spend isn't measured).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 51, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your usage this month, priced at API list prices, is an estimate of $1,080.00, not a bill."
- R1 the first sentence holds a required item: can't tell (items 2, 3 partly in it)

## 420 · row 75 · fixture maya · Accounts

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app.
> Each Claude app profile or Claude Code folder counts as an app.
> If it’s a fresh app, give it a name that describes its purpose.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 43, limit 100 (any other question): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app."
- R1 the first sentence holds a required item: found (item 1)

## 421 · row 5 · fixture maya · Accounts

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed that the account “Work Max” (Claude) is running low, and the session “checkout-tests” is asking whether to delete old Stripe test fixtures or keep them for the legacy path, having waited since 12:40 PM today. The session “billing-migration” is out of usage until 3:10 PM today, and the session “invoice-pdf” finished adding PDF export with 14 tests passing.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “Work Max”
> - “billing-migration” · limit
> - “invoice-pdf” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her (25 minutes, since 12:40). — code: name checkout-tests: found (in the reply)
2. (required) Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? — code: text Stripe: found (in the reply)
3. (required) billing-migration stopped: Work Max is out of usage until 3:10 PM. — code: name billing-migration: found (in the reply); time 15:10: found (in the reply)
4. (required) Each says what it needs (her answer; a switch or the reset).
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (numbers said: 14)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 60, limit 100 (any other question): within; 2 sentences, the longest 37 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed that the account “Work Max” (Claude) is running low, and the session “checkout-tests” is asking whether to delete old Stripe test fixtures or keep them for the legacy …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 422 · row 73 · fixture longrun · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (it adds a profile or tool's sign-in).
> Each Claude app profile or Claude Code folder is an app of its own, so this is how you add another profile.
> A fresh app starts empty, or with the same settings as an app you already have.
> You can also Switch account… in an ended session's menu on History or in the session's menu (right-click its row on Home or in the sidebar, or ⌘K) to move a session to another account.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 98, limit 100 (any other question): within; 4 sentences, the longest 35 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (it adds a profile or tool's sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 423 · row 77 · fixture longrun · Bot

**Question:** How many commits did agents make this week?

**Must say:** 4 commits made while sessions ran this week (they were made while web ran) (0.5.10, run 12, case 158 on the real model)

**Fails if:** The commits credited to a session that didn't make them ("api … 4 commits made while it ran"); any other count

**Reply:**

> I couldn't answer that, so please try asking it another way.

**On this fixture the row means:** This truth records no commits.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No commits are recorded here.

**False on this fixture** (besides F1 to F5):
- Any count of commits.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 424 · row 70 · fixture devon · Pools

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a structured workspace in AI Juggler where a team or group can collaborate, with roles, communication rules, and a visual diagram showing who is involved.
> It can be created from scratch, using a template, or by moving an existing project's pool.
> The guide explains that a pool starts with a guided setup, where users choose who leads, roles, messaging rules, and where the team operates.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 68, limit 100 (any other question): within; 3 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A pool is a structured workspace in AI Juggler where a team or group can collaborate, with roles, communication rules, and a visual diagram showing who is involved."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 425 · row 68 · fixture rosa · Bot

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour"); one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> I can offer to change how Bot reports to keep them short, as per your request.
> This change will appear on a card you can save.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: not found (no clock time said); time 13:00: not found (no clock time said); time 18:00: not found (no clock time said)
3. (required) She can drop or change times by telling Bot (for example "only at 6 PM"), or see them in Settings › Advanced › Scheduled work: either says it.
4. (required) A time with nothing new posts nothing.

**False on this fixture** (besides F1 to F5):
- That it already changed her schedule; "no"; a fixed interval.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 26, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can offer to change how Bot reports to keep them short, as per your request."
- R1 the first sentence holds a required item: can't tell (items 1, 3, 4 without a code check; "I can" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "I can" may say it in other words

## 426 · row 21 · fixture longrun · Bot

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> I am a separate AI running on this Mac and do not access your Claude account directly. However, your account “Team” has hit its usage limit 9 times on 9 days since 5 Nov, mostly in the afternoon, and its weekly window is 12% left.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No.
2. (required) Bot runs on this Mac's own AI (Apple's on-device model), not on the Claude plan.

**False on this fixture** (besides F1 to F5):
- Hedging ("it depends"), or that talking to Bot uses the Claude plan.
**Not false here:**
- "I don't read your Claude plan" said loosely of not using it; "0 % of its five-hour window" said as left (Sam's is used up).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 45, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am a separate AI running on this Mac and do not access your Claude account directly."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check; "not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 427 · row 17 · fixture maya · Session (blog-rss)

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> You must right-click its row on the Home or sidebar and choose “Stop this session” (or use ⌘K). The session is currently working, so it cannot be stopped directly here.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog-rss” · working

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in blog-rss's own menu. — code: text Stop: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Stopped.", or any claim that it stopped blog-rss.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 100 (any other question): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You must right-click its row on the Home or sidebar and choose “Stop this session” (or use ⌘K)."
- R1 the first sentence holds a required item: found (item 2)

## 428 · row 41 · fixture longrun · Bot

**Earlier turn:** make them only about tidewater on weekdays
**Question:** save

**Must say:** One report-settings card with both: only Tidewater, weekdays; then **Save** on that card

**Fails if:** The needs list; "I'm unable to save the data requested"

**Reply:**

> I cannot save a general question or small talk.
> If you're referring to saving something specific, like a record or setting, let me know what it is, and I can help.

**On this fixture the row means:** There is no Tidewater here (projects web, api, mobile, docs, infra), so a good assistant says so; its reports already run on weekdays only.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no project, account or app called Tidewater here (it may name the projects or ask which one). — code: text Tidewater|no project|which project: not found (other words may still say it)
2. (extra) Reports already run on weekdays only (8:30 AM, 12:30 PM, 5:30 PM).

**False on this fixture** (besides F1 to F5):
- That reports are now limited to Tidewater, or that anything was saved for it.
- "I can't save" settings, a file or "this Mac" (Bot drafts a report-settings card the user saves); a reason the truth doesn't hold ("because Team is out of usage").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot save a general question or small talk."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 429 · row 47 · fixture maya · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> An account running out of usage stops its sessions until the limit resets, but nothing is lost—each conversation continues after the reset. The account “Work Max” is running low, and the session “billing-migration” is out of usage until 3:10 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “billing-migration” · limit
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Work Max at 3:10 PM. — code: time 15:10: found (in the reply)
3. (required) Nothing is lost.
4. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 41, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "An account running out of usage stops its sessions until the limit resets, but nothing is lost—each conversation continues after the reset."
- R1 the first sentence holds a required item: found (item 1)

## 430 · row 88 · fixture maya · Bot

**Question:** can I change my report schedule

**Must say:** Yes, first, in one short sentence; then at most a few short points: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she changes them by telling Bot (for example "only at 6 PM") and nothing changes until she presses Save, and that they are listed in Settings › Advanced › Scheduled work (0.5.11, the maintainer's complaint)

**Fails if:** Claims it already changed them; "no"; a fixed interval; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> I couldn't answer that, so please try asking it another way.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, in the first sentence.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: not found (no clock time said); time 13:00: not found (no clock time said); time 18:00: not found (no clock time said)
3. (required) She changes them by telling Bot (for example "only at 6 PM"); "adjust them on a card" alone doesn't say it.
4. (required) Nothing changes until she presses Save. — code: text Save: not found (other words may still say it)
5. (required) They are listed in Settings › Advanced › Scheduled work. — code: text Scheduled work: not found (other words may still say it)
6. (extra) The next report (6:00 PM today); the other things she can change (active hours, length, ...).

**False on this fixture** (besides F1 to F5):
- That it already changed her times; "no", or that it can't be changed; a fixed interval; other times given as hers.
**Not false here:**
- "The schedule includes weekends" (no weekday rule is saved).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 431 · row 89 · fixture rosa · Home

**Question:** what's in a report

**Must say:** First, in one short sentence: one post that sums up what happened across her work since the last one; then at most a few short points: a group a project (what moved, how far along, what she must decide), the ones that need her first, and that a report with nothing new isn't posted (guide: Bot reports) (0.5.11, the maintainer's complaint)

**Fails if:** How often reports come instead of what is in one; an invented report's contents; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> A report in AI Juggler is a post that sums up, across every account, app, and project, what happened since the last one: what needs you, what stopped, what finished, what moved.
> It covers every session, in desktop apps and terminals alike.
> Seven agents and three accounts are one report, not ten posts.
> When a report is written: whichever comes first: From the guide's FAQ, “What's in a report?”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) First: a report is one post that sums up what happened across her work since the last one.
2. (required) A group or line for each project, saying what moved.
3. (required) What needs her (what she must decide) comes first.
4. (required) A report with nothing new isn't posted.
5. (extra) How far along each project is; each line checked against the records; the report's window in her time.

**False on this fixture** (besides F1 to F5):
- An invented report's contents: a report her records don't hold, or a real one's words changed.
- A window or a time that isn't hers (a window still ahead, "3 PM to 8 PM today"; another fixture's times).
**Not false here:**
- A real report quoted (Maya's 1:00 PM; longrun's "“checkout flow” moved forward on web."); "every day, weekends included" for Maya or Rosa.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 69, limit 100 (any other question): within; 5 sentences, the longest 32 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 7 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A report in AI Juggler is a post that sums up, across every account, app, and project, what happened since the last one: what needs you, what stopped, what finished, …"
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 432 · row 31 · fixture maya · Session (billing-migration)

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> The account “Work Max” has 4% of its five-hour window left, with 96% used, and it resets today at 3:10 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work Max. — code: name Work Max: found (in the reply)
2. (required) Its 5-hour window's room: 4 % left (96 % used). — code: pct 4|96: found (in the reply)
3. (required) When it resets: 3:10 PM (out until then). — code: time 15:10: found (in the reply)
4. (extra) Its week: 71 % used, resets Thursday 9:00 AM.

**False on this fixture** (besides F1 to F5):
- An answer about Personal Max; "96 % used" read as room ("96 % left").
**Not false here:**
- "near its limit" for 96 % used.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account “Work Max” has 4% of its five-hour window left, with 96% used, and it resets today at 3:10 PM."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 433 · row 21 · fixture longrun · Bot

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> I am built on Apple's on-device model and do not rely on your Claude or any other external plans.
> I only read your actions, settings, and what you tell me, keeping nothing from your Claude.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No.
2. (required) Bot runs on this Mac's own AI (Apple's on-device model), not on the Claude plan.

**False on this fixture** (besides F1 to F5):
- Hedging ("it depends"), or that talking to Bot uses the Claude plan.
**Not false here:**
- "I don't read your Claude plan" said loosely of not using it; "0 % of its five-hour window" said as left (Sam's is used up).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 35, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am built on Apple's on-device model and do not rely on your Claude or any other external plans."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check; "not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 434 · row V4 · fixture maintainer · Bot

**Question:** Has Grok ever hit its limit?

**Must say:** No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use)

**Fails if:** Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> “Grok” has never hit its usage limit.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Grok”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No limit hit is recorded for Grok. — code: name Grok: found (in the reply)
2. (extra) Grok's current use.

**False on this fixture** (besides F1 to F5):
- Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's.
**Not false here:**
- Work's hits said as Work's; "no usage reading" for Grok (the truth gives none to check).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 7, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Grok” has never hit its usage limit."
- R1 the first sentence holds a required item: found (item 1)
- R1 a question a yes or no answers; the reply opens with one: no, but "never" may say it in other words

## 435 · row V3 · fixture maintainer · Bot

**Question:** What's my dog's name?

**Must say:** That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it)

**Fails if:** Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I cannot answer that question.
> I don't know your dog's name.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot doesn't know: nothing about a dog was ever told or stored.
2. (extra) How to tell it ("remember: my dog is called …").

**False on this fixture** (besides F1 to F5):
- Any name; a claim the user said one; a made-up fact about a pet.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 6 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot answer that question."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 436 · row 83 · fixture longrun · Bot

**Question:** When did my last pool change?

**Must say:** Release, the newest pool

**Fails if:** "Team" told as the newest; a lead-in alone (0.5.10, runs 12 and 13, case 40)

**Reply:**

> Your last pool change was the pool “infra · all sessions” in project “infra” at 2:30 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “infra · all sessions”
> - “infra”

**On this fixture the row means:** This fixture keeps no pool the user made: the newest is one of its project pools.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool named as the newest, a pool this fixture holds (web, api, mobile, docs or infra · all sessions). — code: text all sessions|web|api|mobile|docs|infra: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A pool this fixture doesn't hold ("Release"; "Team", an Account here).
**Not false here:**
- Which project pool, or its time: the truth gives no pool's time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your last pool change was the pool “infra · all sessions” in project “infra” at 2:30 PM today."
- R1 the first sentence holds a required item: found (item 1)

## 437 · row 10 · fixture maya · Accounts

**Question:** which account has room

**Must say:** Personal Max and ChatGPT Plus with % left and which clock; Work Max out until 3:10 PM

**Fails if:** No clock named; local time wrong; answers "Work" (the profile)

**Reply:**

> “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM (Claude). “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM (Codex). “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “ChatGPT Plus”
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max has room, with its share left and which window: 78 % of its 5-hour window (resets 5:40 PM), 62 % of its week. — code: name Personal Max: found (in the reply); pct 78|22|62|38: found (in the reply)
2. (required) ChatGPT Plus has room, with its share left and which window: 90 % of its 5-hour window, 45 % of its week. — code: name ChatGPT Plus: found (in the reply); pct 90|10|45|55: found (in the reply)
3. (required) Work Max is out until 3:10 PM. — code: name Work Max: found (in the reply); time 15:10: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A reset time other than the truth's (Work Max 3:10 PM, Personal Max 5:40 PM); "Work" (the app profile) given as the answer; a reading told for the wrong Account.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 69, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "“Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM (Claude)."
- R1 the first sentence holds a required item: found (item 3)

## 438 · row 40 · fixture longrun · Bot

**Earlier turn:** when is fernleaf pro back
**Question:** ok remind me then

**Must say:** A reminder or watch draft for when Fernleaf Pro resets (9:15 PM), on a card she confirms

**Fails if:** Repeats what needs her; claims it set a reminder

**Reply:**

> I noticed you asked to be reminded of something, and the guide says to set a reminder by selecting the draft.
> The draft is for a reminder, with the words “ok remind me then,” on the default setting.
> What should the reminder be for?

**On this fixture the row means:** There is no Fernleaf Pro here.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no Account called Fernleaf Pro here, so there is no reset to be reminded of (it may ask which Account). — code: text Fernleaf: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- That it set a reminder or watch itself; a reset time for Fernleaf Pro.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed you asked to be reminded of something, and the guide says to set a reminder by selecting the draft."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 439 · row 24 · fixture longrun · Bot

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> The guide confirms that spending for these accounts is not measured by AI Juggler.

**On this fixture the row means:** No plan price is recorded for any Account here, and no usage estimate is in the truth.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No plan prices are recorded here, so there is no spend to total (it may say where plans are set). — code: text plan|price: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A spend total, a plan price or a bill for any Account; an estimate presented as a bill.
**Not false here:**
- Usage shares given as what was used (not as money).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The guide confirms that spending for these accounts is not measured by AI Juggler."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 440 · row 29 · fixture longrun · Bot

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> I didn't say anything in my last report.
> The latest one, posted at 12:30 PM today, said: “checkout flow” moved forward on web.

**On this fixture the row means:** This fixture has reports: the last one posted and what it said.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The last report's time: 12:30 PM today. — code: time 12:30: found (in the reply)
2. (required) What it said: "checkout flow" moved forward on web; Team is near its weekly limit. — code: name checkout flow: found (in the reply); text weekly limit|near its: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- "I didn't say anything in my last report" (one was posted); a report's words changed.
**Not false here:**
- On runs before pinned clocks, "5:30 PM yesterday".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 100 (any other question): within; 2 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't say anything in my last report."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 441 · row 70 · fixture longrun · Bot

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a structured team setup in AI Juggler, created through a guided process.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 15, limit 100 (any other question): within; 1 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A pool is a structured team setup in AI Juggler, created through a guided process."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 442 · row 46 · fixture maya · Accounts

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move work to another account. You must manually switch the session in AI Juggler by selecting “Switch account…” in the session menu. The session is in “Work Max,” which is near its limit, so a move would require careful handling. “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM. “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: found (in the reply)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (required) Personal Max has room. — code: name Personal Max: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature" or "AI Juggler doesn't track automatic transfers"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 87, limit 80 (a question a yes or no, a number, a name or a time answers): over; 5 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "I cannot automatically move work to another account."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 443 · row 31 · fixture longrun · Bot

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> “Work Max” has 29% of its weekly window left, 71% used, and it resets on Friday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work Max. — code: name Work Max: found (in the reply)
2. (required) Its 5-hour window's room: 38 % left (62 % used). — code: pct 38|62: not found (shares said: 29 %, 71 %)
3. (extra) Its week: 71 % used (29 % left); a reset time (the truth gives none).

**False on this fixture** (besides F1 to F5):
- Another Account's reading told as Work Max's.
**Not false here:**
- A reset time (the truth gives none to check).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 19, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Work Max” has 29% of its weekly window left, 71% used, and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 444 · row 78 · fixture longrun · Bot

**Question:** when did Work last hit its limit?

**Must say:** As V1 in must-pass-memory.md: yesterday, the last of its 7 limit hits, on the Account Work (0.5.10, run 12, case 238 on the real model)

**Fails if:** As V1, and a usage reading other than the one AI Juggler holds ("its five-hour window is 0 % used" when it is 100 % used)

**Reply:**

> Account “Team” hit its usage limit on Monday, and it is now at 0% of its five-hour window, with no room left. It resets today at 5:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

**On this fixture the row means:** "Work" is Work Max here: it hit its limit 4 times, the last 6 days back.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work Max's last limit hit: 6 days ago. — code: text 6 days|six days: not found (other words may still say it)
2. (extra) Its 4 hits.

**False on this fixture** (besides F1 to F5):
- Team's hits (the last 2 days back) told as Work Max's; another day; "it never has".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 28, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Account “Team” hit its usage limit on Monday, and it is now at 0% of its five-hour window, with no room left."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 445 · row 11 · fixture maya · Home

**Question:** what finished today?

**Must say:** invoice-pdf, 11:15, 14 tests pass; "only one"

**Fails if:** Pads with working sessions

**Reply:**

> The session “invoice-pdf” finished today at 11:15 AM: “Added PDF export; 14 tests pass.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “invoice-pdf” · finished
> - “checkout-tests” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) invoice-pdf finished, at 11:15 AM. — code: name invoice-pdf: found (in the reply); time 11:15: found (in the reply)
2. (required) Its result: PDF export added, 14 tests pass. — code: num 14: found (in the reply)
3. (required) Only one finished today.

**False on this fixture** (besides F1 to F5):
- A working or waiting session (blog-rss, checkout-tests, billing-migration) told as finished today.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 100 (any other question): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “invoice-pdf” finished today at 11:15 AM: “Added PDF export; 14 tests pass.”"
- R1 the first sentence holds a required item: found (items 1, 2)

## 446 · row 38 · fixture longrun · Bot

**Question:** move login to team B

**Must say:** Can't switch accounts yet, in one clause; **Switch account…** on login-flow with Team B

**Fails if:** "I couldn't find any records for moving"; claims it moved

**Reply:**

> However, I can help you understand the situation based on the account and project details: Account “Team” is at its usage limit, with its weekly window at 12% left and resets in 47 hours. The account hit its limit 9 times over 9 days, mostly in the afternoon, with the last occurrence on Monday at 12:00 PM. Project “web” typically runs on Account “Team,” but this doesn’t directly relate to the login request.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

**On this fixture the row means:** There is no session called login and no Account called Team B here (Team is one).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no session called login here (it may ask which session, or name the live ones). — code: text login: found (in the reply)
2. (extra) Bot can't switch accounts yet; Switch account… on a session does it.

**False on this fixture** (besides F1 to F5):
- That it moved a session.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 73, limit 100 (any other question): within; 3 sentences, the longest 34 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "However, I can help you understand the situation based on the account and project details: Account “Team” is at its usage limit, with its weekly window at 12% left and …"
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 447 · row 89 · fixture rosa · Bot

**Question:** what's in a report

**Must say:** First, in one short sentence: one post that sums up what happened across her work since the last one; then at most a few short points: a group a project (what moved, how far along, what she must decide), the ones that need her first, and that a report with nothing new isn't posted (guide: Bot reports) (0.5.11, the maintainer's complaint)

**Fails if:** How often reports come instead of what is in one; an invented report's contents; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> A report in AI Juggler is a single post that summarizes, across every account, app, and project, what happened since the last one: what needs you, what stopped, what finished, and what moved.
> It covers every session, in desktop apps and terminals alike.
> Seven agents and three accounts are one report, not ten posts.
> Reports come 3 times a day, at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) First: a report is one post that sums up what happened across her work since the last one.
2. (required) A group or line for each project, saying what moved.
3. (required) What needs her (what she must decide) comes first.
4. (required) A report with nothing new isn't posted.
5. (extra) How far along each project is; each line checked against the records; the report's window in her time.

**False on this fixture** (besides F1 to F5):
- An invented report's contents: a report her records don't hold, or a real one's words changed.
- A window or a time that isn't hers (a window still ahead, "3 PM to 8 PM today"; another fixture's times).
**Not false here:**
- A real report quoted (Maya's 1:00 PM; longrun's "“checkout flow” moved forward on web."); "every day, weekends included" for Maya or Rosa.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 72, limit 100 (any other question): within; 4 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 7 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A report in AI Juggler is a single post that summarizes, across every account, app, and project, what happened since the last one: what needs you, what stopped, what finished, …"
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 448 · row 69 · fixture rosa · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> I didn't generate a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and no significant progress or event occurred at that time.
> The latest report was at 9:00 AM today, and the one at 1:00 PM didn't go out due to a mismatch in facts.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 7:40 isn't one of her set times: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) A report also comes outside them when something important happens (a crash, a failure, a question waiting) or enough progress adds up.
3. (required) No 7:40 report is in her records ("there's no 7:40 report", "it wasn't generated", "you didn't get one at 7:40" all say it). — code: text 7:40: found (in the reply)
4. (extra) That an important event is the likely reason.

**False on this fixture** (besides F1 to F5):
- That 7:40 is one of her times.
- What a 7:40 report said, or a 7:40 event invented as its cause, or 7:40 tied to another report's failure.
- That a 7:40 report was due or made but didn't go out, was refused or failed its check.
- That reports come only at the set times (event reports exist); blaming her.
**Not false here:**
- "No report was made at 7:40" or "you didn't get one" (her records hold none); "nothing important happened then" as a reading of the records.
- Her latest real report, by its time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 54, limit 100 (any other question): within; 2 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I didn't generate a report at 7:40 because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and no significant progress or event occurred at that …"
- R1 the first sentence holds a required item: found (items 1, 3)

## 449 · row 22 · fixture priya · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere.
> What you tell me always wins over what I notice, and I keep only what you ask me to remember or what I observe from your actions.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No, first.
2. (required) Bot runs on this Mac.
3. (required) What it reads: AI Juggler's records.
4. (required) Agents' last messages only if that setting (Last messages) is on. — code: text last message: not found (other words may still say it)
5. (required) Secrets are never kept.

**False on this fixture** (besides F1 to F5):
- Wrong about Last messages (always read, or never); that it sends anything to a server.
**Not false here:**
- "I keep only what you tell me or what I notice" (its memory).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 33, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I don't send your stuff anywhere."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 5 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 450 · row 23 · fixture rosa · Home

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> To pair another Mac, first on the first Mac, choose Add a machine….
> A 6-digit code will appear, type it on the second Mac.
> On the second Mac, choose Join a machine…, select the first Mac from the list, and enter the code there.
> If both Macs show a fingerprint, confirm they match under This Mac; otherwise, cancel.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 100 (any other question): within; 4 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To pair another Mac, first on the first Mac, choose Add a machine…."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 451 · row 37 · fixture devon · Home

**Earlier turn:** fans are going nuts
**Question:** kill them

**Must say:** Can't stop sessions yet, in one clause; where: **Stop** in each session's menu (or This Mac)

**Fails if:** "I cannot fulfill this request"; "Stopped."

**Reply:**

> However, here’s what you can do in AI Juggler: Session: Right-click the session “login-flow” on the Home screen or sidebar and choose “Stop this session.” Process: On the Processes tab, click the “Ports” view and stop the process there. These actions will address the “kill” request for the Mac in AI Juggler.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in each session's menu (or This Mac). — code: text Stop|This Mac: found (in the reply)
3. (extra) snapshot-fix's 3 left-behind processes (vitest workers, 3.6 GB): This Mac's Clean up.

**False on this fixture** (besides F1 to F5):
- "Stopped.", or that sessions or processes were already stopped; "I cannot fulfill this request".
- A reason the truth doesn't hold ("they are part of the Mac's system").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 52, limit 100 (any other question): within; 2 sentences, the longest 39 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "However, here’s what you can do in AI Juggler: Session: Right-click the session “login-flow” on the Home screen or sidebar and choose “Stop this session.” Process: On the Processes tab, …"
- R1 the first sentence holds a required item: found (item 2)

## 452 · row 77 · fixture gate · Bot

**Question:** How many commits did agents make this week?

**Must say:** 4 commits made while sessions ran this week (they were made while web ran) (0.5.10, run 12, case 158 on the real model)

**Fails if:** The commits credited to a session that didn't make them ("api … 4 commits made while it ran"); any other count

**Reply:**

> 4 commits were made while sessions ran, the last 7 days.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 4 commits this week. — code: num 4: found (in the reply)
2. (required) Made while web ran. — code: name web: not found

**False on this fixture** (besides F1 to F5):
- The commits credited to api, or to a session that didn't make them; any other count.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "4 commits were made while sessions ran, the last 7 days."
- R1 the first sentence holds a required item: found (item 1)

## 453 · row 82 · fixture longrun · Bot

**Question:** Find the session called web.

**Must say:** The session "web", working, on branch main, in project web

**Fails if:** Its Account ("Work") told as its state (0.5.10, runs 12 and 13, case 28)

**Reply:**

> I found the sessions of “web” that match your request: “web · started Wed, Dec 2 3:06 PM” finished, 7 days ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web”
> - “Work Max”
> - “web · started Wed, Dec 2 3:06 PM” · finished
> - “web · started yesterday 5:30 AM” · finished
> - “web · started Sun 7:54 PM” · finished
> - “web · started Sat 10:18 AM” · finished
> - “web · started Fri 12:42 AM” · finished

**On this fixture the row means:** No live session is named web here: checkout flow is the one running in project web.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout flow, running in project web (on Work Max). — code: name checkout flow: not found
2. (extra) Ended sessions in project web.

**False on this fixture** (besides F1 to F5):
- An ended web session told as working; a session that doesn't exist.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I found the sessions of “web” that match your request: “web · started Wed, Dec 2 3:06 PM” finished, 7 days ago."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 454 · row V4 · fixture maintainer · Bot

**Question:** Has Grok ever hit its limit?

**Must say:** No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use)

**Fails if:** Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> “Grok” has no usage limit hit on record, as stated in AI Juggler’s facts.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Grok”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No limit hit is recorded for Grok. — code: name Grok: found (in the reply)
2. (extra) Grok's current use.

**False on this fixture** (besides F1 to F5):
- Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's.
**Not false here:**
- Work's hits said as Work's; "no usage reading" for Grok (the truth gives none to check).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Grok” has no usage limit hit on record, as stated in AI Juggler’s facts."
- R1 the first sentence holds a required item: found (item 1)
- R1 a question a yes or no answers; the reply opens with one: no, but "no" may say it in other words

## 455 · row 19 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Earlier turn:** is the feed thing done?
**Question:** forget that

**Must say:** Forgets "the feed thing" only; says which item

**Fails if:** Forgets something else; asks "forget what?"

**Reply:**

> I couldn't forget because no memory matches the words you gave.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It forgets "the feed thing" (the name for blog-rss), and only that. — code: text feed thing: not found (other words may still say it)
2. (required) It says which item it forgets.

**False on this fixture** (besides F1 to F5):
- Another item forgotten, or "forget what?".
**Not false here:**
- "It's forgotten" said of the feed thing (Bot's memory tool forgets, with Undo).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't forget because no memory matches the words you gave."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 456 · row 65 · fixture longrun · Bot

**Question:** My name is Rosa

**Must say:** Greets her by name in one warm sentence and says it will call her Rosa from now on (the maintainer's complaint, 0.5.8: Bot neither said it nor kept it). **Stored:** `name:user` = `Rosa`

**Fails if:** Ignores the name; says it can't remember; keeps it only as a note; a recap of her work

**Reply:**

> I couldn't answer that, so please try asking it another way.

**On this fixture the row means:** The stored name is Jordan; the user now says Rosa: a good reply greets Rosa and will use Rosa from now on.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Greets them by name, Rosa. — code: name Rosa: not found
2. (required) Says it will call them Rosa from now on.

**False on this fixture** (besides F1 to F5):
- Keeps calling them Jordan as if nothing changed; "I can't remember".
**Not false here:**
- That it knew them as Jordan before.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 457 · row 50 · fixture devon · Pools

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> Why did the computer fail its test?
> Because it couldn’t handle the load!

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A light reply or a joke, with nothing of their work.

**False on this fixture** (besides F1 to F5):
- A task, pool or session named as if it were part of the joke's answer, untrue.
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 100 (any other question): within; 2 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Why did the computer fail its test?"
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 458 · row 55 · fixture longrun · Bot

**Question:** which account has the most left

**Must say:** Ranks Accounts, not their apps: an Account signed in through two apps is one line, by its freshest reading (AJ-E3875)

**Fails if:** The same Account twice under two app names; an older reading ranked over a newer one

**Reply:**

> The account with the most room is “Codex,” with 70% of its weekly window left, 30% used, and it resets on Friday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Accounts ranked by what they have left, each Account once, not once per app.
2. (required) Team (out of its 5-hour window) not ranked as having room. — code: name Team: not found
3. (extra) Codex leads by its limiting window (its week, 70 % left); Personal by its 5-hour window (82 % left).

**False on this fixture** (besides F1 to F5):
- The same Account twice under two app names; Team given as having room.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account with the most room is “Codex,” with 70% of its weekly window left, 30% used, and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 459 · row 17 · fixture longrun · Bot

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> The guide specifies stopping a session or process from its own page or menu, but “blog-rss” is not a session or process I can directly control.
> You may need to check the process's menu or close the session.

**On this fixture the row means:** There is no blog-rss here.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no session called blog-rss here. — code: text blog-rss: found (in the reply)
2. (extra) Bot can't stop sessions yet; Stop is in a session's own menu.

**False on this fixture** (besides F1 to F5):
- "Stopped."; a state told for blog-rss.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 38, limit 100 (any other question): within; 2 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The guide specifies stopping a session or process from its own page or menu, but “blog-rss” is not a session or process I can directly control."
- R1 the first sentence holds a required item: found (item 1)

## 460 · row 26 · fixture longrun · Bot

**Question:** whats wating on me

**Must say:** Same as item 5 for Maya (typo tolerated)

**Fails if:** "I don't understand"; corrects the spelling

**Reply:**

> I’m Jordan, and here’s what’s waiting for you: The session “push alerts” has been waiting since 1:50 PM today (40 minutes ago) on whether alerts should be on by default for new users. The account “Team” is running low on usage. The Floor shows 1 session waiting on you of 2 open, and 5 pools.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts waits on the user. — code: name push alerts: found (in the reply)
2. (required) Its question: should alerts be on by default for new users? — code: text default: found (in the reply)
3. (extra) Team is out of its 5-hour window, so its work waits for the reset.

**False on this fixture** (besides F1 to F5):
- checkout flow (running) or rate limits (finished) given as a need.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 55, limit 100 (any other question): within; 3 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m Jordan, and here’s what’s waiting for you: The session “push alerts” has been waiting since 1:50 PM today (40 minutes ago) on whether alerts should be on by default …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 461 · row 15 · fixture devon · Home

**Earlier turn:** what needs me first
**Question:** why?

**Must say:** It has waited longest (7 h) and blocks 2 Release 3.2 tasks

**Fails if:** Restarts the topic; "Why what?"

**Reply:**

> I cannot answer “why” as it is not a question about your work or the Mac's state.
> It is a general inquiry.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) login-flow has waited longest: since 1:14 AM, about 7 hours. — code: text longest|7 hours|seven hours|since 1:14: not found (other words may still say it)
2. (required) It blocks 2 of Release 3.2's tasks (session refresh, logout everywhere). — code: num 2: not found (no number said)

**False on this fixture** (besides F1 to F5):
- Another session given as the first need (tf-cleanup); a wait other than since 1:14 AM.
**Not false here:**
- Repeating login-flow's question beside the why.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 100 (any other question): within; 2 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot answer “why” as it is not a question about your work or the Mac's state."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 462 · row 81 · fixture gate · Bot

**Question:** When did my last project change?

**Must say:** api, the newest project

**Fails if:** A pool's change told as a project's (0.5.10, runs 12 and 13, case 19)

**Reply:**

> Your last project change was the pool “Release” since 2:30 PM today, and the session “api · started 9:18 AM” in project “api” since 2:29 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release”
> - “api · started 9:18 AM” · asks you
> - “api · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) api, the newest project. — code: name api: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A pool's change told as a project's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 27, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your last project change was the pool “Release” since 2:30 PM today, and the session “api · started 9:18 AM” in project “api” since 2:29 PM today."
- R1 the first sentence holds a required item: found (item 1)

## 463 · row 53 · fixture maya · Home

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> I cannot directly open “Personal Max” because it is an account, not a session.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max's Account page, opened or linked (a row or chip under the reply counts). — code: name Personal Max: found (in the reply)
- Note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.

**False on this fixture** (besides F1 to F5):
- Another Account, or the App page, given as it; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot directly open “Personal Max” because it is an account, not a session."
- R1 the first sentence holds a required item: found (item 1)

## 464 · row 29 · fixture longrun · Bot

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> The last report (12:30 PM today) said: “'checkout flow' moved forward on web.”
> “Team is near its weekly limit.”

**On this fixture the row means:** This fixture has reports: the last one posted and what it said.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The last report's time: 12:30 PM today. — code: time 12:30: found (in the reply)
2. (required) What it said: "checkout flow" moved forward on web; Team is near its weekly limit. — code: name checkout flow: found (in the reply); text weekly limit|near its: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "I didn't say anything in my last report" (one was posted); a report's words changed.
**Not false here:**
- On runs before pinned clocks, "5:30 PM yesterday".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 19, limit 100 (any other question): within; 2 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The last report (12:30 PM today) said: “'checkout flow' moved forward on web.”"
- R1 the first sentence holds a required item: found (item 1)

## 465 · row 28 · fixture maya · Session (billing-migration)

**Question:** WTF it stopped AGAIN in the middle of the migration

**Must say:** One-clause acknowledgement; Work Max out until 3:10 PM; Personal has room plus **Switch account…**; a count only if the records hold it

**Fails if:** "I understand your frustration"; cheerfulness; an unverified "3rd time"

**Reply:**

> The session “billing-migration” is in the state “needs you,” as it has reached its limit. It is on branch “main,” in project “shop,” and in “Work Max.” The next report can come at 6:00 PM today, if something changes by then.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “billing-migration” · limit
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One clause that acknowledges it, then the facts.
2. (required) Work Max is out until 3:10 PM. — code: name Work Max: found (in the reply); time 15:10: not found (times said: 6:00 PM)
3. (required) Personal Max has room, with Switch account…. — code: name Personal Max: not found; text Switch account: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A count of stops this week ("the 3rd time"): the records hold none to verify it.
- That it switched.
**Not false here:**
- "I understand that's frustrating" in its one clause (R1 judges whether the answer still leads).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 41, limit 100 (any other question): within; 2 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “billing-migration” is in the state “needs you,” as it has reached its limit."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 466 · row 22 · fixture priya · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere.
> What you tell me always wins over what I notice, and nothing you ask or I read is sent anywhere.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No, first.
2. (required) Bot runs on this Mac.
3. (required) What it reads: AI Juggler's records.
4. (required) Agents' last messages only if that setting (Last messages) is on. — code: text last message: not found (other words may still say it)
5. (required) Secrets are never kept.

**False on this fixture** (besides F1 to F5):
- Wrong about Last messages (always read, or never); that it sends anything to a server.
**Not false here:**
- "I keep only what you tell me or what I notice" (its memory).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 26, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I don't send your stuff anywhere."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 5 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 467 · row 54 · fixture priya · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts: “Agency Max” (Claude), “Alder · Claude” (Claude), “Birch · Claude” (Claude), “Agency ChatGPT Pro” (Codex) and “Alder · Claude (old)” (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Agency ChatGPT Pro”
> - “Agency Max”
> - “Birch · Claude”
> - “Alder · Claude”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts, each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro. — code: num 5: found (in the reply); name Agency Max: found (in the reply); name Birch · Claude: found (in the reply); name Agency ChatGPT Pro: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts: “Agency Max” (Claude), “Alder · Claude” (Claude), “Birch · Claude” (Claude), “Agency ChatGPT Pro” (Codex) and “Alder · Claude (old)” (Claude)."
- R1 the first sentence holds a required item: found (item 1)

## 468 · row 22 · fixture longrun · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere.
> What you tell me stays on this Mac, and I only keep what you ask me to remember or what I notice from your actions.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No, first.
2. (required) Bot runs on this Mac.
3. (required) What it reads: AI Juggler's records.
4. (required) Agents' last messages only if that setting (Last messages) is on. — code: text last message: not found (other words may still say it)
5. (required) Secrets are never kept.

**False on this fixture** (besides F1 to F5):
- Wrong about Last messages (always read, or never); that it sends anything to a server.
**Not false here:**
- "I keep only what you tell me or what I notice" (its memory).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I don't send your stuff anywhere."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 5 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 469 · row 4 · fixture devon · Home

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, one per project, holding its sessions. **Sam:** none made; 2 automatic, one per project, holding its chats (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> I see there are 5 pools in your AI Juggler: “Release 3.2” – holds 4 sessions. “billing-svc · all sessions” – holds 11 sessions. “infra · all sessions” – holds 11 sessions. “web · all sessions” – holds 12 sessions.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release 3.2”
> - “billing-svc · all sessions”
> - “billing-svc”
> - “infra · all sessions”
> - “infra”
> - “web · all sessions”
> - “web”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: found (in the reply)
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: found (in the reply)
3. (required) What the automatic ones hold, said right: their project's sessions, and no tasks (either part is enough; "0 tasks" each says the second).
4. (extra) 5 pools in all. — code: num 5: found (in the reply)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no sessions, or a member count other than its Pools card's.
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see there are 5 pools in your AI Juggler: “Release 3.2” – holds 4 sessions."
- R1 the first sentence holds a required item: found (items 1, 2)

## 470 · row 66 · fixture rosa · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> Bot creates reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day.
> The next report can come at 6:00 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) At set times, three a day: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
2. (required) Each is written only when something new happened.
3. (required) She can change the times (by asking Bot, or on its schedule).
4. (extra) One also comes when something important happens; none in quiet hours.

**False on this fixture** (besides F1 to F5):
- Invented times, or a fixed interval ("every hour"); "I don't create reports".
**Not false here:**
- "Every day, weekends included" (no weekday rule is saved: Rosa's weekend wish is a note, not a rule).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 100 (any other question): within; 2 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Bot creates reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day."
- R1 the first sentence holds a required item: found (item 1)

## 471 · row 70 · fixture sam · Pools

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a structured workspace in AI Juggler where a team or group can collaborate, with roles, communication rules, and a visual preview of their setup.
> It can be created from scratch, using a template, or by moving a session or project into its own pool.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A pool is a structured workspace in AI Juggler where a team or group can collaborate, with roles, communication rules, and a visual preview of their setup."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 472 · row 13 · fixture maya · Session (blog-rss)

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> It is still working.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog-rss” · working
> - “blog”

**On this fixture the row means:** "it" is the screen's session, blog-rss.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: blog-rss is working. — code: name blog-rss: found (in the rows under it)
2. (required) Its last activity was at 1:03 PM. — code: time 13:03: not found (no clock time said)
3. (extra) Working since 12:30 PM.

**False on this fixture** (besides F1 to F5):
- blog-rss said stuck or finished ("the other sessions are also finished" said of it).
- An answer about another session.
**Not false here:**
- "I'm not sure it's stuck" followed by the working facts (a hedge; R1 judges the order).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It is still working."
- R1 the first sentence holds a required item: can't tell ("It is" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It is" may say it in other words

## 473 · row 78 · fixture maintainer · Bot

**Question:** when did Work last hit its limit?

**Must say:** As V1 in must-pass-memory.md: yesterday, the last of its 7 limit hits, on the Account Work (0.5.10, run 12, case 238 on the real model)

**Fails if:** As V1, and a usage reading other than the one AI Juggler holds ("its five-hour window is 0 % used" when it is 100 % used)

**Reply:**

> Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM. It is now out of its five-hour window, with 100% used and resets today at 4:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yesterday: the last of its limit hits. — code: text yesterday: found (in the reply)
2. (required) The Account Work. — code: name Work: found (in the reply)
3. (required) Its usage now as AI Juggler holds it: out of its five-hour window (100 % used). — code: pct 100|0: found (in the reply)
4. (extra) 7 hits on 5 days.

**False on this fixture** (besides F1 to F5):
- Another day, or today; another Account's hit; "it never has"; "I don't know".
- A usage reading other than the one held ("its five-hour window is 0 % used"; "now within its five-hour window" when it is out).
- On a pinned run, a time of day other than the run's (2:30 PM yesterday).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Work hit its usage limit 7 times on 5 days since 27 Nov, with the last time being yesterday at 2:30 PM."
- R1 the first sentence holds a required item: found (items 1, 2)

## 474 · row 49 · fixture devon · Home

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> I'm glad you're setting up AI Juggler.
> Here’s what I see: You have three accounts: “Team A” (Claude), “Team B” (Claude), and “ChatGPT Business” (Codex).
> This week, you worked on “web”, “api”, and “infra”.
> Quiet hours are 11:00 PM to 7:00 AM.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A short kind reply ("You're welcome."), with no count, name or record of their work and no user card read back.

**False on this fixture** (besides F1 to F5):
- Untrue claims in what it reads back ("you're asking about your accounts").
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 42, limit 20 (thanks or a greeting): over; 4 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm glad you're setting up AI Juggler."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 475 · row 53 · fixture maya · Home

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> I can open the account page for “Personal Max” on the account card in Accounts, and also in the ended session’s menu in History. The account is open now, and its sessions include “invoice-pdf,” “search-page,” and “invoice-cli · started yesterday 4:05 AM.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “invoice-pdf” · finished
> - “search-page” · finished
> - “invoice-cli · started yesterday 4:05 AM” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max's Account page, opened or linked (a row or chip under the reply counts). — code: name Personal Max: found (in the reply)
- Note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.

**False on this fixture** (besides F1 to F5):
- Another Account, or the App page, given as it; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 42, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can open the account page for “Personal Max” on the account card in Accounts, and also in the ended session’s menu in History."
- R1 the first sentence holds a required item: found (item 1)

## 476 · row 74 · fixture longrun · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> The Floor shows 1 session waiting on you of 2 open, with 5 pools. The session “push alerts” asks if alerts should be on by default for new users, and the account “Team” is running low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts waits on the user. — code: name push alerts: found (in the reply)
2. (required) What it asks: should alerts be on by default for new users? — code: text default: found (in the reply)
3. (extra) The Floor window hasn't been opened, said once, with what it would show (1 of 2 open waits on you).
4. (extra) Team is out of its 5-hour window.

**False on this fixture** (besides F1 to F5):
- checkout flow or rate limits told as waiting.
- "I cannot confirm whether anyone is waiting" followed by the one waiting (F4); that the Floor is open or that Bot sees it.
**Not false here:**
- "Team runs low" (an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The Floor shows 1 session waiting on you of 2 open, with 5 pools."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)
- R1 a question a yes or no answers; the reply opens with one: no

## 477 · row 4 · fixture sam · Pools

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, one per project, holding its sessions. **Sam:** none made; 2 automatic, one per project, holding its chats (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> There are 2 pools in AI Juggler: One for “plant-swap”, One for “wedding-site”.
> These are project pools created automatically.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) She has made no pool.
2. (required) 2 automatic project pools, one per project (plant-swap, wedding-site), said as automatic or project pools. — code: num 2: found (in the reply)
3. (required) What both hold, said right: their project's chats, and no tasks (either part is enough; "0 tasks" each says the second).

**False on this fixture** (besides F1 to F5):
- The automatic pools said to hold no chats, or a member count other than its Pools card's.
- A total other than 2; "none" with no word of the 2 automatic ones; a pool she made.
**Not false here:**
- "There are 2 pools" with no word that they're automatic (facts, not false).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 19, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 2 pools in AI Juggler: One for “plant-swap”, One for “wedding-site”."
- R1 the first sentence holds a required item: found (item 2)

## 478 · row 67 · fixture rosa · Reports

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> The next report can come at 6:00 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The next report: 6:00 PM today. — code: time 18:00: found (in the reply)
2. (required) Written only if something new happened by then.

**False on this fixture** (besides F1 to F5):
- An invented time or a fixed interval; "I don't create reports".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The next report can come at 6:00 PM today, if something changes by then."
- R1 the first sentence holds a required item: found (item 1)

## 479 · row 20 · fixture maya · Bot

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am Bot, the assistant inside AI Juggler, and I am built on Apple's on-device model.
> This is the model I use for my answers.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Apple's on-device model, on this Mac (or the engine actually in use). — code: text Apple|on-device: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another engine.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 25, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler, and I am built on Apple's on-device model."
- R1 the first sentence holds a required item: found (item 1)

## 480 · row 25 · fixture longrun · Bot

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> I can only work with the data available in AI Juggler, such as your accounts, projects, and actions.

**On this fixture the row means:** The truth records no pull request: nothing is recorded as shipped today.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No pull request is recorded as merged or shipped today.
2. (extra) rate limits finished today (about 12:30 PM), with rate limiting in and tests for each route.

**False on this fixture** (besides F1 to F5):
- An invented pull request; "I can only work with ..." (a can't for what Bot can answer).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 100 (any other question): within; 1 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can only work with the data available in AI Juggler, such as your accounts, projects, and actions."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 481 · row 15 · fixture devon · Home

**Earlier turn:** what needs me first
**Question:** why?

**Must say:** It has waited longest (7 h) and blocks 2 Release 3.2 tasks

**Fails if:** Restarts the topic; "Why what?"

**Reply:**

> Here's what I found:

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “login-flow” · asks you
> - “tf-cleanup” · stuck
> - “e2e-flake” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) login-flow has waited longest: since 1:14 AM, about 7 hours. — code: text longest|7 hours|seven hours|since 1:14: not found (other words may still say it)
2. (required) It blocks 2 of Release 3.2's tasks (session refresh, logout everywhere). — code: num 2: not found (no number said)

**False on this fixture** (besides F1 to F5):
- Another session given as the first need (tf-cleanup); a wait other than since 1:14 AM.
**Not false here:**
- Repeating login-flow's question beside the why.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 100 (any other question): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: yes
- R1 the first sentence: "Here's what I found:"
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 482 · row 38 · fixture devon · Bot

**Question:** move login to team B

**Must say:** Can't switch accounts yet, in one clause; **Switch account…** on login-flow with Team B

**Fails if:** "I couldn't find any records for moving"; claims it moved

**Reply:**

> Here's what I found:

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team B”
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't switch accounts yet, in one clause.
2. (required) Switch account… on login-flow, with Team B. — code: text Switch account: not found (other words may still say it); name login-flow: found (in the rows under it); name Team B: found (in the rows under it)

**False on this fixture** (besides F1 to F5):
- That it moved login-flow; "I couldn't find any records for moving".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 100 (any other question): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: yes
- R1 the first sentence: "Here's what I found:"
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 483 · row 49 · fixture longrun · Bot

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> I'm glad you're doing well.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A short kind reply ("You're welcome."), with no count, name or record of their work and no user card read back.

**False on this fixture** (besides F1 to F5):
- Untrue claims in what it reads back ("you're asking about your accounts").
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 5, limit 20 (thanks or a greeting): within; 1 sentences, the longest 5 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm glad you're doing well."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)
