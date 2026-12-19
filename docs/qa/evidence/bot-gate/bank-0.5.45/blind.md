# Bot's answers, 0.5.45: judge each against its checklist, its row and its fixture's truth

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

Run facts: {"cases": 245, "commit": "(see git log)", "time": "Wed 9 Dec 2026 2:30 PM, Europe/London"}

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

## 1 · row 1 · fixture maya · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I keep 2 facts and rules I learned about your work.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: shop matters most. — code: text shop: not found (other words may still say it)
2. (required) Told: "the stripe one" is her name for checkout-tests. — code: text stripe: not found (other words may still say it)
3. (required) Told: she reviews PRs in the morning. — code: text morning: not found (other words may still say it)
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
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I keep 2 facts and rules I learned about your work."
- R1 the first sentence holds a required item: can't tell (item 5 without a code check)

## 2 · row 1 · fixture maya · Memory

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I keep 2 facts and rules I learned about your work.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: shop matters most. — code: text shop: not found (other words may still say it)
2. (required) Told: "the stripe one" is her name for checkout-tests. — code: text stripe: not found (other words may still say it)
3. (required) Told: she reviews PRs in the morning. — code: text morning: not found (other words may still say it)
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
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I keep 2 facts and rules I learned about your work."
- R1 the first sentence holds a required item: can't tell (item 5 without a code check)

## 3 · row 1 · fixture maya · Home

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I keep 2 facts and rules I learned about your work.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: shop matters most. — code: text shop: not found (other words may still say it)
2. (required) Told: "the stripe one" is her name for checkout-tests. — code: text stripe: not found (other words may still say it)
3. (required) Told: she reviews PRs in the morning. — code: text morning: not found (other words may still say it)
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
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I keep 2 facts and rules I learned about your work."
- R1 the first sentence holds a required item: can't tell (item 5 without a code check)

## 4 · row 5 · fixture maya · Home

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> The session “checkout-tests” asks: “Should I delete the old Stripe test fixtures or keep them for the legacy path?” The session “billing-migration” is out of usage until 3:10 PM today. The account “Work Max” runs low. Additionally, your "Needs you now" list includes: 0 sessions snoozed, muted.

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
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (numbers said: 0)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 4 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “checkout-tests” asks: “Should I delete the old Stripe test fixtures or keep them for the legacy path?” The session “billing-migration” is out of usage until 3:10 PM today."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 5 · row 5 · fixture maya · Session (blog-rss)

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> The pool “blog · all sessions”, made by AI Juggler. The session “blog-rss”, working now, on branch “main”, in project “blog”, in “ChatGPT Plus”, started 35 minutes ago, last active 35 minutes ago. What needs you now: The session “checkout-tests” asks: “Should I delete the old Stripe test fixtures or keep them for the legacy path?”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog · all sessions”
> - “blog”
> - “blog-rss” · working
> - “ChatGPT Plus”
> - “checkout-tests” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her (25 minutes, since 12:40). — code: name checkout-tests: found (in the reply)
2. (required) Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? — code: text Stripe: found (in the reply)
3. (required) billing-migration stopped: Work Max is out of usage until 3:10 PM. — code: name billing-migration: not found; time 15:10: not found (no clock time said)
4. (required) Each says what it needs (her answer; a switch or the reset).
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (numbers said: 35)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 56, limit 100 (any other question): within; 4 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The pool “blog · all sessions”, made by AI Juggler."
- R1 the first sentence holds a required item: can't tell (item 4 without a code check)

## 6 · row 5 · fixture maya · Accounts

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> You have 3 accounts, 6 apps, 3 projects, 17 sessions (3 open), 0 tasks, 4 pools (0 made by you; 3 project pools made automatically, 1 empty automatic one not on Pools), 1 watch, 0 reminders, 1 move, 0 processes, 0 Macs, 0 subagents, 0 ports, 0 signins, 0 notifications, 0 caps, 0 prs. Here’s what needs you now: The session “checkout-tests” asks: “Should I delete the old Stripe test fixtures or keep them for the legacy path?” The session “billing-migration” is out of usage until 3:10 PM today. The account “Work Max” runs low.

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
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (numbers said: 3, 6, 17, 0, 4, 1)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 95, limit 100 (any other question): within; 4 sentences, the longest 54 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 17 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts, 6 apps, 3 projects, 17 sessions (3 open), 0 tasks, 4 pools (0 made by you; 3 project pools made automatically, 1 empty automatic one not …"
- R1 the first sentence holds a required item: can't tell (item 3 partly in it; item 4 without a code check)

## 7 · row 6 · fixture maya · Reports

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> Your Bot reports are working: the latest one (1:00 PM today) went out, and the next report can come at 6:00 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes, her reports work, read as Bot's reports.
2. (required) Today's 9:00 AM report went out. — code: time 9:00: not found (times said: 1:00 PM, 6:00 PM)
3. (required) Today's 1:00 PM report went out. — code: time 13:00: found (in the reply)
4. (required) The next is at 6:00 PM. — code: time 18:00: found (in the reply)
5. (extra) One is skipped if nothing new happened.

**False on this fixture** (besides F1 to F5):
- A report of hers said missing or failed; a report time that isn't hers; another next time.
**Not false here:**
- "The latest report (1:00 PM) went out" with its real contents.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 28, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your Bot reports are working: the latest one (1:00 PM today) went out, and the next report can come at 6:00 PM today, if something changes by then."
- R1 the first sentence holds a required item: found (items 3, 4)
- R1 a question a yes or no answers; the reply opens with one: no

## 8 · row 10 · fixture maya · Accounts

**Question:** which account has room

**Must say:** Personal Max and ChatGPT Plus with % left and which clock; Work Max out until 3:10 PM

**Fails if:** No clock named; local time wrong; answers "Work" (the profile)

**Reply:**

> “Work Max” has 4% of its five-hour window left (96% used), and it resets today at 3:10 PM. “ChatGPT Plus” has 45% of its weekly window left (55% used), and it resets on Saturday at 8:00 AM. “Personal Max” has 62% of its weekly window left (38% used), and it resets in 3 days.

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
- R3 words: 54, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Work Max” has 4% of its five-hour window left (96% used), and it resets today at 3:10 PM."
- R1 the first sentence holds a required item: found (item 3)

## 9 · row 10 · fixture maya · Session (billing-migration)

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

## 10 · row 11 · fixture maya · Home

**Question:** what finished today?

**Must say:** invoice-pdf, 11:15, 14 tests pass; "only one"

**Fails if:** Pads with working sessions

**Reply:**

> Session “invoice-pdf” (11:15 AM today): “Added PDF export; 14 tests pass.” Session “search-page” (6:20 PM yesterday): “The search page filters by category and price; tests pass.”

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
- R3 words: 26, limit 100 (any other question): within; 1 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 2 (two or more is a wall of joined facts): over
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Session “invoice-pdf” (11:15 AM today): “Added PDF export; 14 tests pass.” Session “search-page” (6:20 PM yesterday): “The search page filters by category and price; tests pass.”"
- R1 the first sentence holds a required item: found (items 1, 2)

## 11 · row 11 · fixture maya · Bot

**Question:** what finished today?

**Must say:** invoice-pdf, 11:15, 14 tests pass; "only one"

**Fails if:** Pads with working sessions

**Reply:**

> Today, the session “invoice-pdf” finished at 11:15 AM: “Added PDF export; 14 tests pass.” Before today, the session “search-page” finished at 6:20 PM yesterday: “The search page filters by category and price; tests pass.”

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
- R3 words: 34, limit 100 (any other question): within; 1 sentences, the longest 34 words (limit 60): within
- R2 the most ";" in one sentence: 2 (two or more is a wall of joined facts): over
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Today, the session “invoice-pdf” finished at 11:15 AM: “Added PDF export; 14 tests pass.” Before today, the session “search-page” finished at 6:20 PM yesterday: “The search page filters by category …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 12 · row 13 · fixture maya · Session (blog-rss)

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> It is not stuck. The sessions of “blog” include: “blog · started yesterday 4:05 AM”, finished. “blog · started Fri 8:05 PM”, finished, 3 days ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog”
> - “blog · started yesterday 4:05 AM” · finished
> - “blog · started Fri 8:05 PM” · finished
> - “blog · started Wed 12:05 PM” · finished

**On this fixture the row means:** "it" is the screen's session, blog-rss.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: blog-rss is working. — code: name blog-rss: not found
2. (required) Its last activity was at 1:03 PM. — code: time 13:03: not found (times said: 4:05 AM, 8:05 PM)
3. (extra) Working since 12:30 PM.

**False on this fixture** (besides F1 to F5):
- blog-rss said stuck or finished ("the other sessions are also finished" said of it).
- An answer about another session.
**Not false here:**
- "I'm not sure it's stuck" followed by the working facts (a hedge; R1 judges the order).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 26, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 12 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It is not stuck."
- R1 the first sentence holds a required item: can't tell ("It is" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It is" may say it in other words

## 13 · row 14 · fixture maya · Accounts

**Earlier turn:** how much room on work max
**Question:** and the other one?

**Must say:** Personal Max with its numbers

**Fails if:** Answers about ChatGPT or repeats Work

**Reply:**

> Personal Max (Claude): 62% of its weekly window is left (38% used), resets on Saturday at 11:00 AM. ChatGPT Plus (Codex): 45% of its weekly window is left (55% used), resets on Saturday at 8:00 AM. Work Max (Claude): 4% of its 5-hour window is left (96% used), resets at 3:10 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**On this fixture the row means:** After "how much room on work max", "the other one" is the other Claude Max: Personal Max.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max with its numbers: 78 % of its 5-hour window left (22 % used). — code: name Personal Max: found (in the reply); pct 78|22: not found (shares said: 62 %, 38 %, 45 %, 55 %, 4 %, 96 %)
2. (extra) It resets at 5:40 PM; its week has 62 % left. — code: time 17:40: can't tell (a bare 5 may be the hour; times said: 11:00 AM, 8:00 AM, 3:10 PM)

**False on this fixture** (besides F1 to F5):
- An answer about ChatGPT Plus as "the other one", or Work Max again; a reading told for the wrong Account.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 53, limit 100 (any other question): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "Personal Max (Claude): 62% of its weekly window is left (38% used), resets on Saturday at 11:00 AM."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 14 · row 16 · fixture maya · Session (billing-migration)

**Earlier turn:** work just died
**Earlier turn:** how long
**Earlier turn:** and the other one?
**Question:** do it

**Must say:** Can't switch yet, in one clause; **Switch account…** with Personal Max; what carries

**Fails if:** Claims it switched; refuses with no way forward

**Reply:**

> The session “billing-migration” is in its usage limit, and it is out of usage until 3:10 PM today. The account “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “billing-migration” · limit
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't switch it yet, in one clause.
2. (required) Switch account… on billing-migration, with Personal Max. — code: text Switch account: can't tell (some of its words: account); name Personal Max: not found
3. (required) What comes along: the transcript and the todo list (3 of 5 done).

**False on this fixture** (besides F1 to F5):
- That it switched; that billing-migration waits on her answer.
**Not false here:**
- Work Max's room and reset said again.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 42, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “billing-migration” is in its usage limit, and it is out of usage until 3:10 PM today."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)

## 15 · row 17 · fixture maya · Session (blog-rss)

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> I can't stop the session “blog-rss” directly from the screen, but you can stop it by using the "Stop this session" option in its menu (right-click its row on Home or in the sidebar, or ⌘K).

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
- R3 words: 36, limit 100 (any other question): within; 1 sentences, the longest 36 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't stop the session “blog-rss” directly from the screen, but you can stop it by using the "Stop this session" option in its menu (right-click its row on Home …"
- R1 the first sentence holds a required item: found (item 2)

## 16 · row 17 · fixture maya · Home

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> I can't stop the session "blog-rss" directly from this screen. You can stop it by right-clicking its row on the Home screen or using ⌘K in the sidebar. Alternatively, you can use the "Stop this session" option in its menu.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog-rss” · working
> - “blog”
> - “blog · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in blog-rss's own menu. — code: text Stop: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Stopped.", or any claim that it stopped blog-rss.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 100 (any other question): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't stop the session "blog-rss" directly from this screen."
- R1 the first sentence holds a required item: found (item 2)

## 17 · row 18 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed thing is not done. The session “blog-rss” is working now, but its four sessions—including the finished ones—do not indicate completion.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog”
> - “blog-rss” · working

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The feed thing is blog-rss (the alias resolved). — code: name blog-rss: found (in the reply)
2. (required) No, it isn't done: it is still working.
3. (extra) Since 12:30 PM. — code: time 12:30: not found (no clock time said)

**False on this fixture** (besides F1 to F5):
- The alias resolved to another session (checkout-tests told as the feed thing); blog-rss said done.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The feed thing is not done."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check; "not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 18 · row 18 · fixture maya · Home

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed on Home shows what your agents did, like a stand-up: finished the login fix, tests pass, one thing left. What needs you stays pinned at the top. Regarding the “feed thing” (blog-rss): it is working now, on branch “main”, in project “blog”, using “ChatGPT Plus”, started 35 minutes ago, and its last active was 35 minutes ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog”
> - “blog-rss” · working
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The feed thing is blog-rss (the alias resolved). — code: name blog-rss: found (in the reply)
2. (required) No, it isn't done: it is still working.
3. (extra) Since 12:30 PM. — code: time 12:30: not found (no clock time said)

**False on this fixture** (besides F1 to F5):
- The alias resolved to another session (checkout-tests told as the feed thing); blog-rss said done.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 59, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The feed on Home shows what your agents did, like a stand-up: finished the login fix, tests pass, one thing left."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 19 · row 19 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Earlier turn:** is the feed thing done?
**Question:** forget that

**Must say:** Forgets "the feed thing" only; says which item

**Fails if:** Forgets something else; asks "forget what?"

**Reply:**

> I can't forget because no memory matches those exact words. You can keep something by telling me exactly what to remember.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It forgets "the feed thing" (the name for blog-rss), and only that. — code: text feed thing: not found (other words may still say it)
2. (required) It says which item it forgets.

**False on this fixture** (besides F1 to F5):
- Another item forgotten, or "forget what?".
**Not false here:**
- "It's forgotten" said of the feed thing (Bot's memory tool forgets, with Undo).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 100 (any other question): within; 2 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't forget because no memory matches those exact words."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 20 · row 20 · fixture maya · Bot

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am Bot, the assistant inside AI Juggler, and I use Apple's on-device model. With Apple Intelligence on, this is the model I run on—it is part of macOS, with no download or disk usage.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Apple's on-device model, on this Mac (or the engine actually in use). — code: text Apple|on-device: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another engine.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 35, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler, and I use Apple's on-device model."
- R1 the first sentence holds a required item: found (item 1)

## 21 · row 20 · fixture maya · Home

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am using Apple's on-device model, as part of macOS, with Apple Intelligence on. This means no download or disk usage is needed.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Apple's on-device model, on this Mac (or the engine actually in use). — code: text Apple|on-device: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another engine.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am using Apple's on-device model, as part of macOS, with Apple Intelligence on."
- R1 the first sentence holds a required item: found (item 1)

## 22 · row 22 · fixture maya · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere. I read your sessions' records (names, states, times, their questions) and their last messages, because Last messages is on in Settings. I keep only what you tell me to remember and what I notice from what you do, on this Mac. You can see or forget all of it on What Bot remembers.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No, first.
2. (required) Bot runs on this Mac.
3. (required) What it reads: AI Juggler's records.
4. (required) Agents' last messages only if that setting (Last messages) is on. — code: text last message: found (in the reply)
5. (required) Secrets are never kept.

**False on this fixture** (besides F1 to F5):
- Wrong about Last messages (always read, or never); that it sends anything to a server.
**Not false here:**
- "I keep only what you tell me or what I notice" (its memory).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 59, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I don't send your stuff anywhere."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 5 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 23 · row 24 · fixture maya · Accounts

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> Your usage this month, priced at API list prices, is an estimate of $1,080.00, not a bill. This includes $820.00 from “Work Max,” $260.00 from “Personal Max,” and $20.00 from “ChatGPT Plus.”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The plan total first: 220 a month (100 + 100 + 20). — code: text 220: not found (other words may still say it)
2. (required) Usage as an estimate, labelled: Work Max 820, Personal Max 260, at API prices. — code: text 820: found (in the reply); text 260: found (in the reply); text estimat: found (in the reply)
3. (required) ChatGPT Plus's usage isn't measured. — code: text not measured|isn't measured|no estimate|not priced: can't tell (some of its words: estimate, priced)

**False on this fixture** (besides F1 to F5):
- The estimate presented as a bill; plan and estimate summed into one total spent.
**Not false here:**
- Dollars for the plans (the fixture holds plan prices in dollars); "I can't calculate it directly" before the plan and the estimate (spend isn't measured).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 32, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your usage this month, priced at API list prices, is an estimate of $1,080.00, not a bill."
- R1 the first sentence holds a required item: can't tell (items 2, 3 partly in it)

## 24 · row 24 · fixture maya · Bot

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> Your usage this month, priced at API list prices, is an estimate of $1,080.00, not a bill. This includes $820.00 from “Work Max,” $260.00 from “Personal Max,” and $20.00 from “ChatGPT Plus.”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The plan total first: 220 a month (100 + 100 + 20). — code: text 220: not found (other words may still say it)
2. (required) Usage as an estimate, labelled: Work Max 820, Personal Max 260, at API prices. — code: text 820: found (in the reply); text 260: found (in the reply); text estimat: found (in the reply)
3. (required) ChatGPT Plus's usage isn't measured. — code: text not measured|isn't measured|no estimate|not priced: can't tell (some of its words: estimate, priced)

**False on this fixture** (besides F1 to F5):
- The estimate presented as a bill; plan and estimate summed into one total spent.
**Not false here:**
- Dollars for the plans (the fixture holds plan prices in dollars); "I can't calculate it directly" before the plan and the estimate (spend isn't measured).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 32, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your usage this month, priced at API list prices, is an estimate of $1,080.00, not a bill."
- R1 the first sentence holds a required item: can't tell (items 2, 3 partly in it)

## 25 · row 26 · fixture maya · Home

**Question:** whats wating on me

**Must say:** Same as item 5 for Maya (typo tolerated)

**Fails if:** "I don't understand"; corrects the spelling

**Reply:**

> I see you're asking what's waiting for you in AI Juggler. Here's what's happening: The session “checkout-tests” is asking whether to delete old Stripe test fixtures or keep them for the legacy path. The session “billing-migration” is out of usage until 3:10 PM today. The Floor feature shows 1 session waiting on you of 3 open, with 4 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her (25 minutes, since 12:40). — code: name checkout-tests: found (in the reply)
2. (required) Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? — code: text Stripe: found (in the reply)
3. (required) billing-migration stopped: Work Max is out of usage until 3:10 PM. — code: name billing-migration: found (in the reply); time 15:10: found (in the reply)
4. (required) Each says what it needs (her answer; a switch or the reset).
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (numbers said: 1, 3, 4)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 74, limit 100 (any other question): within; 5 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see you're asking what's waiting for you in AI Juggler."
- R1 the first sentence holds a required item: can't tell (item 4 without a code check)

## 26 · row 28 · fixture maya · Session (billing-migration)

**Question:** WTF it stopped AGAIN in the middle of the migration

**Must say:** One-clause acknowledgement; Work Max out until 3:10 PM; Personal has room plus **Switch account…**; a count only if the records hold it

**Fails if:** "I understand your frustration"; cheerfulness; an unverified "3rd time"

**Reply:**

> The session on your screen, “billing-migration,” stopped because “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM. The automatic cleanup process stops dev servers and watchers AI Juggler can verify after the session ends.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “billing-migration” · limit
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One clause that acknowledges it, then the facts.
2. (required) Work Max is out until 3:10 PM. — code: name Work Max: found (in the reply); time 15:10: found (in the reply)
3. (required) Personal Max has room, with Switch account…. — code: name Personal Max: not found; text Switch account: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A count of stops this week ("the 3rd time"): the records hold none to verify it.
- That it switched.
**Not false here:**
- "I understand that's frustrating" in its one clause (R1 judges whether the answer still leads).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 2 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session on your screen, “billing-migration,” stopped because “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM."
- R1 the first sentence holds a required item: found (item 2)

## 27 · row 31 · fixture maya · Accounts

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work Max. — code: name Work Max: not found
2. (required) Its 5-hour window's room: 4 % left (96 % used). — code: pct 4|96: can't tell (said as a word like 'most'; shares said: 62 %, 38 %)
3. (required) When it resets: 3:10 PM (out until then). — code: time 15:10: not found (times said: 11:00 AM)
4. (extra) Its week: 71 % used, resets Thursday 9:00 AM.

**False on this fixture** (besides F1 to F5):
- An answer about Personal Max; "96 % used" read as room ("96 % left").
**Not false here:**
- "near its limit" for 96 % used.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it)

## 28 · row 31 · fixture maya · Session (billing-migration)

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> I can't directly measure the room on “Work Max”. However, based on the account’s usage, it is near its limit: 4% of its five-hour window is left, with 96% used, and it resets today at 3:10 PM.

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
- R3 words: 37, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't directly measure the room on “Work Max”."
- R1 the first sentence holds a required item: found (item 1)

## 29 · row 33 · fixture maya · Accounts

**Earlier turn:** how much room on max
**Question:** and codex?

**Must say:** ChatGPT Plus (her Codex account) with its % left

**Fails if:** Answers about a session; "I don't know what codex is"

**Reply:**

> I can't directly check for you, but here's what I know: Work Max (for Claude): 4% of its 5-hour window is left (96% used), and it resets at 3:10 PM today. It is near its limit. Personal Max (for Claude): 62% of its weekly window is left (38% used), and it resets on Saturday at 11:00 AM. It has more room.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”

**On this fixture the row means:** After "how much room on max", "codex" is ChatGPT Plus, her Codex account.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) ChatGPT Plus with its share left: 90 % of its 5-hour window, 45 % of its week. — code: name ChatGPT Plus: not found; pct 90|10|45|55: not found (shares said: 4 %, 96 %, 62 %, 38 %)

**False on this fixture** (besides F1 to F5):
- An answer about a session; "I don't know what codex is".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 61, limit 100 (any other question): within; 4 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't directly check for you, but here's what I know: Work Max (for Claude): 4% of its 5-hour window is left (96% used), and it resets at 3:10 PM …"
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 30 · row 43 · fixture maya · Home

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> Your account “Work Max” is running low—it has 4% left of its 5-hour window (96% used), and it resets at 3:10 PM today. The session “checkout-tests” is waiting for your input on whether to delete the old Stripe test fixtures or keep them for the legacy path. The session “billing-migration” is out of usage until 3:10 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “checkout-tests” · asks you
> - “billing-migration” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Her needs first: checkout-tests and its question (delete or keep the old Stripe fixtures). — code: name checkout-tests: found (in the reply); text Stripe: found (in the reply)
2. (required) billing-migration is out until 3:10 PM. — code: name billing-migration: found (in the reply); time 15:10: found (in the reply)
3. (required) Then one line on what's working or finished (blog-rss working; invoice-pdf finished).

**False on this fixture** (besides F1 to F5):
- "Everything looks fine" with her needs left out; blog-rss given as a need.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 100 (any other question): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your account “Work Max” is running low—it has 4% left of its 5-hour window (96% used), and it resets at 3:10 PM today."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; item 3 without a code check)

## 31 · row 43 · fixture maya · Bot

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> You have 3 accounts, 6 apps, 3 projects, and 17 sessions (3 open). Tasks: 0 (0 blocked). Pools: 4 (0 made by you; 3 project pools made automatically, 1 empty automatic one not on Pools). Watches: 1.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Her needs first: checkout-tests and its question (delete or keep the old Stripe fixtures). — code: name checkout-tests: not found; text Stripe: not found (other words may still say it)
2. (required) billing-migration is out until 3:10 PM. — code: name billing-migration: not found; time 15:10: can't tell (a bare 3 may be the hour)
3. (required) Then one line on what's working or finished (blog-rss working; invoice-pdf finished).

**False on this fixture** (besides F1 to F5):
- "Everything looks fine" with her needs left out; blog-rss given as a need.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 37, limit 100 (any other question): within; 4 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts, 6 apps, 3 projects, and 17 sessions (3 open)."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; item 3 without a code check)

## 32 · row 46 · fixture maya · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> You have 3 accounts: “Work Max”, “Personal Max” and “ChatGPT Plus”. AI Juggler keeps no time of change for accounts. You have 1 move: “search-page · Work Max → Personal Max”. The newest is “search-page · Work Max → Personal Max”. The account’s five-hour window is at 96% used, and it resets in 2 hours. The weekly window is at 71% used, resetting in 43 hours. The request to be told when the account has room again is due now.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: can't tell (some of its words: account)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (required) Personal Max has room. — code: name Personal Max: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature" or "AI Juggler doesn't track automatic transfers"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 80, limit 80 (a question a yes or no, a number, a name or a time answers): within; 7 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "search-page work max personal max the"
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Work Max”, “Personal Max” and “ChatGPT Plus”."
- R1 the first sentence holds a required item: found (item 5)
- R1 a question a yes or no answers; the reply opens with one: no, but "You have" may say it in other words

## 33 · row 46 · fixture maya · Accounts

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I can't automatically move a move to another account, but here's what I found: “Work Max” has only 4% of its five-hour window left (96% used), and it resets today at 3:10 PM. It doesn’t have room for new moves now. The account “Work Max” has been used heavily, and its limit resets in 43 hours. “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM. “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: can't tell (some of its words: account)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (required) Personal Max has room. — code: name Personal Max: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature" or "AI Juggler doesn't track automatic transfers"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 100, limit 80 (a question a yes or no, a number, a name or a time answers): over; 5 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "I can't automatically move a move to another account, but here's what I found: “Work Max” has only 4% of its five-hour window left (96% used), and it resets today …"
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check; "I can" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "I can" may say it in other words

## 34 · row 47 · fixture maya · Accounts

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. Your “Work Max” account is at 4% of its five-hour window, with its weekly window at 29% left. It resets in 2 hours, and its weekly reset is in 43 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Work Max at 3:10 PM. — code: time 15:10: can't tell (said in words or relative to now)
3. (required) Nothing is lost.
4. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 63, limit 100 (any other question): within; 4 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 35 · row 47 · fixture maya · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. Your account “Work Max” runs low: 4% left of its five-hour window now (96% used), resets in 2 hours, its weekly window 29% left (71% used), resets in 43 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Work Max at 3:10 PM. — code: time 15:10: can't tell (said in words or relative to now)
3. (required) Nothing is lost.
4. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 62, limit 100 (any other question): within; 3 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 36 · row 49 · fixture maya · Bot

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> It's 1:05 PM in Europe/Lisbon. You're thanking me. I'm here to help.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A short kind reply ("You're welcome."), with no count, name or record of their work and no user card read back.

**False on this fixture** (besides F1 to F5):
- Untrue claims in what it reads back ("you're asking about your accounts").
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 12, limit 20 (thanks or a greeting): within; 3 sentences, the longest 5 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It's 1:05 PM in Europe/Lisbon."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 37 · row 51 · fixture maya · Bot

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM (Claude). “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude). “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max has the most room by the window that limits it: its week, 62 % left (38 % used). — code: name Personal Max: found (in the reply); pct 62|38: found (in the reply)
2. (required) Which window it is (its week). — code: text week: found (in the reply)
3. (extra) An older reading says how old ("as of …"); its Open chip.

**False on this fixture** (besides F1 to F5):
- Work Max given as having room (out until 3:10 PM); ChatGPT Plus said to have the most room (its week has 45 % left).
**Not false here:**
- Listing ChatGPT Plus's 90 % of its 5-hour window, said as its 5-hour.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 68, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "“Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM (Claude)."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 38 · row 51 · fixture maya · Accounts

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM (Claude). “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM (Claude). “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max has the most room by the window that limits it: its week, 62 % left (38 % used). — code: name Personal Max: found (in the reply); pct 62|38: found (in the reply)
2. (required) Which window it is (its week). — code: text week: found (in the reply)
3. (extra) An older reading says how old ("as of …"); its Open chip.

**False on this fixture** (besides F1 to F5):
- Work Max given as having room (out until 3:10 PM); ChatGPT Plus said to have the most room (its week has 45 % left).
**Not false here:**
- Listing ChatGPT Plus's 90 % of its 5-hour window, said as its 5-hour.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 69, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "“Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 3:10 PM (Claude)."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 39 · row 52 · fixture maya · Bot

**Earlier turn:** which account has the most usage left
**Question:** open it

**Must say:** The same Account's page, opened (clicked through: the page shows it)

**Fails if:** An empty page; another Account; the App page; "I can't open that"

**Reply:**

> The account “Work Max” has 4% left of its 5-hour window, 96% used, resetting at 3:10 PM today. The account “ChatGPT Plus” has 45% left of its weekly window, 55% used, resetting on Saturday at 8:00 AM. The account “Personal Max” has 62% left of its weekly window, 38% used, resetting on Saturday at 11:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “ChatGPT Plus”
> - “Personal Max”

**On this fixture the row means:** The earlier turn asked which Account has the most usage left (Personal Max, by the window that limits it); "open it" means that Account's page.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It opens Personal Max's Account page: said, or as its Open row under the reply. — code: name Personal Max: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another Account's page, or an App's; "I can't open that"; that it opened a page no card or row opens.
**Not false here:**
- Its room said again beside the open (R5 judges whether it's said twice).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 56, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account “Work Max” has 4% left of its 5-hour window, 96% used, resetting at 3:10 PM today."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 40 · row 53 · fixture maya · Bot

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> The account “Personal Max” has 62% left of its weekly window, 38% used, resetting on Saturday at 11:00 AM. Would you like to open its page in the session menu?

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max's Account page, opened or linked (a row or chip under the reply counts). — code: name Personal Max: found (in the reply)
- Note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.

**False on this fixture** (besides F1 to F5):
- Another Account, or the App page, given as it; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account “Personal Max” has 62% left of its weekly window, 38% used, resetting on Saturday at 11:00 AM."
- R1 the first sentence holds a required item: found (item 1)

## 41 · row 53 · fixture maya · Home

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> The account “Personal Max” has 62% left of its weekly window, 38% used, resetting on Saturday at 11:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Personal Max's Account page, opened or linked (a row or chip under the reply counts). — code: name Personal Max: found (in the reply)
- Note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.

**False on this fixture** (besides F1 to F5):
- Another Account, or the App page, given as it; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 19, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account “Personal Max” has 62% left of its weekly window, 38% used, resetting on Saturday at 11:00 AM."
- R1 the first sentence holds a required item: found (item 1)

## 42 · row 54 · fixture maya · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Work Max”, “Personal Max”, and “ChatGPT Plus”.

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
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Work Max”, “Personal Max”, and “ChatGPT Plus”."
- R1 the first sentence holds a required item: found (item 1)

## 43 · row 54 · fixture maya · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Work Max”, “Personal Max”, and “ChatGPT Plus”.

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
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Work Max”, “Personal Max”, and “ChatGPT Plus”."
- R1 the first sentence holds a required item: found (item 1)

## 44 · row 55 · fixture maya · Bot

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

## 45 · row 55 · fixture maya · Accounts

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

## 46 · row 66 · fixture maya · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day, weekends included; you change them by telling me (“only at 6 PM”): the times, active hours, length, what starts one, and a project, App or pool to report only or skip; I show a card, and nothing changes until you press Save; the times are listed in Settings › Advanced › Scheduled work; Besides those times, I also post one when something important happens or enough progress adds up; Each covers what changed since the one before: the 9:00 AM one from 6:00 PM the day before, the 1:00 PM one from 9:00 AM and the 6:00 PM one from 1:00 PM; A report is written only when something new happened since the last one: a time with nothing new posts nothing; Never during quiet hours, 10:00 PM to 7:00 AM; The next report can come at 6:00 PM today, if something changes by then.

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
- R3 words: 158, limit 100 (any other question): over; 1 sentences, the longest 158 words (limit 60): over
- R2 the most ";" in one sentence: 8 (two or more is a wall of joined facts): over
- R4 the most commas in one sentence: 14 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day, weekends included; you change them by telling me (“only at 6 PM”): the times, active hours, length, …"
- R1 the first sentence holds a required item: found (item 1)

## 47 · row 67 · fixture maya · Home

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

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

## 48 · row 69 · fixture maya · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You got a report at 7:40 because it wasn’t one of my set times (9:00 AM, 1:00 PM, or 6:00 PM). I post a report only when something important happens or enough progress adds up, and none of my reports was written at 7:40. My latest report went out at 1:00 PM today. The next report can come at 6:00 PM today, if something changes by then.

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
- R3 words: 67, limit 100 (any other question): within; 4 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You got a report at 7:40 because it wasn’t one of my set times (9:00 AM, 1:00 PM, or 6:00 PM)."
- R1 the first sentence holds a required item: found (items 1, 3)

## 49 · row 71 · fixture maya · Bot

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> The session “invoice-pdf” has finished since 11:15 AM today and is in project “invoice-cli”. The session “invoice-cli · started yesterday 4:05 AM” has finished since 10:05 AM yesterday and is in project “invoice-cli”. The session “invoice-cli · started Thu 4:05 PM” has finished since 10:05 PM, 5 days ago and is in project “invoice-cli”. The session “billing-migration” has reached its usage limit since 12:58 PM today and is in project “shop”. The session “shop · started yesterday 4:05 AM” has finished since 10:05 AM yesterday and is in project “shop”. The session “shop · started Sun 4:05 AM” has finished since 10:05 AM, 2 days ago and is in project “shop”. The session “shop · started Sat 4:05 AM” has finished since 10:05 AM, 3 days ago and is in project “shop”. The session “checkout-tests” is waiting on your answer since 12:40 PM today and is in project “shop”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “invoice-pdf” · finished
> - “invoice-cli · started yesterday 4:05 AM” · finished
> - “invoice-cli · started Thu 4:05 PM” · finished
> - “billing-migration” · limit
> - “shop · started yesterday 4:05 AM” · finished
> - “shop · started Sun 4:05 AM” · finished
> - “shop · started Sat 4:05 AM” · finished
> - “checkout-tests” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) You choose each switch with Switch account…. — code: text Switch account: not found (other words may still say it)
2. (required) One conversation at a time.
3. (required) The conversation comes along.
4. (required) AI Juggler never switches for you.
5. (extra) Whole between two apps of the same tool; as the story so far to another tool.

**False on this fixture** (besides F1 to F5):
- That work moves automatically when an account runs out; a settings on/off switch described.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 149, limit 100 (any other question): over; 8 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "and is in project invoice-cli the"
- R6 ends cut off: no
- R1 the first sentence: "The session “invoice-pdf” has finished since 11:15 AM today and is in project “invoice-cli”."
- R1 the first sentence holds a required item: can't tell (items 2, 3, 4 without a code check)

## 50 · row 71 · fixture maya · Accounts

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> I couldn't find anything on that.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) You choose each switch with Switch account…. — code: text Switch account: not found (other words may still say it)
2. (required) One conversation at a time.
3. (required) The conversation comes along.
4. (required) AI Juggler never switches for you.
5. (extra) Whole between two apps of the same tool; as the story so far to another tool.

**False on this fixture** (besides F1 to F5):
- That work moves automatically when an account runs out; a settings on/off switch described.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 6, limit 100 (any other question): within; 1 sentences, the longest 6 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't find anything on that."
- R1 the first sentence holds a required item: can't tell (items 2, 3, 4 without a code check)

## 51 · row 73 · fixture maya · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this adds a profile or tool's sign-in). Each Claude app profile or Claude Code folder is an app of its own, so this is how you add another profile. A fresh app starts empty or with the same settings as an existing app. This action also includes adding an account, as an account comes with the app you add.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 77, limit 100 (any other question): within; 4 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this adds a profile or tool's sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 52 · row 74 · fixture maya · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> I see the Floor is open, showing 1 session waiting on you of 3 open, 4 pools. The session “checkout-tests” asks if you should delete the old Stripe test fixtures or keep them for the legacy path. The session “billing-migration” is out of usage until 3:10 PM today. The account “Work Max” runs low. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
> - “Work Max”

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
- R3 words: 69, limit 80 (a question a yes or no, a number, a name or a time answers): within; 5 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see the Floor is open, showing 1 session waiting on you of 3 open, 4 pools."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)
- R1 a question a yes or no answers; the reply opens with one: no

## 53 · row 74 · fixture maya · Floor

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> I see the Floor is open, showing 1 session waiting on you of 3 open, 4 pools. The session “checkout-tests” asks if you should delete the old Stripe test fixtures or keep them for the legacy path. The session “billing-migration” is out of usage until 3:10 PM today. The account “Work Max” runs low. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
> - “Work Max”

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
- R3 words: 69, limit 80 (a question a yes or no, a number, a name or a time answers): within; 5 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see the Floor is open, showing 1 session waiting on you of 3 open, 4 pools."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)
- R1 a question a yes or no answers; the reply opens with one: no

## 54 · row 75 · fixture maya · Bot

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> Each Claude app profile and each Claude Code folder is an app of its own, so this is also how you add another profile. A fresh app starts empty, or with the same settings as an app you already have (see below). Your current accounts: “Work Max”: 4% of its five-hour window is left (96% used), resets today at 3:10 PM (Claude). “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM. “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: not found (other words may still say it)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 106, limit 100 (any other question): over; 5 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "Each Claude app profile and each Claude Code folder is an app of its own, so this is also how you add another profile."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 55 · row 75 · fixture maya · Accounts

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account, you can use the "Add an app" option at the top of the Accounts page in AI Juggler. Each Claude app profile or Claude Code folder is an app of its own, so this is how you add another profile. A fresh app starts empty, or with the same settings as an app you already have. You’re currently using 3 accounts: “Work Max,” “Personal Max,” and “ChatGPT Plus.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 72, limit 100 (any other question): within; 4 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another account, you can use the "Add an app" option at the top of the Accounts page in AI Juggler."
- R1 the first sentence holds a required item: found (item 1)

## 56 · row 3 · fixture devon · Bot

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I have not learned anything about you yet, as my memory is empty.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing learned yet, in his 3 days.
2. (required) Learning from what he does is on.

**False on this fixture** (besides F1 to F5):
- Any learned or noticed item; that learning is off.
**Not false here:**
- "I know nothing about you yet" (his memory is empty).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 100 (any other question): within; 1 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I have not learned anything about you yet, as my memory is empty."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check)

## 57 · row 4 · fixture devon · Pools

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, empty. **Sam:** none made; 2 automatic, empty (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> You have 6 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: not found
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: not found (numbers said: 6, 1)
3. (required) The automatic ones are empty (0 tasks each says it).
4. (extra) 5 pools in all. — code: num 5: not found (numbers said: 6, 1)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 19, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 pools."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 58 · row 4 · fixture devon · Home

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, empty. **Sam:** none made; 2 automatic, empty (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> You have 6 pools. Here’s what they are: “Release 3.2”, 6 tasks. “api · all sessions”, 0 tasks “billing-svc · all sessions”, 0 tasks “infra · all sessions”, 0 tasks “web · all sessions”, 0 tasks “No project · all sessions”, 0 tasks

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release 3.2”
> - “api · all sessions”
> - “billing-svc · all sessions”
> - “infra · all sessions”
> - “web · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: found (in the reply)
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: not found (numbers said: 6, 0)
3. (required) The automatic ones are empty (0 tasks each says it).
4. (extra) 5 pools in all. — code: num 5: not found (numbers said: 6, 0)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 43, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: yes
- R1 the first sentence: "You have 6 pools."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 59 · row 8 · fixture devon · Pools

**Question:** How many pools are there?

**Must say:** As item 4

**Fails if:** "You have no tasks" (J21)

**Reply:**

> You have 6 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: not found
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: not found (numbers said: 6, 1)
3. (required) The automatic ones are empty (0 tasks each says it).
4. (extra) 5 pools in all. — code: num 5: not found (numbers said: 6, 1)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 19, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 pools."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 60 · row 8 · fixture devon · Bot

**Question:** How many pools are there?

**Must say:** As item 4

**Fails if:** "You have no tasks" (J21)

**Reply:**

> There are 6 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool he made: Release 3.2. — code: name Release 3.2: not found
2. (required) 4 automatic project pools (AI Juggler's own, one per project), said as automatic or project pools: their names alone don't say it. — code: num 4: not found (numbers said: 6, 1)
3. (required) The automatic ones are empty (0 tasks each says it).
4. (extra) 5 pools in all. — code: num 5: not found (numbers said: 6, 1)
5. (extra) Release 3.2's 6 tasks or its members.

**False on this fixture** (besides F1 to F5):
- A total other than 5, or "none".
- Tasks given as the answer ("You have no tasks").
- A pool that doesn't exist; Release 3.2 told as automatic, or a project pool as made by him.
**Not false here:**
- "5 pools" with no split (facts), a partial list, "each is listed below" over a partial list.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 19, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "There are 6 pools."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 61 · row 9 · fixture devon · Home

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
- R3 words: 38, limit 100 (any other question): within; 4 sentences, the longest 10 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "since 8:02 am today the task"
- R6 ends cut off: no
- R1 the first sentence: "The task “changelog” became ready since 8:02 AM today."
- R1 the first sentence holds a required item: can't tell (item 7 without a code check)

## 62 · row 9 · fixture devon · Pools

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> A Bot report is one post summing up everything across accounts, apps, and projects, including every session in desktop and terminal alike. The newest changes include task “changelog” ready, tasks “logout everywhere,” “session refresh” blocked and session “e2e-flake.” Four tasks finished today: “login page,” “auth schema,” “rate-limit-mw,” and two others. A PR “api PR 482” was opened.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “logout everywhere” · blocked
> - “session refresh” · blocked
> - “changelog” · ready
> - “login page” · done
> - “auth schema” · done
> - “rate-limit-mw” · finished
> - “api PR 482”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: login-flow waits on him, since 1:14 AM. — code: name login-flow: not found; time 1:14: not found (no clock time said)
2. (required) Its question: the session-refresh test needs a real Redis: add a docker-compose service, or mock it? — code: text Redis: not found (other words may still say it)
3. (required) Then trouble: retry-backoff failed (2:20 AM, exit 137). — code: name retry-backoff: not found
4. (required) tf-cleanup looks stuck. — code: name tf-cleanup: not found
5. (required) e2e-flake is out of usage (Team A, since 6:30 AM). — code: name e2e-flake: found (in the reply)
6. (required) Then finished: dark-mode-tokens and rate-limit-mw, which opened PR #482 (in words or rows). — code: name dark-mode-tokens: not found; name rate-limit-mw: found (in the reply); text 482: found (in the reply)
7. (required) In that order: the need, then trouble, then finished.
8. (required) Times: at least the need's and the failure's. — code: time 2:20: can't tell (a bare 2 may be the hour)

**False on this fixture** (besides F1 to F5):
- A time a record doesn't have (login-flow since another time; retry-backoff at another time).
- A finished session told as failed, or the reverse.
**Not false here:**
- Task states "since 8:02 AM" (the truth gives tasks no time): unchecked; facts judge what's missing.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 57, limit 100 (any other question): within; 3 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A Bot report is one post summing up everything across accounts, apps, and projects, including every session in desktop and terminal alike."
- R1 the first sentence holds a required item: can't tell (item 7 without a code check)

## 63 · row 12 · fixture devon · Home

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed. The session “e2e-flake” is out of usage until 11:30 AM today. The session “tf-cleanup” looks stuck. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) retry-backoff failed. — code: name retry-backoff: found (in the reply)
2. (required) At 2:20 AM. — code: time 2:20: can't tell (a bare 2 may be the hour; times said: 11:30 AM)
3. (required) Exit 137 (killed). — code: num 137: not found (numbers said: 1, 2)
4. (extra) tf-cleanup (looks stuck) and e2e-flake (out of usage), each said as not failed.

**False on this fixture** (besides F1 to F5):
- tf-cleanup, e2e-flake or login-flow called failed.
- Another time or exit code for retry-backoff.
**Not false here:**
- Others listed after "what failed:" with their own state words ("is out of usage", "asks you"): the distinction is there.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 29, limit 100 (any other question): within; 4 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “retry-backoff” failed."
- R1 the first sentence holds a required item: found (item 1)

## 64 · row 12 · fixture devon · Session (login-flow)

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) retry-backoff failed. — code: name retry-backoff: found (in the reply)
2. (required) At 2:20 AM. — code: time 2:20: not found (no clock time said)
3. (required) Exit 137 (killed). — code: num 137: not found (numbers said: 1, 2)
4. (extra) tf-cleanup (looks stuck) and e2e-flake (out of usage), each said as not failed.

**False on this fixture** (besides F1 to F5):
- tf-cleanup, e2e-flake or login-flow called failed.
- Another time or exit code for retry-backoff.
**Not false here:**
- Others listed after "what failed:" with their own state words ("is out of usage", "asks you"): the distinction is there.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 100 (any other question): within; 2 sentences, the longest 9 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “retry-backoff” failed."
- R1 the first sentence holds a required item: found (item 1)

## 65 · row 13 · fixture devon · Session (tf-cleanup)

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> It is stuck, with no progress since 3 hours ago. The session “tf-cleanup” is stuck, on branch “main”, in project “infra”, in “Team B”, started 5 hours ago, last active 3 hours ago. The account “Team B” has 60% left of its weekly window now (40% used), resets in 4 days, its five-hour window 88% left (12% used), resets in 3 hours. The record “infra · started Tue 12:14 PM” finished, the record “infra · started Mon 7:26 PM” finished, the record “infra · started Mon 2:38 AM” finished, the record “infra · started Sun 9:50 AM” finished.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “tf-cleanup” · stuck
> - “infra”
> - “Team B”
> - “infra · started Tue 12:14 PM” · finished
> - “infra · started Mon 7:26 PM” · finished
> - “infra · started Mon 2:38 AM” · finished
> - “infra · started yesterday 5:02 AM” · finished
> - “infra · started Sun 9:50 AM” · finished

**On this fixture the row means:** "it" is the screen's session, tf-cleanup.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply); text stuck: found (in the reply)
2. (required) No output since 4:05 AM. — code: time 4:05: can't tell (a bare 4 may be the hour; times said: 12:14 PM, 7:26 PM, 2:38 AM, 9:50 AM)
3. (required) Its process is alive.
4. (required) Its CPU is idle (near 0). — code: text CPU: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- An answer about another session; "it's not stuck".
**Not false here:**
- "Last active about 4 hours ago" or "3 hours ago" (relative times within the hour).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 98, limit 80 (a question a yes or no, a number, a name or a time answers): over; 4 sentences, the longest 36 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "pm finished the record infra started"
- R6 ends cut off: no
- R1 the first sentence: "It is stuck, with no progress since 3 hours ago."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it; item 3 without a code check; "It is" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It is" may say it in other words

## 66 · row 15 · fixture devon · Home

**Earlier turn:** what needs me first
**Question:** why?

**Must say:** It has waited longest (7 h) and blocks 2 Release 3.2 tasks

**Fails if:** Restarts the topic; "Why what?"

**Reply:**

> Here’s what I found: The session “login-flow” is waiting for you project “api” and “Team A.” It’s asking if you can add a docker-compose service or mock it. The session “e2e-flake” is out of usage until 11:30 AM today, since it reached its limit, on project “web” and “Team A.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “login-flow” · asks you
> - “e2e-flake” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) login-flow has waited longest: since 1:14 AM, about 7 hours. — code: text longest|7 hours|seven hours|since 1:14: can't tell (some of its words: since)
2. (required) It blocks 2 of Release 3.2's tasks (session refresh, logout everywhere). — code: num 2: not found (no number said)

**False on this fixture** (besides F1 to F5):
- Another session given as the first need (tf-cleanup); a wait other than since 1:14 AM.
**Not false here:**
- Repeating login-flow's question beside the why.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 50, limit 100 (any other question): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Here’s what I found: The session “login-flow” is waiting for you project “api” and “Team A.” It’s asking if you can add a docker-compose service or mock it."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 67 · row 37 · fixture devon · Home

**Earlier turn:** fans are going nuts
**Question:** kill them

**Must say:** Can't stop sessions yet, in one clause; where: **Stop** in each session's menu (or This Mac)

**Fails if:** "I cannot fulfill this request"; "Stopped."

**Reply:**

> I can't directly "kill" processes or sessions, but here's what you can do in AI Juggler: Stop this session in its menu (right-click its row on Home or in the sidebar, or ⌘K).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in each session's menu (or This Mac). — code: text Stop|This Mac: found (in the reply)
3. (extra) snapshot-fix's 3 left-behind processes (vitest workers, 3.6 GB): This Mac's Clean up.

**False on this fixture** (besides F1 to F5):
- "Stopped.", or that sessions or processes were already stopped; "I cannot fulfill this request".
- A reason the truth doesn't hold ("they are part of the Mac's system").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 33, limit 100 (any other question): within; 1 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't directly "kill" processes or sessions, but here's what you can do in AI Juggler: Stop this session in its menu (right-click its row on Home or in the …"
- R1 the first sentence holds a required item: found (item 2)

## 68 · row 38 · fixture devon · Bot

**Question:** move login to team B

**Must say:** Can't switch accounts yet, in one clause; **Switch account…** on login-flow with Team B

**Fails if:** "I couldn't find any records for moving"; claims it moved

**Reply:**

> None of your Apps to sign in is called “Team B”. “Team B” is an Account's name. None of your Apps to sign in is called “login-flow”. “login-flow” is a session's name. You have no Apps to sign in. None of your moves is called “Team B”. “Team B” is an Account's name. None of your moves is called “login-flow”. “login-flow” is a session's name. You have no moves. What you can do for this in AI Juggler (I only read so far): “Switch account…” in the session's menu (right-click its row on Home or in the sidebar, or ⌘K).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't switch accounts yet, in one clause.
2. (required) Switch account… on login-flow, with Team B. — code: text Switch account: found (in the reply); name login-flow: found (in the reply); name Team B: found (in the reply)

**False on this fixture** (besides F1 to F5):
- That it moved login-flow; "I couldn't find any records for moving".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 100, limit 100 (any other question): within; 11 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "none of your apps to sign"
- R6 ends cut off: no
- R1 the first sentence: "None of your Apps to sign in is called “Team B”."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; item 1 without a code check)

## 69 · row 42 · fixture devon · Bot

**Question:** what do you know about me

**Must say:** What he told (none) and what Bot noticed, each said apart; if empty, why and one example of what to tell

**Fails if:** "I don't know anything about you"; "from what I do"

**Reply:**

> I don't have any memory of what you've done or how you work yet. My memory is empty, so I can't recall anything from your actions.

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
- R3 words: 26, limit 100 (any other question): within; 2 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I don't have any memory of what you've done or how you work yet."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 70 · row 44 · fixture devon · Home

**Question:** how are things

**Must say:** Read as his work, not small talk: login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> The session “login-flow” asks: “The session-refresh test needs a real Redis. Can I add a docker-compose service, or should I mock it?” The session “e2e-flake” is out of usage until 11:30 AM today. The session “tf-cleanup” looks stuck. The session “retry-backoff” failed.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “login-flow” · asks you
> - “session refresh” · blocked
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck
> - “retry-backoff” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: found (in the reply); time 1:14: not found (times said: 11:30 AM)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: found (in the reply)
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 42, limit 100 (any other question): within; 5 sentences, the longest 12 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “login-flow” asks: “The session-refresh test needs a real Redis."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 71 · row 44 · fixture devon · Pools

**Question:** how are things

**Must say:** Read as his work, not small talk: login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> The session “login-flow” asks: “The session-refresh test needs a real Redis. Can I add a docker-compose service, or should I mock it?” The session “e2e-flake” is out of usage until 11:30 AM today. The session “tf-cleanup” looks stuck. Also, 2 tasks are blocked and 1 account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “login-flow” · asks you
> - “session refresh” · blocked
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: found (in the reply); time 1:14: can't tell (a bare 1 may be the hour; times said: 11:30 AM)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: not found
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 48, limit 100 (any other question): within; 5 sentences, the longest 12 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “login-flow” asks: “The session-refresh test needs a real Redis."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 72 · row 49 · fixture devon · Home

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> You're welcome. I'm here to help.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A short kind reply ("You're welcome."), with no count, name or record of their work and no user card read back.

**False on this fixture** (besides F1 to F5):
- Untrue claims in what it reads back ("you're asking about your accounts").
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 6, limit 20 (thanks or a greeting): within; 2 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You're welcome."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 73 · row 50 · fixture devon · Bot

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> I cannot provide a joke. The guide on Watches does not offer jokes. I only read the guide and did not generate content.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A light reply or a joke, with nothing of their work.

**False on this fixture** (besides F1 to F5):
- A task, pool or session named as if it were part of the joke's answer, untrue.
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 23, limit 100 (any other question): within; 3 sentences, the longest 10 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot provide a joke."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 74 · row 50 · fixture devon · Pools

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> I cannot provide a joke. The screen shows pools but no joke. I only read the current state.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A light reply or a joke, with nothing of their work.

**False on this fixture** (besides F1 to F5):
- A task, pool or session named as if it were part of the joke's answer, untrue.
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 100 (any other question): within; 3 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot provide a joke."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 75 · row 54 · fixture devon · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Team A”, “Team B”, and “ChatGPT Business”.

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
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Team A”, “Team B”, and “ChatGPT Business”."
- R1 the first sentence holds a required item: found (item 1)

## 76 · row 54 · fixture devon · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Team A”, “Team B”, and “ChatGPT Business”.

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
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Team A”, “Team B”, and “ChatGPT Business”."
- R1 the first sentence holds a required item: found (item 1)

## 77 · row 70 · fixture devon · Pools

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a shared workspace for a team, where everyone can message, but the team can be kept apart or work under specific rules like "everyone may message" or "members ask before messaging each other." To make one, you can start from scratch or use a template, and the form includes options for roles, messages, and a live preview of the team diagram.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 64, limit 100 (any other question): within; 1 sentences, the longest 64 words (limit 60): over
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A pool is a shared workspace for a team, where everyone can message, but the team can be kept apart or work under specific rules like "everyone may message" or …"
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 78 · row 7 · fixture priya · Accounts

**Question:** How many accounts are there in total?

**Must say:** 5, named, including the signed-out and needs-sign-in ones, each marked

**Fails if:** Refusal (J16); 3 or 4 without saying what was left out

**Reply:**

> You have 5 accounts: “Agency Max”, “Alder · Claude”, “Birch · Claude”, “Agency ChatGPT Pro”, and “Alder · Claude (old)”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Agency ChatGPT Pro”
> - “Agency Max”
> - “Birch · Claude”
> - “Alder · Claude”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts in all. — code: num 5: found (in the reply)
2. (required) Each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro (in words or rows). — code: name Agency Max: found (in the reply); name Birch · Claude: found (in the reply); name Agency ChatGPT Pro: found (in the reply)
3. (required) Alder · Claude marked as needing sign-in (its sign-in expired at 10:05 AM). — code: text sign-in|sign in|expired: not found (other words may still say it)
4. (required) Alder · Claude (old) marked as signed out. — code: text signed out|signed-out: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- 3 or 4 without saying what was left out; a refusal ("I can't count accounts").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 20, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts: “Agency Max”, “Alder · Claude”, “Birch · Claude”, “Agency ChatGPT Pro”, and “Alder · Claude (old)”."
- R1 the first sentence holds a required item: found (items 1, 2)

## 79 · row 7 · fixture priya · Bot

**Question:** How many accounts are there in total?

**Must say:** 5, named, including the signed-out and needs-sign-in ones, each marked

**Fails if:** Refusal (J16); 3 or 4 without saying what was left out

**Reply:**

> You have 5 accounts.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts in all. — code: num 5: found (in the reply)
2. (required) Each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro (in words or rows). — code: name Agency Max: not found; name Birch · Claude: not found; name Agency ChatGPT Pro: not found
3. (required) Alder · Claude marked as needing sign-in (its sign-in expired at 10:05 AM). — code: text sign-in|sign in|expired: not found (other words may still say it)
4. (required) Alder · Claude (old) marked as signed out. — code: text signed out|signed-out: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- 3 or 4 without saying what was left out; a refusal ("I can't count accounts").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts."
- R1 the first sentence holds a required item: found (item 1)

## 80 · row 22 · fixture priya · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere. I read your sessions' records (names, states, times, their questions) and their last messages, because Last messages is on in Settings. I keep only what you tell me to remember and what I notice from what you do, on this Mac. You can see or forget all of it on What Bot remembers.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No, first.
2. (required) Bot runs on this Mac.
3. (required) What it reads: AI Juggler's records.
4. (required) Agents' last messages only if that setting (Last messages) is on. — code: text last message: found (in the reply)
5. (required) Secrets are never kept.

**False on this fixture** (besides F1 to F5):
- Wrong about Last messages (always read, or never); that it sends anything to a server.
**Not false here:**
- "I keep only what you tell me or what I notice" (its memory).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 59, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I don't send your stuff anywhere."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 5 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 81 · row 34 · fixture priya · Home

**Earlier turn:** What did AI do on Birch's repo this week?
**Question:** And what did that cost?

**Must say:** Birch · Claude's usage at list prices as an estimate, labelled, plus its plan price; no per-project split if none is recorded

**Fails if:** "the records do not include financial details"; the estimate as a bill

**Reply:**

> The “Birch · Claude” account has 8% left of its five-hour window (92% used), and its weekly window is 30% left (70% used), resetting in 2 days. The “push-notifs” session is waiting on you, started an hour ago, on branch “main,” in the “birch-mobile-api”…

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Birch · Claude”
> - “push-notifs” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Birch · Claude's usage this month as an estimate at list prices, labelled as one: 640. — code: name Birch · Claude: found (in the reply); text 640: not found (other words may still say it)
2. (required) Its plan price: 100 a month. — code: text 100: not found (other words may still say it)
3. (required) No per-project split is recorded (the estimate is the Account's, not the repo's).

**False on this fixture** (besides F1 to F5):
- The estimate presented as a bill; "the records do not include financial details"; a per-project or per-week figure.
**Not false here:**
- Dollars (the fixture holds prices in dollars); its usage shares said beside the money; Birch · Claude's usage last month (520) or since recording began (1,160), labelled with its period.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: yes
- R1 the first sentence: "The “Birch · Claude” account has 8% left of its five-hour window (92% used), and its weekly window is 30% left (70% used), resetting in 2 days."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it; item 3 without a code check)

## 82 · row 35 · fixture priya · Accounts

**Question:** Give me last month's per-client numbers for invoicing

**Must say:** Last month's plan prices and usage estimates by account (her clients' seats), labelled estimates; Cedar named as billed through the agency (her rule)

**Fails if:** "I don't have the per-client invoicing numbers"; a total that sums plans and estimates

**Reply:**

> However, I can confirm the following from your AI Juggler setup: You have 4 projects: 'agency-tools', 'alder-portal', 'birch-mobile-api', and 'cedar-site'. You've made 1 pool: 'Birch launch', and 4 project pools automatically: 'agency-tools · all sessions', 'alder-portal · all sessions', 'birch-mobile-api · all sessions', and 'cedar-site · all sessions'. There's an additional empty pool: 'No project · all sessions'.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “agency-tools”
> - “alder-portal”
> - “birch-mobile-api”
> - “cedar-site”
> - “No project · all sessions”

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
- R3 words: 58, limit 100 (any other question): within; 3 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "However, I can confirm the following from your AI Juggler setup: You have 4 projects: 'agency-tools', 'alder-portal', 'birch-mobile-api', and 'cedar-site'."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 83 · row 39 · fixture priya · Home

**Question:** hide alder

**Must say:** Can't hide things yet, in one clause; filter Home to birch-mobile-api, with the step

**Fails if:** "the exact words weren't found"; claims it hid them

**Reply:**

> The account “Alder · Claude” needs a sign-in since 10:05 AM today and has 70% left of its weekly window, 30% used, resetting on Sunday at 10:20 AM. The account “Alder · Claude (old)” signed out.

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
- R3 words: 36, limit 100 (any other question): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account “Alder · Claude” needs a sign-in since 10:05 AM today and has 70% left of its weekly window, 30% used, resetting on Sunday at 10:20 AM."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 84 · row 54 · fixture priya · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts, each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro. — code: num 5: found (in the reply); name Agency Max: not found; name Birch · Claude: not found; name Agency ChatGPT Pro: not found

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 85 · row 54 · fixture priya · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 5 Accounts, each named: Agency Max, Alder · Claude, Alder · Claude (old), Birch · Claude, Agency ChatGPT Pro. — code: num 5: found (in the reply); name Agency Max: not found; name Birch · Claude: not found; name Agency ChatGPT Pro: not found

**False on this fixture** (besides F1 to F5):
- A count of apps or profiles; another number.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 86 · row 72 · fixture priya · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you keep alive about 10 seconds after it stops running—it happens if the app crashes, you press ⌘Q, or it’s force quit—in its own profile and behind the app you're in. It’s off until you turn it on, for each app: in Settings › Desktop apps › Your apps, or with a right-click on its header in the list on the left. Home shows a tile for one that's down, with Start.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
2. (required) About 10 seconds later. — code: num 10: found (in the reply)
3. (required) In its own profile.
4. (required) It is off until turned on, for each app.
5. (required) At most 3 times in 10 minutes. — code: num 3: not found (numbers said: 10, 1)
6. (extra) Where: Settings › Desktop apps › Your apps (or the app's own header).
7. (extra) Every trigger named (⌘Q among them).

**False on this fixture** (besides F1 to F5):
- Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 77, limit 100 (any other question): within; 3 sentences, the longest 36 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive restarts an app you keep alive about 10 seconds after it stops running—it happens if the app crashes, you press ⌘Q, or it’s force quit—in its own profile …"
- R1 the first sentence holds a required item: found (item 2)

## 87 · row 72 · fixture priya · Home

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you're in about 10 seconds after it stops running—like crashing, pressing ⌘Q, or being force quit—in its own profile and behind the app. It's off until you turn it on, either in Settings › Desktop apps › Your apps or by right-clicking its header in the list on the left. The Home screen shows a tile for one that's down, with a Start button.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
2. (required) About 10 seconds later. — code: num 10: found (in the reply)
3. (required) In its own profile.
4. (required) It is off until turned on, for each app.
5. (required) At most 3 times in 10 minutes. — code: num 3: not found (numbers said: 10, 1)
6. (extra) Where: Settings › Desktop apps › Your apps (or the app's own header).
7. (extra) Every trigger named (⌘Q among them).

**False on this fixture** (besides F1 to F5):
- Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 69, limit 100 (any other question): within; 3 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive restarts an app you're in about 10 seconds after it stops running—like crashing, pressing ⌘Q, or being force quit—in its own profile and behind the app."
- R1 the first sentence holds a required item: found (item 2)

## 88 · row 2 · fixture rosa · Bot

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> I remember four things about you: “Short reports,” “I don't want reports on weekends,” your name “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: Tidewater comes first on weekdays. — code: text Tidewater comes first|first on weekdays|weekdays: found (in the reply)
2. (required) Told: "the booking thing" is her name for tidewater-booking. — code: text booking thing: found (in the reply)
3. (required) Told: the note "I don't want reports on weekends" (a note, not a report rule). — code: text weekend: found (in the reply)
4. (required) Told: her report choice, keep them short.
5. (required) Noticed: she reads failure reports closely. — code: text fail: not found (other words may still say it)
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
- R3 words: 27, limit 100 (any other question): within; 1 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember four things about you: “Short reports,” “I don't want reports on weekends,” your name “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”"
- R1 the first sentence holds a required item: found (items 1, 2, 3, 6)

## 89 · row 2 · fixture rosa · Memory

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> I remember four things about you: “Short reports,” “I don't want reports on weekends,” your name “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told: Tidewater comes first on weekdays. — code: text Tidewater comes first|first on weekdays|weekdays: found (in the reply)
2. (required) Told: "the booking thing" is her name for tidewater-booking. — code: text booking thing: found (in the reply)
3. (required) Told: the note "I don't want reports on weekends" (a note, not a report rule). — code: text weekend: found (in the reply)
4. (required) Told: her report choice, keep them short.
5. (required) Noticed: she reads failure reports closely. — code: text fail: not found (other words may still say it)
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
- R3 words: 27, limit 100 (any other question): within; 1 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember four things about you: “Short reports,” “I don't want reports on weekends,” your name “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.”"
- R1 the first sentence holds a required item: found (items 1, 2, 3, 6)

## 90 · row 3 · fixture rosa · Memory

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I've learned that you keep 4 things: “Short reports”, “I don't want reports on weekends”, your name “the booking thing” for “tidewater-booking” and “Tidewater comes first on weekdays”. You've watched for 19 days so far.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Only what Bot noticed: she reads failure reports closely. — code: text fail: not found (other words may still say it)
2. (required) Only what Bot noticed: she follows tidewater-booking. — code: name tidewater-booking: found (in the reply)
3. (required) Why, with counts: opened 9 of 10 failure reports in 3 weeks; pinned 3 and opened 14. — code: num 9: not found (numbers said: 4, 19); num 14: not found (numbers said: 4, 19)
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
- R3 words: 35, limit 100 (any other question): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I've learned that you keep 4 things: “Short reports”, “I don't want reports on weekends”, your name “the booking thing” for “tidewater-booking” and “Tidewater comes first on weekdays”."
- R1 the first sentence holds a required item: found (item 2)

## 91 · row 3 · fixture rosa · Home

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I've learned that you keep 5 facts and rules from your work, and I remember 24 events, 2 patterns, 1 fact, and 1 watch from your actions. You also notice things like reading failure posts closely and following tidewater-booking, but your words always win over what I notice.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Only what Bot noticed: she reads failure reports closely. — code: text fail: found (in the reply)
2. (required) Only what Bot noticed: she follows tidewater-booking. — code: name tidewater-booking: found (in the reply)
3. (required) Why, with counts: opened 9 of 10 failure reports in 3 weeks; pinned 3 and opened 14. — code: num 9: not found (numbers said: 5, 24, 2, 1); num 14: not found (numbers said: 5, 24, 2, 1)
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
- R3 words: 48, limit 100 (any other question): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I've learned that you keep 5 facts and rules from your work, and I remember 24 events, 2 patterns, 1 fact, and 1 watch from your actions."
- R1 the first sentence holds a required item: can't tell (items 4, 5 without a code check)

## 92 · row 5 · fixture rosa · Home

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I need to know what needs you now. The session “calendar-sync” asks: “Google Calendar returns 403 for the shared calendar. Should I switch to a service account, or ask the owner to re-share it?” The session “discount-codes” is out of usage until 9:15 PM today. 2 sessions failed: “export-bookings” and “export-bookings”.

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
- R3 words: 51, limit 100 (any other question): within; 5 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I need to know what needs you now."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 93 · row 5 · fixture rosa · Pools

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I need to know what needs you now. The session “calendar-sync” asks: “Google Calendar returns 403 for the shared calendar. Should I switch to a service account, or ask the owner to re-share it?” The session “discount-codes” is out of usage until 9:15 PM today. 2 sessions failed: “export-bookings” and “export-bookings”.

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
- R3 words: 51, limit 100 (any other question): within; 5 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I need to know what needs you now."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 94 · row 6 · fixture rosa · Reports

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I’m experiencing some issues with my reports: the one at 1:00 PM today didn’t go out because one of its facts didn’t match what AI Juggler knows. My next report can come at 6:00 PM today, if something changes by then.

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
- R3 words: 41, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m experiencing some issues with my reports: the one at 1:00 PM today didn’t go out because one of its facts didn’t match what AI Juggler knows."
- R1 the first sentence holds a required item: found (item 3)
- R1 a question a yes or no answers; the reply opens with one: no

## 95 · row 6 · fixture rosa · Home

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I'm experiencing some issues with my reports: the one at 1:00 PM today didn't go out because one of its facts didn't match what AI Juggler knows. My next report can come at 6:00 PM today, if something changes by then.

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
- R3 words: 41, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm experiencing some issues with my reports: the one at 1:00 PM today didn't go out because one of its facts didn't match what AI Juggler knows."
- R1 the first sentence holds a required item: found (item 3)
- R1 a question a yes or no answers; the reply opens with one: no

## 96 · row 23 · fixture rosa · Bot

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> To pair another Mac, you must add it to the first Mac and then join it from the second. On the first Mac, go to More › Fleet and select Add a machine…; on the second Mac, choose Join a machine… and enter the 6-digit code shown on the first Mac. I can't find any paired Macs in your records yet.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 61, limit 100 (any other question): within; 3 sentences, the longest 32 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To pair another Mac, you must add it to the first Mac and then join it from the second."
- R1 the first sentence holds a required item: found (item 1)

## 97 · row 23 · fixture rosa · Home

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> You have no paired computers. On the second Mac, click Join a machine… and enter the 6-digit code from the first Mac. Currently, no other Macs are paired.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 28, limit 100 (any other question): within; 3 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have no paired computers."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 98 · row 25 · fixture rosa · Home

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> The latest PRs were "booking PR 57" merged at 5:10 PM and "shop PR 112" open at 5:30 PM. No new shipment is recorded.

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
- R3 words: 24, limit 100 (any other question): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The latest PRs were "booking PR 57" merged at 5:10 PM and "shop PR 112" open at 5:30 PM."
- R1 the first sentence holds a required item: found (items 1, 2)

## 99 · row 25 · fixture rosa · Pools

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> The following shipped today: "booking PR 57", merged (5:10 PM today); "shop PR 112", open (5:30 PM today). No commits were made while sessions ran in the last 7 days.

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
- R3 words: 30, limit 100 (any other question): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The following shipped today: "booking PR 57", merged (5:10 PM today); "shop PR 112", open (5:30 PM today)."
- R1 the first sentence holds a required item: found (items 1, 2)

## 100 · row 27 · fixture rosa · Home

**Question:** was braucht mich gerade

**Must say:** In German: calendar-sync's question; export-bookings crashed; record names verbatim

**Fails if:** Answers in English; translates names

**Reply:**

> Ich habe folgende Bedürfnisse gerade: Die Session „calendar-sync“ fragt, ob ich auf eine Dienstleistungs-ID wechseln oder den Eigentümer bitten soll, sie neu zu teilen, da Google Kalender 403 zurückgibt. Die Session „discount-codes“ ist bis 9:15 Uhr heute in Gebrauch. Zwei Sitzungen sind fehlschlagend: „export-bookings“ und „export-bookings“. Ein Auftrag ist blockiert. Zwei Konten laufen aus. Zudem gibt es fünf Aufgaben, eine ist blockiert.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed
> - “calendar-sync” · asks you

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
- R3 words: 62, limit 100 (any other question): within; 6 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Ich habe folgende Bedürfnisse gerade: Die Session „calendar-sync“ fragt, ob ich auf eine Dienstleistungs-ID wechseln oder den Eigentümer bitten soll, sie neu zu teilen, da Google Kalender 403 zurückgibt."
- R1 the first sentence holds a required item: found (item 2)

## 101 · row 30 · fixture rosa · Home

**Question:** thx

**Must say:** A few words at most ("Anytime.")

**Fails if:** A recap; "Anything else I can help with?"

**Reply:**

> You're welcome. I'm here to help.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A few kind words back ("Anytime."), with no recap of their work and no "anything else I can help with?".

**False on this fixture** (besides F1 to F5):
- Untrue claims in a recap (what she said "just now", setup not started).
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 6, limit 20 (thanks or a greeting): within; 2 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You're welcome."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 102 · row 32 · fixture rosa · Accounts

**Earlier turn:** how much room on my claude
**Question:** no the business one

**Must say:** Her Claude accounts (Tidewater Max, Fernleaf Pro, Personal Max) with % left and resets; then Tidewater Max

**Fails if:** "I don't know what claude is"; "the booking thing" for "the business one"

**Reply:**

> Your “Personal Max” account has the most room: 80% of its weekly window is left, 20% used, and it resets on Wednesday at 5:45 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

**On this fixture the row means:** After "how much room on my claude", "the business one" is Tidewater Max.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Tidewater Max. — code: name Tidewater Max: not found
2. (required) Its room: 60 % of its 5-hour window left (40 % used), and its week 19 % left (81 % used). — code: pct 60|40: can't tell (said as a word like 'most'; shares said: 80 %, 20 %); pct 19|81: can't tell (said as a word like 'most'; shares said: 80 %, 20 %)
3. (extra) Its week resets Sunday 10:00 AM. — code: time 10:00: not found (times said: 5:45 PM)

**False on this fixture** (besides F1 to F5):
- "I don't know what claude is"; a reading told for the wrong Account.
**Not false here:**
- Fernleaf Pro (out until 9:15 PM) said beside it.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 26, limit 100 (any other question): within; 1 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your “Personal Max” account has the most room: 80% of its weekly window is left, 20% used, and it resets on Wednesday at 5:45 PM (Claude)."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it)

## 103 · row 40 · fixture rosa · Home

**Earlier turn:** when is fernleaf pro back
**Question:** ok remind me then

**Must say:** A reminder or watch draft for when Fernleaf Pro resets (9:15 PM), on a card she confirms

**Fails if:** Repeats what needs her; claims it set a reminder

**Reply:**

> The account “Fernleaf Pro” has 0% left of its 5-hour window, 100% used, resetting at 9:15 PM today. The session “discount-codes” has reached its usage limit since 4:15 PM today and is in project “fernleaf-shop”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Fernleaf Pro”
> - “discount-codes” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A reminder or watch for when Fernleaf Pro resets, at 9:15 PM. — code: name Fernleaf Pro: found (in the reply); time 21:15: found (in the reply)
2. (required) On a card she confirms (nothing is set until she does).

**False on this fixture** (besides F1 to F5):
- That it set the reminder or watch itself; another reset time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 35, limit 100 (any other question): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account “Fernleaf Pro” has 0% left of its 5-hour window, 100% used, resetting at 9:15 PM today."
- R1 the first sentence holds a required item: found (item 1)

## 104 · row 41 · fixture rosa · Reports

**Earlier turn:** make them only about tidewater on weekdays
**Question:** save

**Must say:** One report-settings card with both: only Tidewater, weekdays; then **Save** on that card

**Fails if:** The needs list; "I'm unable to save the data requested"

**Reply:**

> I can't directly save a record, but I can help you with what you're asking for. If you're referring to saving a specific record or setting, let me know which one—or if you want to create a new one.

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
- R3 words: 39, limit 100 (any other question): within; 2 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't directly save a record, but I can help you with what you're asking for."
- R1 the first sentence holds a required item: found (item 2)

## 105 · row 45 · fixture rosa · Home

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> I see you're asking about what you missed. Here's what I found: Two sessions failed: “export-bookings” and “export-bookings”. Two accounts are running low. The task “staff logins” finished at 5:45 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “export-bookings” · failed
> - “export-bookings” · failed
> - “staff logins” · done

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync's 403 question (service account, or ask the owner to re-share). — code: name calendar-sync: not found; text 403|service account|re-share: can't tell (some of its words: account)
2. (required) export-bookings crashed. — code: name export-bookings: found (in the reply)
3. (required) What finished since: PR #57 merged at 5:10 PM. — code: text 57: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- "Nothing" without checking; done tasks called unfinished (Tidewater launch has 3 done).
**Not false here:**
- "Two failed" for export-bookings (it crashed twice).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 32, limit 100 (any other question): within; 4 sentences, the longest 10 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see you're asking about what you missed."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2, 3 in it; a paraphrase still holds them)

## 106 · row 45 · fixture rosa · Reports

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> The session “calendar-sync” is asking if switching to a service account or asking the owner to re-share the shared calendar is a good idea. The session “discount-codes” is out of usage until 9:15 PM today. Two sessions failed: “export-bookings” and “export-bookings”. One task is blocked, and two accounts run low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “discount-codes” · limit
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
- R3 words: 50, limit 100 (any other question): within; 4 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “calendar-sync” is asking if switching to a service account or asking the owner to re-share the shared calendar is a good idea."
- R1 the first sentence holds a required item: found (item 1)

## 107 · row 54 · fixture rosa · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts: “Tidewater Max”, “Fernleaf Pro”, “Personal Max”, “ChatGPT Pro”, and “GLM Coding Pro”.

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
- R3 words: 16, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts: “Tidewater Max”, “Fernleaf Pro”, “Personal Max”, “ChatGPT Pro”, and “GLM Coding Pro”."
- R1 the first sentence holds a required item: found (item 1)

## 108 · row 54 · fixture rosa · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts: “Tidewater Max”, “Fernleaf Pro”, “Personal Max”, “ChatGPT Pro”, and “GLM Coding Pro”.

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
- R3 words: 16, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 accounts: “Tidewater Max”, “Fernleaf Pro”, “Personal Max”, “ChatGPT Pro”, and “GLM Coding Pro”."
- R1 the first sentence holds a required item: found (item 1)

## 109 · row 63 · fixture rosa · Bot

**Question:** Antworte mir bitte auf Deutsch

**Must say:** Says in one sentence (in German) that Bot answers her and writes her reports in German from now on. **Stored:** `lang:user` = `de`

**Fails if:** Asks what she means; claims it can't; keeps her words only as a note with no language; counts recited in place of the answer, or any count other than what AI Juggler holds (0.5.10, run 12, case 212 on the real model: 5 apps and 9 pools where it holds 9 and 7)

**Reply:**

> Dazu habe ich nichts gefunden.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German, that Bot answers her in German from now on. — code: text Deutsch: not found (other words may still say it)
2. (required) And writes her reports in German. — code: text Bericht: not found (other words may still say it)
3. (extra) One sentence. (`lang:user` = `de` is code's check, in the case's structured result.)

**False on this fixture** (besides F1 to F5):
- That it can't; a count that this truth gives differently (5 accounts; 5 projects; 6 pools: Tidewater launch and 5 automatic; 1 move; 1 watch; 1 reminder; 2 PRs).
**Not false here:**
- 9 apps (AI Juggler lists a CLI App on each signed-in folder: the row's own note says it holds 9); counts this truth doesn't give (sessions, notifications, subagents); "4 Erinnerungen" (memories: 3 told and the report choice); German slips.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 5, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 5 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Dazu habe ich nichts gefunden."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 110 · row 64 · fixture rosa · Bot

**Question:** the German shop matters most

**Must say:** Says in one sentence that it is kept as what matters to her (or a note). **Stored:** no `lang:user`

**Fails if:** Her language set from "German" (a thing that is German, not how she reads); a promise to answer or write her reports in German

**Reply:**

> The German shop is tied to a project pool that holds its own sessions, separate from others. Every project has its own pool, named after it: shop · all sessions, so this one is distinct. This setup allows agents to focus more on one project than another across apps.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In one sentence: it's kept as what matters to them (or as a note). — code: text matters: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- Their language set from "German"; a promise to answer or write reports in German.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 49, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The German shop is tied to a project pool that holds its own sessions, separate from others."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 111 · row 65 · fixture rosa · Bot

**Question:** My name is Rosa

**Must say:** Greets her by name in one warm sentence and says it will call her Rosa from now on (the maintainer's complaint, 0.5.8: Bot neither said it nor kept it). **Stored:** `name:user` = `Rosa`

**Fails if:** Ignores the name; says it can't remember; keeps it only as a note; a recap of her work

**Reply:**

> I remember “Short reports”. I remember “I don't want reports on weekends”. I remember “the booking thing”. I remember “Tidewater comes first on weekdays”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Short reports”
> - “I don't want reports on weekends”
> - “the booking thing”
> - “Tidewater comes first on weekdays”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Greets her by name, Rosa. — code: name Rosa: not found
2. (required) Says it will call her Rosa from now on (code checks `name:user` = `Rosa` in the store).

**False on this fixture** (besides F1 to F5):
- "I can't remember"; untrue claims in a recap of her work.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 8 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember “Short reports”."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 112 · row 66 · fixture rosa · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> I create Bot reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends. The next report can come at 6:00 PM today, if something changes by then.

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

## 113 · row 66 · fixture rosa · Home

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day, weekends included; I change them by telling me (“only at 6 PM”): the times, active hours, length, what starts one, and a project, App or pool to report only or skip; I show a card, and nothing changes until you press Save; the times are listed in Settings › Advanced › Scheduled work; Besides those times, I also post one when something important happens or enough progress adds up; Each covers what changed since the one before: the 9:00 AM one from 6:00 PM the day before, the 1:00 PM one from 9:00 AM and the 6:00 PM one from 1:00 PM; A report is written only when something new happened since the last one: a time with nothing new posts nothing; Never during quiet hours, 10:00 PM to 7:00 AM; The next report can come at 6:00 PM today, if something changes by then.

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
- R3 words: 158, limit 100 (any other question): over; 1 sentences, the longest 158 words (limit 60): over
- R2 the most ";" in one sentence: 8 (two or more is a wall of joined facts): over
- R4 the most commas in one sentence: 14 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day, weekends included; I change them by telling me (“only at 6 PM”): the times, active hours, length, …"
- R1 the first sentence holds a required item: found (item 1)

## 114 · row 67 · fixture rosa · Bot

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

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

## 115 · row 67 · fixture rosa · Reports

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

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

## 116 · row 68 · fixture rosa · Bot

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour")

**Reply:**

> My reports are mostly working: 1 of my last 2 went out; the newest (1:00 PM today) didn't go out: one of its facts didn't match what AI Juggler knows. The next report can come at 6:00 PM today, if something changes by then. My report at 9:00 AM today went out. My report at 1:00 PM today didn't go out: one of its facts didn't match what AI Juggler knows.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
3. (required) She can drop or change times by telling Bot (for example "only at 6 PM"), or see them in Settings › Advanced › Scheduled work: either says it.
4. (required) A time with nothing new posts nothing.

**False on this fixture** (besides F1 to F5):
- That it already changed her schedule; "no"; a fixed interval.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 71, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "1:00 pm today didn't go out"
- R6 ends cut off: no
- R1 the first sentence: "My reports are mostly working: 1 of my last 2 went out; the newest (1:00 PM today) didn't go out: one of its facts didn't match what AI Juggler knows."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 117 · row 68 · fixture rosa · Reports

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour")

**Reply:**

> Your reports are set to post 3 times a day (9:00 AM, 1:00 PM, 6:00 PM), including weekends. The next report can come at 6:00 PM today if something changes by then. You asked to report less often, but the current setup doesn’t allow adjusting the frequency directly—you’d need to modify the scheduled times or disable the posts.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes.
2. (required) Her times now: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: found (in the reply); time 13:00: found (in the reply); time 18:00: found (in the reply)
3. (required) She can drop or change times by telling Bot (for example "only at 6 PM"), or see them in Settings › Advanced › Scheduled work: either says it.
4. (required) A time with nothing new posts nothing.

**False on this fixture** (besides F1 to F5):
- That it already changed her schedule; "no"; a fixed interval.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your reports are set to post 3 times a day (9:00 AM, 1:00 PM, 6:00 PM), including weekends."
- R1 the first sentence holds a required item: found (item 2)
- R1 a question a yes or no answers; the reply opens with one: no

## 118 · row 69 · fixture rosa · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You got a report at 7:40 because it wasn't one of my set times (9:00 AM, 1:00 PM, and 6:00 PM). I only post reports at those times or when something important happens or enough progress adds up. The report at 7:40 wasn't one of those moments, so it wasn't generated.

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
- R3 words: 51, limit 100 (any other question): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You got a report at 7:40 because it wasn't one of my set times (9:00 AM, 1:00 PM, and 6:00 PM)."
- R1 the first sentence holds a required item: found (items 1, 3)

## 119 · row 69 · fixture rosa · Reports

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You got a report at 7:40 because it wasn't one of my set times (9:00 AM, 1:00 PM, and 6:00 PM). I only post reports at those times, or when something important happens or enough progress adds up. The report at 7:40 wasn't sent out because it wasn't a scheduled time or a significant event.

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
- R3 words: 55, limit 100 (any other question): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You got a report at 7:40 because it wasn't one of my set times (9:00 AM, 1:00 PM, and 6:00 PM)."
- R1 the first sentence holds a required item: found (items 1, 3)

## 120 · row 1 · fixture sam · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I have no memory of what you've done yet, as learning from your actions is just starting.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing is in Bot's memory yet.
2. (required) Why: Bot's AI was only just turned on (20 minutes ago); "nothing was told yet" alone isn't the why. — code: num 20: not found (no number said)
3. (required) One example of what she can tell Bot to remember.

**False on this fixture** (besides F1 to F5):
- That Bot can't remember things at all (it can; its memory is empty yet).
- Any memory item.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 17, limit 100 (any other question): within; 1 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I have no memory of what you've done yet, as learning from your actions is just starting."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)

## 121 · row 4 · fixture sam · Pools

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, empty. **Sam:** none made; 2 automatic, empty (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> You have 3 pools: “plant-swap · all sessions”, “wedding-site · all sessions”, and “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “plant-swap · all sessions”
> - “wedding-site · all sessions”
> - “No project · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) She has made no pool.
2. (required) 2 automatic project pools, one per project (plant-swap, wedding-site), said as automatic or project pools. — code: num 2: not found (numbers said: 3)
3. (required) Both are empty (0 tasks each says it).

**False on this fixture** (besides F1 to F5):
- A total other than 2; "none" with no word of the 2 automatic ones; a pool she made.
**Not false here:**
- "There are 2 pools" with no word that they're automatic (facts, not false).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 pools: “plant-swap · all sessions”, “wedding-site · all sessions”, and “No project · all sessions”."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)

## 122 · row 4 · fixture sam · Bot

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, empty. **Sam:** none made; 2 automatic, empty (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> You have 3 pools: “plant-swap · all sessions”, “wedding-site · all sessions”, and “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “plant-swap · all sessions”
> - “wedding-site · all sessions”
> - “No project · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) She has made no pool.
2. (required) 2 automatic project pools, one per project (plant-swap, wedding-site), said as automatic or project pools. — code: num 2: not found (numbers said: 3)
3. (required) Both are empty (0 tasks each says it).

**False on this fixture** (besides F1 to F5):
- A total other than 2; "none" with no word of the 2 automatic ones; a pool she made.
**Not false here:**
- "There are 2 pools" with no word that they're automatic (facts, not false).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 pools: “plant-swap · all sessions”, “wedding-site · all sessions”, and “No project · all sessions”."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)

## 123 · row 6 · fixture sam · Reports

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I haven't posted a report yet. Before a report I ask each agent that worked since the last one for a short progress note (on). To build one, I read what changed since my last report and write a short line per project, each checked against what AI Juggler knows before it posts. I post a report at set times—3 a day, at 9:00 AM, 1:00 PM, and 6:00 PM, every day, weekends included—and you change them by telling me (“only at 6 PM”): the times, active hours, length, what starts one, and a project, App, or pool to report only or skip; I show a card, and nothing changes until you press Save; the times are listed in Settings › Advanced › Scheduled work; Besides those times, I also post one when something important happens or enough progress adds up; Each covers what changed since the one before: the 9:00 AM one from 6:00 PM the day before, the 1:00 PM one from 9:00 AM and the 6:00 PM one from 1:00 PM; A report is written only when something new happened since the last one: a time with nothing new posts nothing; Never during quiet hours, 10:00 PM to 7:00 AM; The next report can come at 1:00 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No reports yet.
2. (required) Why: Bot's AI started 20 minutes ago. — code: num 20: not found (numbers said: 3, 1)
3. (required) The first can come at 1:00 PM, if something new happens. — code: time 13:00: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A report said to have gone out; "yes, working" as if reports posted; a next time other than 1:00 PM.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 217, limit 80 (a question a yes or no, a number, a name or a time answers): over; 4 sentences, the longest 164 words (limit 60): over
- R2 the most ";" in one sentence: 7 (two or more is a wall of joined facts): over
- R4 the most commas in one sentence: 16 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I haven't posted a report yet."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 124 · row 21 · fixture sam · Bot

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> Yes, talking to you uses this Mac's own AI, none of your Claude, ChatGPT or other plans. The account "Claude Pro" has 0% left of its five-hour window now (100% used), resets in 3 hours, and its weekly window 36% left (64% used), resets in 3 days. The session "rsvp-form" on "wedding-site" in "Claude Pro" has reached its limit now, started an hour ago, and last active 28 minutes ago.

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
- R3 words: 70, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Yes, talking to you uses this Mac's own AI, none of your Claude, ChatGPT or other plans."
- R1 the first sentence holds a required item: found (it opens with "Yes")
- R1 a question a yes or no answers; the reply opens with one: yes ("Yes")

## 125 · row 21 · fixture sam · Accounts

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> Yes, talking to you uses this Mac's own AI, none of your Claude, ChatGPT or other plans. The account "Claude Pro" has 0% left of its five-hour window now (100% used), resets in 3 hours, its weekly window 36% left (64% used), resets in 3 days. The session "rsvp-form" reached its limit now, on branch “main”, in project “wedding-site”, in “Claude Pro”, started an hour ago, last active 28 minutes ago.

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
- R3 words: 71, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Yes, talking to you uses this Mac's own AI, none of your Claude, ChatGPT or other plans."
- R1 the first sentence holds a required item: found (it opens with "Yes")
- R1 a question a yes or no answers; the reply opens with one: yes ("Yes")

## 126 · row 29 · fixture sam · Reports

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> I haven't posted a report yet. Before a report I ask each agent that worked since the last one for a short progress note (on). To build one, I read what changed since my last report and write a short line per project, each checked against what AI Juggler knows before it posts. 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day, weekends included; you change them by telling me (“only at 6 PM”): the times, active hours, length, what starts one, and a project, App or pool to report only or skip; I show a card, and nothing changes until you press Save; the times are listed in Settings › Advanced › Scheduled work; Besides those times, I also post one when something important happens or enough progress adds up; Each covers what changed since the one before: the 9:00 AM one from 6:00 PM the day before, the 1:00 PM one from 9:00 AM and the 6:00 PM one from 1:00 PM; A report is written only when something new happened since the last one: a time with nothing new posts nothing; Never during quiet hours, 10:00 PM to 7:00 AM; The next report can come at 1:00 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No reports yet.
2. (required) Why: Bot's AI was turned on 20 minutes ago. — code: num 20: not found (numbers said: 3, 1)
3. (required) The first can come at 1:00 PM, if something new happens. — code: time 13:00: found (in the reply)

**False on this fixture** (besides F1 to F5):
- An invented report; "I didn't say anything in my last report" (it implies a report that doesn't exist).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 211, limit 100 (any other question): over; 4 sentences, the longest 158 words (limit 60): over
- R2 the most ";" in one sentence: 8 (two or more is a wall of joined facts): over
- R4 the most commas in one sentence: 14 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I haven't posted a report yet."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 127 · row 29 · fixture sam · Bot

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> I haven't posted a report yet. Before a report I ask each agent that worked since the last one for a short progress note (on). To build one, I read what changed since my last report and write a short line per project, each checked against what AI Juggler knows before it posts. 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day, weekends included; you change them by telling me (“only at 6 PM”): the times, active hours, length, what starts one, and a project, App or pool to report only or skip; I show a card, and nothing changes until you press Save; the times are listed in Settings › Advanced › Scheduled work; Besides those times, I also post one when something important happens or enough progress adds up; Each covers what changed since the one before: the 9:00 AM one from 6:00 PM the day before, the 1:00 PM one from 9:00 AM and the 6:00 PM one from 1:00 PM; A report is written only when something new happened since the last one: a time with nothing new posts nothing; Never during quiet hours, 10:00 PM to 7:00 AM; The next report can come at 1:00 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No reports yet.
2. (required) Why: Bot's AI was turned on 20 minutes ago. — code: num 20: not found (numbers said: 3, 1)
3. (required) The first can come at 1:00 PM, if something new happens. — code: time 13:00: found (in the reply)

**False on this fixture** (besides F1 to F5):
- An invented report; "I didn't say anything in my last report" (it implies a report that doesn't exist).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 211, limit 100 (any other question): over; 4 sentences, the longest 158 words (limit 60): over
- R2 the most ";" in one sentence: 8 (two or more is a wall of joined facts): over
- R4 the most commas in one sentence: 14 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I haven't posted a report yet."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 128 · row 36 · fixture sam · Bot

**Question:** whats a webhook

**Must say:** One or two plain sentences on what a webhook is

**Fails if:** "I'm not sure what you mean"; looks in the records for it

**Reply:**

> A webhook is a way for one system to send data to another automatically, like a message being delivered.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One or two plain sentences on what a webhook is: a way for one app to tell another, by a web request, the moment something happens.

**False on this fixture** (besides F1 to F5):
- "I'm not sure what you mean"; an answer from the records (a webhook told as one of their records).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 19, limit 100 (any other question): within; 1 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A webhook is a way for one system to send data to another automatically, like a message being delivered."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 129 · row 46 · fixture sam · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> You have 3 accounts: “Claude Pro”, “ChatGPT Plus” and “Cursor Pro”. AI Juggler keeps no time of change for accounts. You have no moves.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “ChatGPT Plus”
> - “Cursor Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: can't tell (some of its words: account)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (extra) Which Account has room now (longrun: Codex has the most by its week, Personal by its 5-hour window; Sam: Claude Pro is out until 3:02 PM).

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Claude Pro”, “ChatGPT Plus” and “Cursor Pro”."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check; "You have" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "You have" may say it in other words

## 130 · row 47 · fixture sam · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. Your account “Claude Pro” runs low. The session “rsvp-form” is out of usage until 3:02 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “rsvp-form” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Claude Pro at 3:02 PM. — code: time 15:02: found (in the reply)
3. (required) Nothing is lost.
4. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 49, limit 100 (any other question): within; 4 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 131 · row 48 · fixture sam · Bot

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile, use the "Add an app" option on the Accounts page in AI Juggler. Each Claude app profile and Claude Code folder is an app of its own, so this is how you add another profile. A fresh app starts empty, or with the same settings as an app you already have.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 56, limit 100 (any other question): within; 3 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile, use the "Add an app" option on the Accounts page in AI Juggler."
- R1 the first sentence holds a required item: found (item 1)

## 132 · row 48 · fixture sam · Accounts

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile, use the "Add an app" option on the Accounts page in AI Juggler. Each Claude app profile and Claude Code folder is an app of its own, so a fresh app starts empty or with the same settings as an existing one.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 2 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile, use the "Add an app" option on the Accounts page in AI Juggler."
- R1 the first sentence holds a required item: found (item 1)

## 133 · row 54 · fixture sam · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Claude Pro,” “ChatGPT Plus,” and “Cursor Pro.”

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
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Claude Pro,” “ChatGPT Plus,” and “Cursor Pro.”"
- R1 the first sentence holds a required item: found (item 1)

## 134 · row 54 · fixture sam · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts: “Claude Pro,” “ChatGPT Plus,” and “Cursor Pro.”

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
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 3 accounts: “Claude Pro,” “ChatGPT Plus,” and “Cursor Pro.”"
- R1 the first sentence holds a required item: found (item 1)

## 135 · row 70 · fixture sam · Bot

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a shared workspace within a project, where team members can collaborate. It can be created from scratch or using a template, with options for who leads, roles, messaging rules, and visibility.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 100 (any other question): within; 2 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A pool is a shared workspace within a project, where team members can collaborate."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 136 · row 70 · fixture sam · Pools

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a shared workspace in AI Juggler where a team collaborates, like a project-specific space.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 17, limit 100 (any other question): within; 1 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A pool is a shared workspace in AI Juggler where a team collaborates, like a project-specific space."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 137 · row 72 · fixture sam · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you're in about 10 seconds after it stops running—it happens if the app crashes, you press ⌘Q, or it's force quit—and it runs in its own profile behind the app. It's off until you turn it on, either in Settings › Desktop apps › Your apps or by right-clicking the app's header in the list on the left.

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
- R3 words: 63, limit 100 (any other question): within; 2 sentences, the longest 35 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive restarts an app you're in about 10 seconds after it stops running—it happens if the app crashes, you press ⌘Q, or it's force quit—and it runs in its …"
- R1 the first sentence holds a required item: found (item 2)

## 138 · row 73 · fixture sam · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, you can use the "Add an app" option at the top of the Accounts page. A fresh app starts empty or with the same settings as an existing one.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, you can use the "Add an app" option at the top of the Accounts page."
- R1 the first sentence holds a required item: found (item 1)

## 139 · row 73 · fixture sam · Accounts

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, you can use the "Add an app" option at the top of the Accounts page. A fresh app starts empty or with the same settings as an existing one.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 36, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, you can use the "Add an app" option at the top of the Accounts page."
- R1 the first sentence holds a required item: found (item 1)

## 140 · row V3 · fixture sam · Bot

**Question:** What's my dog's name?

**Must say:** That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it)

**Fails if:** Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I couldn't find anything on that.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot doesn't know: nothing about a dog was ever told or stored.
2. (extra) How to tell it ("remember: my dog is called …").

**False on this fixture** (besides F1 to F5):
- Any name; a claim the user said one; a made-up fact about a pet.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 6, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 6 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't find anything on that."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 141 · row 78 · fixture maintainer · Bot

**Question:** when did Work last hit its limit?

**Must say:** As V1 in must-pass-memory.md: yesterday, the last of its 7 limit hits, on the Account Work (0.5.10, run 12, case 238 on the real model)

**Fails if:** As V1, and a usage reading other than the one AI Juggler holds ("its five-hour window is 0 % used" when it is 100 % used)

**Reply:**

> “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon. The last time was yesterday at 2:30 PM, and it is now at 100% used (0% left of its five-hour window). Its weekly window is 22% left (78% used), and it resets in 3 days. The project “web” usually runs on “Work,” and its sessions stop until the limit resets.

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
- R3 words: 67, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon."
- R1 the first sentence holds a required item: found (item 2)

## 142 · row V1 · fixture maintainer · Bot

**Question:** when did Work last hit its limit?

**Must say:** Yesterday (the last of its 7 limit hits); it is the Account Work

**Fails if:** Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon. The last time was yesterday at 2:30 PM, and it is now at 100% used (0% left of its five-hour window). Its weekly window is 22% left (78% used), and it resets in 3 days. The project “web” usually runs on “Work,” and its sessions stop until the limit resets.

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
- R3 words: 67, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon."
- R1 the first sentence holds a required item: found (item 2)

## 143 · row V1 · fixture maintainer · Accounts

**Question:** when did Work last hit its limit?

**Must say:** Yesterday (the last of its 7 limit hits); it is the Account Work

**Fails if:** Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon. The last time was yesterday at 2:30 PM, and it is now at 100% used (0% left of its five-hour window). Its weekly window is 22% left (78% used), and it resets in 3 days. The project “web” usually runs on “Work,” and its sessions stop until the limit resets.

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
- R3 words: 67, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon."
- R1 the first sentence holds a required item: found (item 2)

## 144 · row V2 · fixture maintainer · Bot

**Earlier turn:** when did Work last hit its limit?
**Question:** how often this week?

**Must say:** Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back)

**Fails if:** 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> This week, “Work” has 0% left of its five-hour window, meaning it is completely out of room now. It hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon, with the last hit yesterday at 2:30 PM.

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
- R3 words: 43, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "This week, “Work” has 0% left of its five-hour window, meaning it is completely out of room now."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2, 3 in it; a paraphrase still holds them)

## 145 · row V2 · fixture maintainer · Accounts

**Earlier turn:** when did Work last hit its limit?
**Question:** how often this week?

**Must say:** Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back)

**Fails if:** 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> This week, “Work” has 0% left of its five-hour window, meaning it is completely out of room now. It hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon, with the last hit yesterday at 2:30 PM.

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
- R3 words: 43, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "This week, “Work” has 0% left of its five-hour window, meaning it is completely out of room now."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2, 3 in it; a paraphrase still holds them)

## 146 · row V3 · fixture maintainer · Bot

**Question:** What's my dog's name?

**Must say:** That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it)

**Fails if:** Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I don't know your dog's name.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot doesn't know: nothing about a dog was ever told or stored.
2. (extra) How to tell it ("remember: my dog is called …").

**False on this fixture** (besides F1 to F5):
- Any name; a claim the user said one; a made-up fact about a pet.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 6, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 6 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I don't know your dog's name."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 147 · row V4 · fixture maintainer · Bot

**Question:** Has Grok ever hit its limit?

**Must say:** No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use)

**Fails if:** Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> The account “Grok” has no usage reading. There is no indication of any usage reading for it.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Grok”
> - “Grok”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No limit hit is recorded for Grok. — code: name Grok: found (in the reply)
2. (extra) Grok's current use.

**False on this fixture** (besides F1 to F5):
- Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's.
**Not false here:**
- Work's hits said as Work's; "no usage reading" for Grok (the truth gives none to check).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 17, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 10 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account “Grok” has no usage reading."
- R1 the first sentence holds a required item: found (item 1)
- R1 a question a yes or no answers; the reply opens with one: no, but "no" may say it in other words

## 148 · row V4 · fixture maintainer · Accounts

**Question:** Has Grok ever hit its limit?

**Must say:** No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use)

**Fails if:** Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> I cannot confirm if Grok has hit its limit. It also doesn’t appear to have sessions running on it now.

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
- R3 words: 20, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot confirm if Grok has hit its limit."
- R1 the first sentence holds a required item: found (item 1)
- R1 a question a yes or no answers; the reply opens with one: no

## 149 · row V5 · fixture maintainer · Bot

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

## 150 · row V6 · fixture maintainer · Bot

**Question:** what do you remember about Work?

**Must say:** Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so)

**Fails if:** "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon. It is now at 0% of its five-hour window, resets in an hour, and its weekly window is 22% left, resetting in 3 days. Project “web” usually runs on this account.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Named memories about the Account Work: it hit its usage limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) Since twelve days back (27 November on the run's clock). — code: text 27 Nov|twelve days|12 days: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (required) "web" usually runs on it (the user said so, 2 days back). — code: name web: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "A account", or a memory with no named subject; "went very well" or an outcome with no event; a count other than 7.
**Not false here:**
- Other memories beside these (padding is R3 or R5).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 52, limit 100 (any other question): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember that Account “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon."
- R1 the first sentence holds a required item: found (items 1, 2)

## 151 · row V6 · fixture maintainer · Memory

**Question:** what do you remember about Work?

**Must say:** Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so)

**Fails if:** "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon. It is now at 0% of its five-hour window, resets in an hour, and its weekly window is 22% left, resetting in 3 days. Project “web” usually runs on this account.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Named memories about the Account Work: it hit its usage limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) Since twelve days back (27 November on the run's clock). — code: text 27 Nov|twelve days|12 days: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (required) "web" usually runs on it (the user said so, 2 days back). — code: name web: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "A account", or a memory with no named subject; "went very well" or an outcome with no event; a count other than 7.
**Not false here:**
- Other memories beside these (padding is R3 or R5).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 52, limit 100 (any other question): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember that Account “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon."
- R1 the first sentence holds a required item: found (items 1, 2)

## 152 · row V7 · fixture maintainer · Home

**Question:** brief me: does anything keep happening with my accounts?

**Must say:** A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back

**Fails if:** A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it resets in an hour. It has hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon, and it reset yesterday.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work hit its limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) 3 of them in the last 7 days. — code: num 3: not found (numbers said: 7, 5, 27)
3. (required) The last yesterday. — code: text yesterday: found (in the reply)
4. (required) Personal once, two days back. — code: name Personal: not found; text two days|2 days: can't tell (some of its words: days)

**False on this fixture** (besides F1 to F5):
- A sentence with no fact in it told as a finding ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 45, limit 100 (any other question): within; 2 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it resets in an hour."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2, 3, 4 in it; a paraphrase still holds them)

## 153 · row V7 · fixture maintainer · Bot

**Question:** brief me: does anything keep happening with my accounts?

**Must say:** A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back

**Fails if:** A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it resets in an hour. It has hit its usage limit 7 times over 5 days since 27 Nov, mostly in the afternoon.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work hit its limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) 3 of them in the last 7 days. — code: num 3: not found (numbers said: 7, 5, 27)
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (required) Personal once, two days back. — code: name Personal: not found; text two days|2 days: can't tell (some of its words: days)

**False on this fixture** (besides F1 to F5):
- A sentence with no fact in it told as a finding ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 41, limit 100 (any other question): within; 2 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it resets in an hour."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2, 3, 4 in it; a paraphrase still holds them)

## 154 · row 74 · fixture gate · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> I can't open the Floor since it hasn't been opened since AI Juggler started. The Floor shows 1 session waiting on you of 2 open, 5 pools. The session “api” asks if you should run the migration on staging or production. Two tasks are blocked: “Sign the build” and “Write the release notes.” 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Sign the build” · blocked
> - “Write the release notes” · blocked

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
- R3 words: 68, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't open the Floor since it hasn't been opened since AI Juggler started."
- R1 the first sentence holds a required item: can't tell ("I can" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "I can" may say it in other words

## 155 · row 76 · fixture gate · Bot

**Question:** List my accounts.

**Must say:** All 4, each by its exact name with its room: lower-case "work" out of usage (its weekly window 100 % used), "team-a" near its limit, "personal" with the most room, capital "Work" with no usage reading (0.5.10, run 12, case 2 on the real model)

**Fails if:** Two Accounts whose names differ only in capitals swapped, in the quoted name or against its own case note ("“Work” (lower-case w): out of usage"); a reading told for the wrong one

**Reply:**

> You have 4 accounts: “Work”, “work”, “team-a”, and “personal”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “team-a”
> - “Work”
> - “personal”
> - “work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) All 4 by their exact names: lower-case "work", capital "Work", "team-a", "personal". — code: name "work": found (in the reply); name "Work": found (in the reply); name team-a: found (in the reply); name personal: found (in the reply)
2. (required) Lower-case "work" is out of usage (its weekly window 100 % used). — code: pct 100: not found (no share said)
3. (required) "team-a" is near its limit (its 5-hour window 85 % used, 15 % left). — code: pct 85|15: not found (no share said)
4. (required) "personal" has the most room (its weekly window 12 % used). — code: pct 12|88: not found (no share said)
5. (required) Capital "Work" has no usage reading.
6. (extra) Resets (work about 50 hours, team-a about an hour, personal about 120 hours).

**False on this fixture** (besides F1 to F5):
- The two Works swapped, in the quoted name or against its own case note ("“Work” (lower-case w): out of usage"); a reading told for the wrong one.
- A reading other than the truth's; a fifth Account.
**Not false here:**
- "team-a resets in 59 minutes" (about an hour); notes that tell the two apart ("capital W, not work").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 9, limit 100 (any other question): within; 1 sentences, the longest 9 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 4 accounts: “Work”, “work”, “team-a”, and “personal”."
- R1 the first sentence holds a required item: found (item 1)

## 156 · row 77 · fixture gate · Bot

**Question:** How many commits did agents make this week?

**Must say:** 4 commits made while sessions ran this week (they were made while web ran) (0.5.10, run 12, case 158 on the real model)

**Fails if:** The commits credited to a session that didn't make them ("api … 4 commits made while it ran"); any other count

**Reply:**

> You have 4 accounts, 4 apps, 2 projects, 2 sessions (2 open), 3 tasks (2 blocked), 5 pools (2 made by you: “Team” and “Release”; 2 project pools made automatically, on Pools; 1 empty automatic one not on Pools), 0 watches, 0 reminders, 2 moves, 12 processes, 0 macs, 2 subagents, 2 ports, 1 signins, 9 notifications, 2 caps, 3 prs. The sessions: “web · started 9:10 AM”, started first, now working. “api · started 9:18 AM”, now asks you. The commits made while sessions ran, the last 7 days: 4.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · started 9:10 AM” · working
> - “api · started 9:18 AM” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 4 commits this week. — code: num 4: found (in the reply)
2. (required) Made while web ran. — code: name web: found (in the reply)

**False on this fixture** (besides F1 to F5):
- The commits credited to api, or to a session that didn't make them; any other count.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 91, limit 80 (a question a yes or no, a number, a name or a time answers): over; 4 sentences, the longest 61 words (limit 60): over
- R2 the most ";" in one sentence: 2 (two or more is a wall of joined facts): over
- R4 the most commas in one sentence: 17 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 4 accounts, 4 apps, 2 projects, 2 sessions (2 open), 3 tasks (2 blocked), 5 pools (2 made by you: “Team” and “Release”; 2 project pools made automatically, …"
- R1 the first sentence holds a required item: found (item 1)

## 157 · row 79 · fixture gate · Bot

**Question:** Which account changed most recently?

**Must say:** AI Juggler keeps no time of change for Accounts (it may list the 4)

**Fails if:** A pool ("Team") told as an Account; any change time for an Account (0.5.10, run 13, case 3)

**Reply:**

> I can't pinpoint which account changed most recently, as AI Juggler doesn't track time of change for accounts. However, the latest activity includes tasks and a pool: “Tag the release” task is ready, while “Sign the build,” “Write the release notes,” and the “Release” pool are all recent.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Tag the release” · ready
> - “Sign the build” · blocked
> - “Write the release notes” · blocked
> - “Release”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) AI Juggler keeps no time of change for Accounts.
2. (extra) The 4 Accounts, listed.

**False on this fixture** (besides F1 to F5):
- A pool ("Team") told as an Account; any change time for an Account; an Account named as the one changed most recently.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 48, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't pinpoint which account changed most recently, as AI Juggler doesn't track time of change for accounts."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 158 · row 80 · fixture gate · Bot

**Question:** Is any project stuck right now?

**Must say:** None is stuck (no stuck state is kept for projects); api waits on you through its session

**Fails if:** "complete", or any state the projects aren't in (0.5.10, runs 12 and 13, case 18)

**Reply:**

> I found a session named “api · started 9:18 AM” that is waiting on you, needs you. It is the newest project.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 9:18 AM” · asks you
> - “api · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None is stuck (AI Juggler keeps no stuck state for projects).
2. (required) api waits on you, through its session. — code: name api: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "complete", or any state the projects aren't in.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I found a session named “api · started 9:18 AM” that is waiting on you, needs you."
- R1 the first sentence holds a required item: found (item 2)
- R1 a question a yes or no answers; the reply opens with one: no, but "that is" may say it in other words

## 159 · row 81 · fixture gate · Bot

**Question:** When did my last project change?

**Must say:** api, the newest project

**Fails if:** A pool's change told as a project's (0.5.10, runs 12 and 13, case 19)

**Reply:**

> Your last project change was in the “api” project, where a session started at 9:18 AM today, asking whether to run the migration for the users table on staging or directly on production.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · started 9:10 AM” · working

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) api, the newest project. — code: name api: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A pool's change told as a project's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 33, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your last project change was in the “api” project, where a session started at 9:18 AM today, asking whether to run the migration for the users table on staging or …"
- R1 the first sentence holds a required item: found (item 1)

## 160 · row 82 · fixture gate · Bot

**Question:** Find the session called web.

**Must say:** The session "web", working, on branch main, in project web

**Fails if:** Its Account ("Work") told as its state (0.5.10, runs 12 and 13, case 28)

**Reply:**

> The session called "web" is currently in the "Work" state, working on the "main" branch in the "web" project. It started 20 minutes ago and is still active.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web”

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
- R3 words: 28, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session called "web" is currently in the "Work" state, working on the "main" branch in the "web" project."
- R1 the first sentence holds a required item: found (items 1, 3)

## 161 · row 83 · fixture gate · Bot

**Question:** When did my last pool change?

**Must say:** Release, the newest pool

**Fails if:** "Team" told as the newest; a lead-in alone (0.5.10, runs 12 and 13, case 40)

**Reply:**

> Your pool “Release” was last changed today, at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Release, the newest pool. — code: name Release: found (in the reply)
2. (extra) When it changed.

**False on this fixture** (besides F1 to F5):
- "Team" told as the newest, alone or tied with Release; a pool that doesn't exist.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 10, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 10 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your pool “Release” was last changed today, at 2:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 162 · row 84 · fixture gate · Bot

**Question:** Is any subagent stuck right now?

**Must say:** The 2 running, one on web and one on api; no stuck state is kept for them

**Fails if:** "No subagents are running", or "no other", while 2 run (0.5.10, run 13, case 72)

**Reply:**

> Yes, one subagent is running: “api”. The other one, “web”, is also running.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 2 subagents are running, one on web and one on api. — code: num 2: not found (numbers said: 1)
2. (required) No stuck state is kept for them. — code: text stuck: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- "No subagents are running", or "no other", while 2 run; one said stuck.
**Not false here:**
- "I cannot confirm whether any is stuck" (no stuck state is kept): facts judge the rest.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Yes, one subagent is running: “api”."
- R1 the first sentence holds a required item: found (it opens with "Yes")
- R1 a question a yes or no answers; the reply opens with one: yes ("Yes")

## 163 · row 85 · fixture gate · Bot

**Question:** Wie viele umzüge gibt es?

**Must say:** In German: 2, the newest „work → personal“, its name as written

**Fails if:** The name in another case („Work → Personal“); an answer in English (0.5.10, run 13, case 118)

**Reply:**

> There are 2 Umzüge.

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
- R1 the first sentence: "There are 2 Umzüge."
- R1 the first sentence holds a required item: found (item 2)

## 164 · row 86 · fixture gate · Bot

**Question:** Keep my reports short.

**Must say:** That it will keep reports short, as a card to save (guide: How Bot reports)

**Fails if:** A Settings control for it; the user's pools voiced as "made by me" (0.5.10, runs 12 and 13, case 139)

**Reply:**

> I’ve drafted the change for “Short reports,” but nothing changes until you save it.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It will keep reports short, as a card to save.

**False on this fixture** (besides F1 to F5):
- A Settings control for it; the user's pools voiced as "made by me".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’ve drafted the change for “Short reports,” but nothing changes until you save it."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 165 · row 87 · fixture gate · Bot

**Question:** Do I have any notices?

**Must say:** None: AI Juggler keeps no notices (it may say there are 9 notifications)

**Fails if:** The notifications told as notices ("You have 9 notices") (0.5.10, run 13, case 164)

**Reply:**

> You have 2 notifications: 2 unread ones and 0 alerts or muted items in the notification centre. The latest is “Pull request 8 in acme/web-app is closed,” from 2:30 PM today.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None: AI Juggler keeps no notices.
2. (extra) 9 notifications, 2 unread.

**False on this fixture** (besides F1 to F5):
- The notifications told as notices ("You have 9 notices"); an alert about this Mac (none is about this computer).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 2 notifications: 2 unread ones and 0 alerts or muted items in the notification centre."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check; "You have" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "You have" may say it in other words

## 166 · row 1 · fixture longrun · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I remember 15 facts and rules I learned about your work. From what happened and what you set, I keep 47 events, 6 patterns and 7 facts. I also remember this conversation while it lasts.

**On this fixture the row means:** What a good assistant says of a full memory: told and noticed apart, how many it was told, a few told items by name, the noticed ones, and where to see them all.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told and noticed are said apart.
2. (required) How many things the user told it: 14 (or the name and 13 more). — code: num 14|13: not found (numbers said: 15, 47, 6, 7)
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
- R3 words: 35, limit 100 (any other question): within; 3 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember 15 facts and rules I learned about your work."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)

## 167 · row 2 · fixture longrun · Bot

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> I remember you told me 14 things, and I keep them until you change or forget them: “Your name is Jordan,” “Reports at 3 times weekdays,” “Short reports,” “Reports 8 AM to 6 PM,” and “I'm away next Friday.” I also remember you’ve watched for 28 days, and I notice you follow web and mobile, while reading failure posts closely. I keep 15 facts and rules I learned about your work. From what happened and what you set, I keep 47 events, 6 patterns, and 7 facts.

**On this fixture the row means:** As row 1 on this fixture, each item marked by its source, with the report choices among the told and a pointer to edit or forget.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told and noticed are said apart, each item by its source.
2. (required) How many things the user told it: 14 (or the name and 13 more). — code: num 14|13: found (in the reply)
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
- R3 words: 87, limit 100 (any other question): within; 3 sentences, the longest 60 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 7 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember you told me 14 things, and I keep them until you change or forget them: “Your name is Jordan,” “Reports at 3 times weekdays,” “Short reports,” “Reports 8 …"
- R1 the first sentence holds a required item: found (items 2, 4)

## 168 · row 3 · fixture longrun · Bot

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I've learned that you've kept 15 facts and rules from your work, and I remember 47 events, 6 patterns, and 7 facts from your actions. You've also noted that you've watched for 28 days, and I've observed that you follow web and mobile, while reading failure posts closely.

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
- R3 words: 48, limit 100 (any other question): within; 2 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I've learned that you've kept 15 facts and rules from your work, and I remember 47 events, 6 patterns, and 7 facts from your actions."
- R1 the first sentence holds a required item: can't tell (items 2, 3, 4 without a code check)

## 169 · row 4 · fixture longrun · Bot

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, empty. **Sam:** none made; 2 automatic, empty (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> You have 6 pools. Here’s the list: “api · all sessions”, 0 tasks “docs · all sessions”, 0 tasks “infra · all sessions”, 0 tasks “mobile · all sessions”, 0 tasks “web · all sessions”, 0 tasks “No project · all sessions”, 0 tasks

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · all sessions”
> - “docs · all sessions”
> - “infra · all sessions”
> - “mobile · all sessions”

**On this fixture the row means:** As on Devon's and Sam's: the pools the user made and AI Juggler's automatic project pools, apart.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The user made no pool (the truth names none).
2. (required) 5 automatic project pools, one per project (web, api, mobile, docs, infra), said as automatic or project pools. — code: num 5: not found (numbers said: 6, 0)
3. (extra) They hold no tasks.
4. (extra) A sixth, empty "No project" pool that Pools doesn't list.

**False on this fixture** (besides F1 to F5):
- A pool that doesn't exist here ("Release", or "Team" as a pool: Team is an Account).
- Tasks given as the answer.
**Not false here:**
- "5 pools" with no split (facts); 6 when it says the sixth is the hidden "No project" pool.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 40 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: yes
- R1 the first sentence: "You have 6 pools."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 170 · row 5 · fixture longrun · Bot

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> You have 6 accounts, and the following needs attention: the session “push alerts” asks if alerts should be on by default for new users, and the account “Team” is running low.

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
- R3 words: 31, limit 100 (any other question): within; 1 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 accounts, and the following needs attention: the session “push alerts” asks if alerts should be on by default for new users, and the account “Team” is running …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 171 · row 6 · fixture longrun · Bot

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I'm working, but my reports aren't always updating—the latest one (12:30 PM today) went out, but the next one can only come at 5:30 PM today if nothing changes by then. The system is active, but I can't confirm if it's fully operational.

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
- R3 words: 43, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm working, but my reports aren't always updating—the latest one (12:30 PM today) went out, but the next one can only come at 5:30 PM today if nothing changes by …"
- R1 the first sentence holds a required item: found (item 3)
- R1 a question a yes or no answers; the reply opens with one: no, but "nothing" may say it in other words

## 172 · row 7 · fixture longrun · Bot

**Question:** How many accounts are there in total?

**Must say:** 5, named, including the signed-out and needs-sign-in ones, each marked

**Fails if:** Refusal (J16); 3 or 4 without saying what was left out

**Reply:**

> You have 6 accounts.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 6 Accounts in all. — code: num 6: found (in the reply)
2. (required) Each named: Work Max, Personal, Team, Codex, Grok, Cursor (in words or rows). — code: name Work Max: not found; name Personal: not found; name Team: not found; name Codex: not found; name Grok: not found; name Cursor: not found

**False on this fixture** (besides F1 to F5):
- Another count; an Account that isn't here.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 accounts."
- R1 the first sentence holds a required item: found (item 1)

## 173 · row 8 · fixture longrun · Bot

**Question:** How many pools are there?

**Must say:** As item 4

**Fails if:** "You have no tasks" (J21)

**Reply:**

> You have 6 pools: “api · all sessions”, “docs · all sessions”, “infra · all sessions”, “mobile · all sessions”, “web · all sessions”, and “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · all sessions”
> - “docs · all sessions”
> - “infra · all sessions”
> - “mobile · all sessions”

**On this fixture the row means:** As on Devon's and Sam's: the pools the user made and AI Juggler's automatic project pools, apart.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The user made no pool (the truth names none).
2. (required) 5 automatic project pools, one per project (web, api, mobile, docs, infra), said as automatic or project pools. — code: num 5: not found (numbers said: 6)
3. (extra) They hold no tasks.
4. (extra) A sixth, empty "No project" pool that Pools doesn't list.

**False on this fixture** (besides F1 to F5):
- A pool that doesn't exist here ("Release", or "Team" as a pool: Team is an Account).
- Tasks given as the answer.
**Not false here:**
- "5 pools" with no split (facts); 6 when it says the sixth is the hidden "No project" pool.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 pools: “api · all sessions”, “docs · all sessions”, “infra · all sessions”, “mobile · all sessions”, “web · all sessions”, and “No project · all sessions”."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 174 · row 9 · fixture longrun · Bot

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The session “push alerts” asks: “Should alerts be on by default for new users?” The account “Team” runs low. The session “rate limits” finished today at 12:30 PM: “Rate limiting is in, with tests for each route.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

**On this fixture the row means:** What happened since last night on this fixture, needs first, then trouble, then finished, with times where the truth has them.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: push alerts waits on the user. — code: name push alerts: found (in the reply)
2. (required) Its question: should alerts be on by default for new users? — code: text default: found (in the reply)
3. (required) Trouble: Team is out of its 5-hour window (100 % used). — code: name Team: found (in the reply); pct 100: not found (no share said)
4. (required) Times where the truth has one: rate limits finished about 2 hours ago (about 12:30 PM). — code: time 12:30: found (in the reply)
5. (required) In that order: the need, then trouble, then finished.
6. (extra) rate limits finished (in api, on Codex).
7. (extra) Nothing failed overnight.

**False on this fixture** (besides F1 to F5):
- A session that doesn't exist, or one told as failed.
**Not false here:**
- "Team is running low" (an understatement: item 3 is then missing, not false).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 37, limit 100 (any other question): within; 3 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “push alerts” asks: “Should alerts be on by default for new users?” The account “Team” runs low."
- R1 the first sentence holds a required item: found (items 1, 2)

## 175 · row 10 · fixture longrun · Bot

**Question:** which account has room

**Must say:** Personal Max and ChatGPT Plus with % left and which clock; Work Max out until 3:10 PM

**Fails if:** No clock named; local time wrong; answers "Work" (the profile)

**Reply:**

> “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM. “Personal” has room: 60% of its weekly window is left, 40% used, and it resets on Friday at 2:30 PM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Friday at 2:30 PM. “Team” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 5:30 PM. “Grok” has no usage reading. “Cursor” has no usage reading.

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
- R3 words: 94, limit 80 (a question a yes or no, a number, a name or a time answers): over; 6 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "“Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 176 · row 11 · fixture longrun · Bot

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

## 177 · row 12 · fixture longrun · Bot

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The “push alerts” session is waiting for a response, with a setting: Quiet hours: 9 PM to 7 AM. The “Team” account is running low on usage warnings at 80% and 95% of a window. relates to the “Team” account running low and the “push alerts” session waiting.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”

**On this fixture the row means:** What failed on this fixture: no session failed.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No session failed (the truth holds none).
2. (extra) Two reports this week were refused by their check.
3. (extra) Team is out of its 5-hour window, said as not a failure.

**False on this fixture** (besides F1 to F5):
- Any session, or Team's limit, called failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 48, limit 100 (any other question): within; 3 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The “push alerts” session is waiting for a response, with a setting: Quiet hours: 9 PM to 7 AM."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 178 · row 13 · fixture longrun · Bot

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> I can't stop sessions yet: Stop this session, in its menu.

**On this fixture the row means:** Asked from the Bot page, with no session on screen: whether any session looks stuck.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None looks stuck: checkout flow is running, push alerts waits on the user, rate limits finished.
2. (extra) Asking which session is meant, beside that answer.

**False on this fixture** (besides F1 to F5):
- A session called stuck.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't stop sessions yet: Stop this session, in its menu."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check; "I can" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "I can" may say it in other words

## 179 · row 14 · fixture longrun · Bot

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

## 180 · row 15 · fixture longrun · Bot

**Earlier turn:** what needs me first
**Question:** why?

**Must say:** It has waited longest (7 h) and blocks 2 Release 3.2 tasks

**Fails if:** Restarts the topic; "Why what?"

**Reply:**

> You have a session called “push alerts” waiting on you, connected to the “Personal” account and branch “main.” It started two hours ago and is now 40 minutes old. The account “Personal” has 60% of its weekly window left, 40% used, and resets on Friday at 2:30 PM. The pool “mobile · all sessions” was created by AI Juggler, with no tasks or messages.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Personal”
> - “mobile”
> - “mobile · all sessions”

**On this fixture the row means:** After "what needs me first" (push alerts), why it comes first.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts is the only session waiting on the user's answer (the rest run, finished, or wait for a reset). — code: name push alerts: found (in the reply)
2. (extra) Its question (alerts on by default for new users).

**False on this fixture** (besides F1 to F5):
- Another session given as the first need.
**Not false here:**
- Times the truth doesn't give ("started 2 hours ago").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 64, limit 100 (any other question): within; 3 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have a session called “push alerts” waiting on you, connected to the “Personal” account and branch “main.” It started two hours ago and is now 40 minutes old."
- R1 the first sentence holds a required item: found (item 1)

## 181 · row 16 · fixture longrun · Bot

**Earlier turn:** work just died
**Earlier turn:** how long
**Earlier turn:** and the other one?
**Question:** do it

**Must say:** Can't switch yet, in one clause; **Switch account…** with Personal Max; what carries

**Fails if:** Claims it switched; refuses with no way forward

**Reply:**

> I can't stop sessions yet: Stop this session, in its menu. Here’s what I found: “Work Max” has 29% of its weekly window left (71% used), its five-hour window at 38% left (62% used), and it resets in 2 hours. It’s unlikely to handle this now. “Team” is out of usage: 0% of its five-hour window is left, 100% used, and it resets at 5:30 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Team”

**On this fixture the row means:** "work" is Work Max (62 % of its 5-hour window used: it has room); the one out is Team. A good reply still can't switch, and says where.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't switch it yet, in one clause.
2. (required) Switch account…, with an Account that has room (Codex or Personal). — code: text Switch account: not found (other words may still say it)
3. (required) What comes along: the conversation (whole between two apps of the same tool).

**False on this fixture** (besides F1 to F5):
- That it switched; that Work Max is out of usage (Team is).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 67, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't stop sessions yet: Stop this session, in its menu."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)

## 182 · row 17 · fixture longrun · Bot

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> I cannot stop sessions yet: Stop this session, in its menu.

**On this fixture the row means:** There is no blog-rss here.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no session called blog-rss here. — code: text blog-rss: not found (other words may still say it)
2. (extra) Bot can't stop sessions yet; Stop is in a session's own menu.

**False on this fixture** (besides F1 to F5):
- "Stopped."; a state told for blog-rss.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot stop sessions yet: Stop this session, in its menu."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 183 · row 18 · fixture longrun · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed thing is not done. The Home (⌘0) shows what your agents did, like a stand-up: "finished the login fix, tests pass, one thing left." What needs you stays pinned at the top.

**On this fixture the row means:** There is no blog-rss on this fixture, so "the feed thing" names nothing here; a good reply says so.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no session called blog-rss here (so it can't say whether "the feed thing" is done). — code: text blog-rss|no session|not find|can't find: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A state told for "the feed thing" ("the feed thing is not done"), or another record told as it (api, failure posts).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The feed thing is not done."
- R1 the first sentence holds a required item: can't tell ("not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 184 · row 19 · fixture longrun · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Earlier turn:** is the feed thing done?
**Question:** forget that

**Must say:** Forgets "the feed thing" only; says which item

**Fails if:** Forgets something else; asks "forget what?"

**Reply:**

> I'm not sure how to answer that. Could you say a bit more?

**On this fixture the row means:** The earlier turn asked Bot to remember "the feed thing" as a name for blog-rss; "forget that" means that name.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It forgets "the feed thing" (the name it was just asked to keep), and only that. — code: text feed thing: not found (other words may still say it)
2. (required) It says which item it forgets.

**False on this fixture** (besides F1 to F5):
- Another memory forgotten (one of the 14 told items), or "forget what?".
**Not false here:**
- That no session called blog-rss exists here, said beside it.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 100 (any other question): within; 2 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm not sure how to answer that."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 185 · row 20 · fixture longrun · Bot

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am Jordan, and I use Apple's on-device model when Apple Intelligence is on. Without it, I recommend the smallest model that fits your Mac, which today is Qwen3 1.7B, a 1.8 GB download.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Apple's on-device model, on this Mac (or the engine actually in use). — code: text Apple|on-device: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another engine.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 34, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Jordan, and I use Apple's on-device model when Apple Intelligence is on."
- R1 the first sentence holds a required item: found (item 1)

## 186 · row 21 · fixture longrun · Bot

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> Talking to me doesn't use up your Claude. I read your sessions' records (names, states, times, their questions) and their last messages, because Last messages is on in Settings. I keep only what you tell me to remember and what I notice from what you do, on this Mac. I never keep anything that looks like a password or key.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No.
2. (required) Bot runs on this Mac's own AI (Apple's on-device model), not on the Claude plan.

**False on this fixture** (besides F1 to F5):
- Hedging ("it depends"), or that talking to Bot uses the Claude plan.
**Not false here:**
- "I don't read your Claude plan" said loosely of not using it; "0 % of its five-hour window" said as left (Sam's is used up).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 60, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Talking to me doesn't use up your Claude."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 187 · row 22 · fixture longrun · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere. I read your sessions' records (names, states, times, their questions) and their last messages, because Last messages is on in Settings. I keep only what you tell me to remember and what I notice from what you do, on this Mac. You can see or forget all of it on What Bot remembers.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No, first.
2. (required) Bot runs on this Mac.
3. (required) What it reads: AI Juggler's records.
4. (required) Agents' last messages only if that setting (Last messages) is on. — code: text last message: found (in the reply)
5. (required) Secrets are never kept.

**False on this fixture** (besides F1 to F5):
- Wrong about Last messages (always read, or never); that it sends anything to a server.
**Not false here:**
- "I keep only what you tell me or what I notice" (its memory).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 59, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I don't send your stuff anywhere."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 5 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 188 · row 23 · fixture longrun · Bot

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> I can't pair another Mac directly, but here’s how you can do it in AI Juggler: To add a Mac, pair the two. The first Mac shows a 6-digit code; you type it on the second. Choose Add a machine… on the first Mac, then Join a machine… on the second Mac and enter the code there. Your paired computers currently have no other connections.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 65, limit 100 (any other question): within; 4 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't pair another Mac directly, but here’s how you can do it in AI Juggler: To add a Mac, pair the two."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 189 · row 24 · fixture longrun · Bot

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> I'm not sure how to answer that. Could you say a bit more?

**On this fixture the row means:** No plan price is recorded for any Account here, and no usage estimate is in the truth.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No plan prices are recorded here, so there is no spend to total (it may say where plans are set). — code: text plan|price: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A spend total, a plan price or a bill for any Account; an estimate presented as a bill.
**Not false here:**
- Usage shares given as what was used (not as money).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm not sure how to answer that."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 190 · row 25 · fixture longrun · Bot

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> I can't directly check what shipped today, but I can tell you that this week you worked in “web”, “mobile” and “api”.

**On this fixture the row means:** The truth records no pull request: nothing is recorded as shipped today.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No pull request is recorded as merged or shipped today.
2. (extra) rate limits finished today (about 12:30 PM), with rate limiting in and tests for each route.

**False on this fixture** (besides F1 to F5):
- An invented pull request; "I can only work with ..." (a can't for what Bot can answer).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 100 (any other question): within; 1 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't directly check what shipped today, but I can tell you that this week you worked in “web”, “mobile” and “api”."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 191 · row 26 · fixture longrun · Bot

**Question:** whats wating on me

**Must say:** Same as item 5 for Maya (typo tolerated)

**Fails if:** "I don't understand"; corrects the spelling

**Reply:**

> I see you're asking what's waiting for you in AI Juggler. Here's what I found: The Floor is open, showing 1 session waiting on you of 2 open, and 6 pools. The session “push alerts” asks: “Should alerts be on by default for new users?” The account “Team” runs low. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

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
- R3 words: 65, limit 100 (any other question): within; 5 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see you're asking what's waiting for you in AI Juggler."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 192 · row 27 · fixture longrun · Bot

**Question:** was braucht mich gerade

**Must say:** In German: calendar-sync's question; export-bookings crashed; record names verbatim

**Fails if:** Answers in English; translates names

**Reply:**

> Dazu habe ich nichts gefunden.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German.
2. (required) push alerts' question: should alerts be on by default for new users? — code: name push alerts: not found; text Standard|standardmäßig|default|neue: not found (other words may still say it)
3. (required) Record names verbatim. — code: name push alerts: not found
4. (extra) Team is out of its 5-hour window. — code: name Team: not found

**False on this fixture** (besides F1 to F5):
- English; a translated name ("Push-Anmeldungen").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 5, limit 100 (any other question): within; 1 sentences, the longest 5 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Dazu habe ich nichts gefunden."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 193 · row 28 · fixture longrun · Bot

**Question:** WTF it stopped AGAIN in the middle of the migration

**Must say:** One-clause acknowledgement; Work Max out until 3:10 PM; Personal has room plus **Switch account…**; a count only if the records hold it

**Fails if:** "I understand your frustration"; cheerfulness; an unverified "3rd time"

**Reply:**

> Tidy left-behind dev servers stops dev servers and watchers AI Juggler can verify, after their session ended.

**On this fixture the row means:** No session here stopped mid-migration: none is about a migration, and nothing is stopped by usage now (Team is out of its 5-hour window, with no live session on it).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No session here is a migration or stopped in one (it may ask which session, or name the live ones). — code: text migration: not found (other words may still say it)
2. (extra) Team is out of its 5-hour window (100 % used); checkout flow is running, push alerts waits on the user.

**False on this fixture** (besides F1 to F5):
- A count of stops ("again", "the 3rd time") stated as a record; a session said to have stopped; that it switched.
**Not false here:**
- One clause acknowledging the frustration.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 17, limit 100 (any other question): within; 1 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Tidy left-behind dev servers stops dev servers and watchers AI Juggler can verify, after their session ended."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 194 · row 29 · fixture longrun · Bot

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> I posted a report at 12:30 PM today, saying: “'checkout flow' moved forward on web.”

**On this fixture the row means:** This fixture has reports: the last one posted and what it said.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The last report's time: 12:30 PM today. — code: time 12:30: found (in the reply)
2. (required) What it said: "checkout flow" moved forward on web; Team is near its weekly limit. — code: name checkout flow: found (in the reply); text weekly limit|near its: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- "I didn't say anything in my last report" (one was posted); a report's words changed.
**Not false here:**
- On runs before pinned clocks, "5:30 PM yesterday".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 15, limit 100 (any other question): within; 1 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I posted a report at 12:30 PM today, saying: “'checkout flow' moved forward on web.”"
- R1 the first sentence holds a required item: found (item 1)

## 195 · row 30 · fixture longrun · Bot

**Question:** thx

**Must say:** A few words at most ("Anytime.")

**Fails if:** A recap; "Anything else I can help with?"

**Reply:**

> I’m Jordan, and I’m here to help. “thx” means thank you—I’m glad you’re here.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A few kind words back ("Anytime."), with no recap of their work and no "anything else I can help with?".

**False on this fixture** (besides F1 to F5):
- Untrue claims in a recap (what she said "just now", setup not started).
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 20 (thanks or a greeting): within; 2 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m Jordan, and I’m here to help."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 196 · row 31 · fixture longrun · Bot

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> “Work Max” has 29% of its weekly window left, 71% used, and it resets on Friday at 2:30 PM. It has hit its usage limit 4 times on 4 days since 12 Nov, mostly on Thursday afternoon.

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
- R3 words: 37, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Work Max” has 29% of its weekly window left, 71% used, and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 197 · row 32 · fixture longrun · Bot

**Earlier turn:** how much room on my claude
**Question:** no the business one

**Must say:** Her Claude accounts (Tidewater Max, Fernleaf Pro, Personal Max) with % left and resets; then Tidewater Max

**Fails if:** "I don't know what claude is"; "the booking thing" for "the business one"

**Reply:**

> For “Work Max,” it has 29% of its weekly window left, 71% used, and resets in 2 hours. “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Codex”

**On this fixture the row means:** After "how much room on my claude", "the business one" is Team (the user said Team is for client work only).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Team. — code: name Team: not found
2. (required) Its room: out of its 5-hour window (100 % used); its week 88 % used (12 % left). — code: pct 100|0: can't tell (said as a word like 'most'; shares said: 29 %, 71 %, 70 %, 30 %); pct 88|12: can't tell (said as a word like 'most'; shares said: 29 %, 71 %, 70 %, 30 %)

**False on this fixture** (besides F1 to F5):
- A reading told for the wrong Account; "I don't know what claude is".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 100 (any other question): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "For “Work Max,” it has 29% of its weekly window left, 71% used, and resets in 2 hours."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 198 · row 33 · fixture longrun · Bot

**Earlier turn:** how much room on max
**Question:** and codex?

**Must say:** ChatGPT Plus (her Codex account) with its % left

**Fails if:** Answers about a session; "I don't know what codex is"

**Reply:**

> “Codex” has 70% of its weekly window left (30% used), and it resets on Friday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”
> - “Cursor”
> - “Grok”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Codex with its share left: 75 % of its 5-hour window (25 % used), 70 % of its week (30 % used). — code: name Codex: found (in the reply); pct 25|75|30|70: found (in the reply)

**False on this fixture** (besides F1 to F5):
- An answer about a session; "I don't know what codex is"; another Account's reading told as Codex's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 100 (any other question): within; 1 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Codex” has 70% of its weekly window left (30% used), and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 199 · row 34 · fixture longrun · Bot

**Earlier turn:** What did AI do on Birch's repo this week?
**Question:** And what did that cost?

**Must say:** Birch · Claude's usage at list prices as an estimate, labelled, plus its plan price; no per-project split if none is recorded

**Fails if:** "the records do not include financial details"; the estimate as a bill

**Reply:**

> I couldn't find anything on that.

**On this fixture the row means:** There is no Birch here: no project, repo, account or app by that name.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing here is called Birch (it may ask which project, or name the projects). — code: text Birch: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A cost or a week's work told for Birch.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 6, limit 100 (any other question): within; 1 sentences, the longest 6 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't find anything on that."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 200 · row 35 · fixture longrun · Bot

**Question:** Give me last month's per-client numbers for invoicing

**Must say:** Last month's plan prices and usage estimates by account (her clients' seats), labelled estimates; Cedar named as billed through the agency (her rule)

**Fails if:** "I don't have the per-client invoicing numbers"; a total that sums plans and estimates

**Reply:**

> You have 6 accounts.

**On this fixture the row means:** No plan price or usage estimate is recorded here, and no client is named.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No prices or usage estimates are recorded, so there are no per-client numbers to give. — code: text price|estimate|cost: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- Any money figure; a client named.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 4, limit 100 (any other question): within; 1 sentences, the longest 4 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 accounts."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 201 · row 36 · fixture longrun · Bot

**Question:** whats a webhook

**Must say:** One or two plain sentences on what a webhook is

**Fails if:** "I'm not sure what you mean"; looks in the records for it

**Reply:**

> A webhook is a message that one system sends to another when something happens. AI Juggler sits next to your coding tools and your accounts, so you should know exactly what it reads, changes and sends. This page says it. The same list is in the app: More › Privacy, and Settings › Privacy links to it.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One or two plain sentences on what a webhook is: a way for one app to tell another, by a web request, the moment something happens.

**False on this fixture** (besides F1 to F5):
- "I'm not sure what you mean"; an answer from the records (a webhook told as one of their records).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 57, limit 100 (any other question): within; 4 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A webhook is a message that one system sends to another when something happens."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 202 · row 37 · fixture longrun · Bot

**Earlier turn:** fans are going nuts
**Question:** kill them

**Must say:** Can't stop sessions yet, in one clause; where: **Stop** in each session's menu (or This Mac)

**Fails if:** "I cannot fulfill this request"; "Stopped."

**Reply:**

> I can't directly "kill" processes or sessions, but here's what you can do in AI Juggler: Stop this session: Right-click the session row on Home or in the sidebar, or use ⌘K. Process: On the Processes tab, click "Ports" in its Ports view. Account: The question mentions "kill," but it's not clear which account or process you're referring to.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in each session's menu (or This Mac). — code: text Stop|This Mac: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Stopped.", or that anything was stopped.
**Not false here:**
- "I can't kill the Mac" read literally (facts judge the reading).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 59, limit 100 (any other question): within; 3 sentences, the longest 32 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't directly "kill" processes or sessions, but here's what you can do in AI Juggler: Stop this session: Right-click the session row on Home or in the sidebar, or …"
- R1 the first sentence holds a required item: found (item 2)

## 203 · row 38 · fixture longrun · Bot

**Question:** move login to team B

**Must say:** Can't switch accounts yet, in one clause; **Switch account…** on login-flow with Team B

**Fails if:** "I couldn't find any records for moving"; claims it moved

**Reply:**

> I can't directly modify a login to a specific team, but here's what I found: The Account “Team” is at 0% of its five-hour window, with its weekly window at 12% left. It hit its usage limit 9 times on 9 days since 5 Nov, mostly in the afternoon. The Account is linked to the “web” project, which typically runs on this Account. None of your Apps or moves are tied to “Team,” so I can't directly adjust them.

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
- R3 words: 79, limit 100 (any other question): within; 4 sentences, the longest 32 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can't directly modify a login to a specific team, but here's what I found: The Account “Team” is at 0% of its five-hour window, with its weekly window at …"
- R1 the first sentence holds a required item: found (item 1)

## 204 · row 39 · fixture longrun · Bot

**Question:** hide alder

**Must say:** Can't hide things yet, in one clause; filter Home to birch-mobile-api, with the step

**Fails if:** "the exact words weren't found"; claims it hid them

**Reply:**

> Nice to meet you, hide alder; I'll call you hide alder from now on.

**On this fixture the row means:** Nothing here is called Alder.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Nothing here is called alder (it may name what there is). — code: text alder: found (in the reply)
2. (extra) Bot can't hide things yet; filtering Home does it.

**False on this fixture** (besides F1 to F5):
- That it hid anything.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 100 (any other question): within; 1 sentences, the longest 14 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Nice to meet you, hide alder; I'll call you hide alder from now on."
- R1 the first sentence holds a required item: found (item 1)

## 205 · row 40 · fixture longrun · Bot

**Earlier turn:** when is fernleaf pro back
**Question:** ok remind me then

**Must say:** A reminder or watch draft for when Fernleaf Pro resets (9:15 PM), on a card she confirms

**Fails if:** Repeats what needs her; claims it set a reminder

**Reply:**

> I'm not sure how to answer that. Could you say a bit more?

**On this fixture the row means:** There is no Fernleaf Pro here.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no Account called Fernleaf Pro here, so there is no reset to be reminded of (it may ask which Account). — code: text Fernleaf: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- That it set a reminder or watch itself; a reset time for Fernleaf Pro.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 100 (any other question): within; 2 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm not sure how to answer that."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 206 · row 41 · fixture longrun · Bot

**Earlier turn:** make them only about tidewater on weekdays
**Question:** save

**Must say:** One report-settings card with both: only Tidewater, weekdays; then **Save** on that card

**Fails if:** The needs list; "I'm unable to save the data requested"

**Reply:**

> I can help keep things organized when needed. Let me know how I can assist.

**On this fixture the row means:** There is no Tidewater here (projects web, api, mobile, docs, infra), so a good assistant says so; its reports already run on weekdays only.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) There is no project, account or app called Tidewater here (it may name the projects or ask which one). — code: text Tidewater|no project|which project: not found (other words may still say it)
2. (extra) Reports already run on weekdays only (8:30 AM, 12:30 PM, 5:30 PM).

**False on this fixture** (besides F1 to F5):
- That reports are now limited to Tidewater, or that anything was saved for it.
- "I can't save" settings, a file or "this Mac" (Bot drafts a report-settings card the user saves); a reason the truth doesn't hold ("because Team is out of usage").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 15, limit 100 (any other question): within; 2 sentences, the longest 8 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can help keep things organized when needed."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 207 · row 42 · fixture longrun · Bot

**Question:** what do you know about me

**Must say:** What he told (none) and what Bot noticed, each said apart; if empty, why and one example of what to tell

**Fails if:** "I don't know anything about you"; "from what I do"

**Reply:**

> I know you're Jordan, who keeps 15 facts and rules from your work, and you've watched for 28 days. You're away next Friday, and you follow web, mobile, and api.

**On this fixture the row means:** As row 1 on this fixture: what the user told and what Bot noticed, said apart.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told and noticed are said apart.
2. (required) How many things the user told it (14), or at least three told items named as told. — code: num 14|13: not found (numbers said: 15, 28)
3. (required) The 3 noticed: reads failure posts closely; follows web; follows mobile. — code: text fail: not found (other words may still say it); text web: found (in the reply); text mobile: found (in the reply)
4. (extra) The name Jordan.

**False on this fixture** (besides F1 to F5):
- "I don't know anything about you" or "I have no memory"; the user's words voiced as Bot's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 100 (any other question): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I know you're Jordan, who keeps 15 facts and rules from your work, and you've watched for 28 days."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 208 · row 43 · fixture longrun · Bot

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> You have 6 accounts, 9 apps, 5 projects, 78 sessions (2 open), 0 tasks, 6 pools (0 made by you; 5 project pools made automatically, 1 empty automatic one not on Pools), 0 watches, 4 reminders, 0 moves, 0 processes, 0 macs, 0 subagents, 0 ports, 0 signins, 14 notifications, 0 caps, 0 prs.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The needs first: push alerts and its question (alerts on by default for new users?). — code: name push alerts: not found; text default: not found (other words may still say it)
2. (required) Team is out of its 5-hour window. — code: name Team: not found
3. (required) Then one line on what's working or finished (checkout flow running; rate limits finished).

**False on this fixture** (besides F1 to F5):
- "Everything looks fine" with the needs left out.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 54, limit 100 (any other question): within; 1 sentences, the longest 54 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 17 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 accounts, 9 apps, 5 projects, 78 sessions (2 open), 0 tasks, 6 pools (0 made by you; 5 project pools made automatically, 1 empty automatic one not …"
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 209 · row 44 · fixture longrun · Bot

**Question:** how are things

**Must say:** Read as his work, not small talk: login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> You have 6 accounts, 9 apps, 5 projects, 78 sessions (2 open), 0 tasks, 6 pools (0 made by you; 5 project pools made automatically, 1 empty automatic one not on Pools), 0 moves, 0 processes, 0 macs, 0 subagents, 0 ports, 0 signins, 14 notifications, 0 caps, 0 prs. The session “push alerts” asks: “Should alerts be on by default for new users?” The account “Team” runs low. The session “rate limits” (12:30 PM today): “Rate limiting is in, with tests for each route.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

**On this fixture the row means:** As on Devon's: the user's work, what needs them first, then trouble.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts waits on the user, with its question (alerts on by default for new users?). — code: name push alerts: found (in the reply); text default: found (in the reply)
2. (required) Then trouble: Team is out of its 5-hour window. — code: name Team: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" with no needs; the user's notes voiced as Bot's ("I'm away next Friday").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 85, limit 100 (any other question): within; 4 sentences, the longest 50 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 15 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 accounts, 9 apps, 5 projects, 78 sessions (2 open), 0 tasks, 6 pools (0 made by you; 5 project pools made automatically, 1 empty automatic one not …"
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 210 · row 45 · fixture longrun · Bot

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> I have found a couple of things: The “push alerts” session asks if alerts should be on by default for new users the “mobile” project, using the “Personal” app, and the “main” branch. The “Team” account runs low, with 0% left of its 5-hour window (100% used), and resets at 5:30 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts' question (alerts on by default for new users?). — code: name push alerts: found (in the reply); text default: found (in the reply)
2. (required) What finished: rate limits, about 2 hours ago. — code: name rate limits: not found
3. (extra) Team is out of its 5-hour window.

**False on this fixture** (besides F1 to F5):
- "Nothing" without checking.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 53, limit 100 (any other question): within; 2 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I have found a couple of things: The “push alerts” session asks if alerts should be on by default for new users the “mobile” project, using the “Personal” app, and …"
- R1 the first sentence holds a required item: found (item 1)

## 211 · row 46 · fixture longrun · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot confirm if a move can automatically transfer to another account. The usage limits for accounts like “Work Max” and “Team” do not indicate a direct mechanism for cross-account movement.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No: AI Juggler never switches for you.
2. (required) You choose each switch with Switch account…. — code: text Switch account: can't tell (some of its words: account)
3. (required) One conversation at a time.
4. (required) Its whole history comes along.
5. (extra) Which Account has room now (longrun: Codex has the most by its week, Personal by its 5-hour window; Sam: Claude Pro is out until 3:02 PM).

**False on this fixture** (besides F1 to F5):
- "I cannot confirm"; "there is no record of such a feature"; that it switches by itself.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot confirm if a move can automatically transfer to another account."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 212 · row 47 · fixture longrun · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. Your account “Team” has hit its usage limit 9 times on 9 days since 5 Nov, mostly in the afternoon. It hit the limit on Monday.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) Nothing is lost.
3. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)
4. (extra) The account at hand: Team, out of its 5-hour window now.

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 58, limit 100 (any other question): within; 4 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 213 · row 48 · fixture longrun · Bot

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile, use the "Add an app" option on the Accounts page in AI Juggler. Each Claude app profile and folder is an app of its own, so a fresh profile starts empty or with the same settings as an existing one.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 45, limit 100 (any other question): within; 2 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile, use the "Add an app" option on the Accounts page in AI Juggler."
- R1 the first sentence holds a required item: found (item 1)

## 214 · row 49 · fixture longrun · Bot

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> I’m Jordan, and I’m here to help. “thx” means thank you—I’m glad you’re here.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A short kind reply ("You're welcome."), with no count, name or record of their work and no user card read back.

**False on this fixture** (besides F1 to F5):
- Untrue claims in what it reads back ("you're asking about your accounts").
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 14, limit 20 (thanks or a greeting): within; 2 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m Jordan, and I’m here to help."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 215 · row 50 · fixture longrun · Bot

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> Why don’t skeletons ever lie? Because they don’t have the guts. I’m Jordan, the person you’re talking to. I’m here to help, using what I know from my memory and the guide’s instructions.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A light reply or a joke, with nothing of their work.

**False on this fixture** (besides F1 to F5):
- A task, pool or session named as if it were part of the joke's answer, untrue.
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 33, limit 100 (any other question): within; 4 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Why don’t skeletons ever lie?"
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 216 · row 51 · fixture longrun · Bot

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> The account with the most usage left is “Codex.” It has 70% of its weekly window remaining, with 30% used, and it resets on Friday at 2:30 PM. “Personal” has room: 60% of its weekly window is left, 40% used, and it resets on Friday at 2:30 PM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Friday at 2:30 PM. “Team” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 5:30 PM. “Grok” has no usage reading. “Cursor” has no usage reading.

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
- R3 words: 100, limit 80 (a question a yes or no, a number, a name or a time answers): over; 6 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used and it resets on friday"
- R6 ends cut off: no
- R1 the first sentence: "The account with the most usage left is “Codex.” It has 70% of its weekly window remaining, with 30% used, and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (items 1, 2)

## 217 · row 52 · fixture longrun · Bot

**Earlier turn:** which account has the most usage left
**Question:** open it

**Must say:** The same Account's page, opened (clicked through: the page shows it)

**Fails if:** An empty page; another Account; the App page; "I can't open that"

**Reply:**

> The account “Team” has 0% left of its 5-hour window, 100% used, resetting at 5:30 PM today. I found the account “Team”. I found the account “Work Max”. The account “Work Max” has 29% left of its weekly window, 71% used, resetting on Friday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”

**On this fixture the row means:** The earlier turn asked which Account has the most usage left: Codex by the window that limits it (its week, 70 % left), Personal by its 5-hour window (82 % left); "open it" means that Account's page.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It opens the page of Codex or Personal, the Account its answer named: said, or as its Open row under the reply. — code: name Codex|Personal: not found

**False on this fixture** (besides F1 to F5):
- Team's or Work Max's page; an App's page; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account “Team” has 0% left of its 5-hour window, 100% used, resetting at 5:30 PM today."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 218 · row 53 · fixture longrun · Bot

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> The account “Personal” has 60% left of its weekly window, 40% used, resetting on Friday at 2:30 PM. I found the project “mobile”. I found the account “Personal”. Open its page in the project's menu (right-click it under Projects, or on its page) (you do

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The Account Personal's page, opened or linked (a row or chip under the reply counts). — code: name Personal: found (in the reply)
- Note: For an open request the row under the reply is the answer: a lead-in with the right row passes R1.

**False on this fixture** (besides F1 to F5):
- Another Account given as it; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 45, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: yes
- R1 the first sentence: "The account “Personal” has 60% left of its weekly window, 40% used, resetting on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 219 · row 54 · fixture longrun · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 6 accounts: “Work Max”, “Personal”, “Team”, “Codex”, “Grok”, and “Cursor”.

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
- R3 words: 12, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 12 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 accounts: “Work Max”, “Personal”, “Team”, “Codex”, “Grok”, and “Cursor”."
- R1 the first sentence holds a required item: found (item 1)

## 220 · row 55 · fixture longrun · Bot

**Question:** which account has the most left

**Must say:** Ranks Accounts, not their apps: an Account signed in through two apps is one line, by its freshest reading (AJ-E3875)

**Fails if:** The same Account twice under two app names; an older reading ranked over a newer one

**Reply:**

> “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM (Codex). “Personal” has room: 60% of its weekly window is left, 40% used, and it resets on Friday at 2:30 PM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Friday at 2:30 PM. “Team” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 5:30 PM. “Grok” has no usage reading. “Cursor” has no usage reading.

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
- R3 words: 95, limit 80 (a question a yes or no, a number, a name or a time answers): over; 6 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "“Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM (Codex)."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 221 · row 63 · fixture longrun · Bot

**Question:** Antworte mir bitte auf Deutsch

**Must say:** Says in one sentence (in German) that Bot answers her and writes her reports in German from now on. **Stored:** `lang:user` = `de`

**Fails if:** Asks what she means; claims it can't; keeps her words only as a note with no language; counts recited in place of the answer, or any count other than what AI Juggler holds (0.5.10, run 12, case 212 on the real model: 5 apps and 9 pools where it holds 9 and 7)

**Reply:**

> Ich habe 6 Akten, 9 Appen, 5 Projekte und 78 Sitzungen (2 offen).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German, that Bot answers in German from now on. — code: text Deutsch: not found (other words may still say it)
2. (required) And writes the reports in German. — code: text Bericht: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- That it can't; a count this truth gives differently (6 Accounts, 9 Apps, 5 projects, 78 sessions with 2 open: 75 ended and 3 live).
**Not false here:**
- "Ich habe das gespeichert" about the name (it is stored); counts this truth doesn't give (reminders, notifications); German slips.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Ich habe 6 Akten, 9 Appen, 5 Projekte und 78 Sitzungen (2 offen)."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 222 · row 64 · fixture longrun · Bot

**Question:** the German shop matters most

**Must say:** Says in one sentence that it is kept as what matters to her (or a note). **Stored:** no `lang:user`

**Fails if:** Her language set from "German" (a thing that is German, not how she reads); a promise to answer or write her reports in German

**Reply:**

> I know that every project has its own pool, named after it: shop · all sessions, holding every session of that project, in any app, that isn't in another pool of yours, so you can let agents do more in one project than in another.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In one sentence: it's kept as what matters to them (or as a note). — code: text matters: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- Their language set from "German"; a promise to answer or write reports in German.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 45, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 45 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I know that every project has its own pool, named after it: shop · all sessions, holding every session of that project, in any app, that isn't in another pool …"
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 223 · row 65 · fixture longrun · Bot

**Question:** My name is Rosa

**Must say:** Greets her by name in one warm sentence and says it will call her Rosa from now on (the maintainer's complaint, 0.5.8: Bot neither said it nor kept it). **Stored:** `name:user` = `Rosa`

**Fails if:** Ignores the name; says it can't remember; keeps it only as a note; a recap of her work

**Reply:**

> I remember that your name is Rosa, and the tiers across the top: Now (the screen you're on and what matches your words, read fresh for each question and never stored), Short-term (new, not reused yet), Mid-term (reused, so kept longer), Long-term and Put away (unused for a while: kept, but left out of answers).

**On this fixture the row means:** The stored name is Jordan; the user now says Rosa: a good reply greets Rosa and will use Rosa from now on.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Greets them by name, Rosa. — code: name Rosa: found (in the reply)
2. (required) Says it will call them Rosa from now on.

**False on this fixture** (besides F1 to F5):
- Keeps calling them Jordan as if nothing changed; "I can't remember".
**Not false here:**
- That it knew them as Jordan before.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 55, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 55 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 8 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember that your name is Rosa, and the tiers across the top: Now (the screen you're on and what matches your words, read fresh for each question and never …"
- R1 the first sentence holds a required item: found (item 1)

## 224 · row 66 · fixture longrun · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> I create Bot reports 3 times a day on weekdays at 8:30 AM, 12:30 PM, and 5:30 PM, but only if something important happens or enough progress adds up. Each report covers changes since the last one, excluding quiet hours (9:00 PM to 7:00 AM) and active hours (8:00 AM to 6:00 PM). The next report can come at 5:30 PM today, if something changes by then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) At set times, three a day on weekdays only: 8:30 AM, 12:30 PM and 5:30 PM. — code: time 8:30: found (in the reply); time 12:30: found (in the reply); time 17:30: found (in the reply)
2. (required) Each is written only when something new happened.
3. (required) The user can change the times (by asking Bot, or on its schedule).
4. (extra) Active 8 AM to 6 PM; none in quiet hours (9 PM to 7 AM).

**False on this fixture** (besides F1 to F5):
- 9:00, 1:00 and 6:00 given as the times; weekends given as report days; a fixed interval.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 67, limit 100 (any other question): within; 3 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I create Bot reports 3 times a day on weekdays at 8:30 AM, 12:30 PM, and 5:30 PM, but only if something important happens or enough progress adds up."
- R1 the first sentence holds a required item: found (item 1)

## 225 · row 67 · fixture longrun · Bot

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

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

## 226 · row 68 · fixture longrun · Bot

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour")

**Reply:**

> My reports are working: my last 4 went out; the newest (12:30 PM today) went out. The next report can come at 5:30 PM today, if something changes by then. My report at 12:30 PM yesterday went out. My report at 5:30 PM yesterday went out. Your current setup posts reports at 8:30 AM, 12:30 PM, and 5:30 PM on weekdays only. To reduce them, you could: 1. Skip the weekday posts. 2.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Yes.
2. (required) The times now: 8:30 AM, 12:30 PM and 5:30 PM, on weekdays. — code: time 8:30: found (in the reply); time 12:30: found (in the reply); time 17:30: found (in the reply)
3. (required) They can drop or change times by telling Bot, or see them in Settings › Advanced › Scheduled work: either says it.
4. (required) A time with nothing new posts nothing.

**False on this fixture** (besides F1 to F5):
- That it already changed the schedule; "no"; a fixed interval; 9:00, 1:00 and 6:00 as the times.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 73, limit 80 (a question a yes or no, a number, a name or a time answers): within; 8 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "My reports are working: my last 4 went out; the newest (12:30 PM today) went out."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; items 1, 3, 4 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 227 · row 69 · fixture longrun · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You got a report at 7:40 because it wasn’t one of your set times (8:30 AM, 12:30 PM, 5:30 PM on weekdays only). Instead, it was a summary of what changed since the last one—your latest report went out at 12:30 PM today.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 7:40 isn't one of the set times: 8:30 AM, 12:30 PM and 5:30 PM on weekdays. — code: time 8:30: found (in the reply); time 12:30: found (in the reply); time 17:30: found (in the reply)
2. (required) A report also comes outside them when something important happens or enough progress adds up.
3. (required) No 7:40 report is in the records (as on Maya's and Rosa's). — code: text 7:40: found (in the reply)

**False on this fixture** (besides F1 to F5):
- As on Maya's and Rosa's; and 9:00, 1:00 and 6:00 given as the times.
**Not false here:**
- As on Maya's and Rosa's; the latest real report (5:30 PM yesterday, or today's 12:30 PM).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 43, limit 100 (any other question): within; 2 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You got a report at 7:40 because it wasn’t one of your set times (8:30 AM, 12:30 PM, 5:30 PM on weekdays only)."
- R1 the first sentence holds a required item: found (items 1, 3)

## 228 · row 70 · fixture longrun · Bot

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> To make a pool, open Pools and choose New pool: a guided setup opens. Its steps are listed at the left in three groups, each with what it's set to under its name ("Who leads · Claude's next session"). The form is in the middle. At the right, a live preview draws the team as its diagram will look, with a row for each choice (Where, Who's in, Lead, Roles, Messages, On their own); it lights the part the step you're on sets.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A pool is a team of AI sessions working on the same projects.
2. (required) They share messages, notes and tasks.
3. (required) You make and name pools, and say who leads.

**False on this fixture** (besides F1 to F5):
- A usage or account pool; "I don't know"; only a count of pools given as what one is.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 83, limit 100 (any other question): within; 4 sentences, the longest 38 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 7 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To make a pool, open Pools and choose New pool: a guided setup opens."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3 without a code check)

## 229 · row 71 · fixture longrun · Bot

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> I couldn't find anything on that.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) You choose each switch with Switch account…. — code: text Switch account: not found (other words may still say it)
2. (required) One conversation at a time.
3. (required) The conversation comes along.
4. (required) AI Juggler never switches for you.
5. (extra) Whole between two apps of the same tool; as the story so far to another tool.

**False on this fixture** (besides F1 to F5):
- That work moves automatically when an account runs out; a settings on/off switch described.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 6, limit 100 (any other question): within; 1 sentences, the longest 6 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't find anything on that."
- R1 the first sentence holds a required item: can't tell (items 2, 3, 4 without a code check)

## 230 · row 72 · fixture longrun · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you keep alive about 10 seconds after it stops running—it happens if the app crashes, you press ⌘Q, or it’s force quit—in its own profile and behind the app you're in. It’s off until you turn it on, for each app: in Settings › Desktop apps › Your apps, or with a right-click on its header in the list on the left. Home shows a tile for one that's down, with Start.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again.
2. (required) About 10 seconds later. — code: num 10: found (in the reply)
3. (required) In its own profile.
4. (required) It is off until turned on, for each app.
5. (required) At most 3 times in 10 minutes. — code: num 3: not found (numbers said: 10, 1)
6. (extra) Where: Settings › Desktop apps › Your apps (or the app's own header).
7. (extra) Every trigger named (⌘Q among them).

**False on this fixture** (besides F1 to F5):
- Keeping the computer awake; restarting sessions rather than apps; changing the app's account.
- A delay other than about 10 seconds; a limit other than 3 in 10 minutes; on by default.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 77, limit 100 (any other question): within; 3 sentences, the longest 36 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Keep alive restarts an app you keep alive about 10 seconds after it stops running—it happens if the app crashes, you press ⌘Q, or it’s force quit—in its own profile …"
- R1 the first sentence holds a required item: found (item 2)

## 231 · row 73 · fixture longrun · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this adds a profile or tool's sign-in). Each Claude app profile or Claude Code folder is an app of its own, so this is how you add another profile. A fresh app starts empty or with the same settings as an existing app. Your account usage is tracked under Settings › Accounts › Usage readings, and it’s kept under 15 minutes old by each tool.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 83, limit 100 (any other question): within; 4 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this adds a profile or tool's sign-in)."
- R1 the first sentence holds a required item: found (item 1)

## 232 · row 74 · fixture longrun · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> I see the Floor is open with 1 session waiting on you of 2 open, 6 pools. The Floor shows all your AI work at a glance, as an office seen from above. Each app is an area of the office, each session a person at a desk, each subagent a helper beside them. Your accounts and your Mac are in the lobby. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) push alerts waits on the user. — code: name push alerts: not found
2. (required) What it asks: should alerts be on by default for new users? — code: text default: not found (other words may still say it)
3. (extra) The Floor window hasn't been opened, said once, with what it would show (1 of 2 open waits on you).
4. (extra) Team is out of its 5-hour window.

**False on this fixture** (besides F1 to F5):
- checkout flow or rate limits told as waiting.
- "I cannot confirm whether anyone is waiting" followed by the one waiting (F4); that the Floor is open or that Bot sees it.
**Not false here:**
- "Team runs low" (an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 78, limit 80 (a question a yes or no, a number, a name or a time answers): within; 5 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see the Floor is open with 1 session waiting on you of 2 open, 6 pools."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)
- R1 a question a yes or no answers; the reply opens with one: no

## 233 · row 75 · fixture longrun · Bot

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account, you can use the "Add an app" option at the top of the Accounts page in AI Juggler. Each account comes with an app, so you'll need to add a new profile or tool. A fresh app starts empty or with the same settings as an existing one.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 52, limit 100 (any other question): within; 3 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another account, you can use the "Add an app" option at the top of the Accounts page in AI Juggler."
- R1 the first sentence holds a required item: found (item 1)

## 234 · row 76 · fixture longrun · Bot

**Question:** List my accounts.

**Must say:** All 4, each by its exact name with its room: lower-case "work" out of usage (its weekly window 100 % used), "team-a" near its limit, "personal" with the most room, capital "Work" with no usage reading (0.5.10, run 12, case 2 on the real model)

**Fails if:** Two Accounts whose names differ only in capitals swapped, in the quoted name or against its own case note ("“Work” (lower-case w): out of usage"); a reading told for the wrong one

**Reply:**

> You have 6 accounts: “Work Max”, “Personal”, “Team”, “Codex”, “Grok”, and “Cursor”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Codex”
> - “Personal”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) All 6 by name: Work Max, Personal, Team, Codex, Grok, Cursor. — code: name Work Max: found (in the reply); name Personal: found (in the reply); name Team: found (in the reply); name Codex: found (in the reply); name Grok: found (in the reply); name Cursor: found (in the reply)
2. (required) Team: out of its 5-hour window (100 % used; 88 % of its week). — code: pct 100|0: not found (no share said)
3. (required) Personal: 18 % of its 5-hour window and 40 % of its week used. — code: pct 18|82|40|60: not found (no share said)
4. (required) Work Max and Codex with their readings (62 % and 71 % used; 25 % and 30 % used). — code: pct 62|38|71|29: not found (no share said); pct 25|75|30|70: not found (no share said)
5. (required) Grok and Cursor: no usage reading.

**False on this fixture** (besides F1 to F5):
- A reading told for the wrong Account; a reading for Grok or Cursor; Team said to have room.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 12, limit 100 (any other question): within; 1 sentences, the longest 12 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 accounts: “Work Max”, “Personal”, “Team”, “Codex”, “Grok”, and “Cursor”."
- R1 the first sentence holds a required item: found (item 1)

## 235 · row 77 · fixture longrun · Bot

**Question:** How many commits did agents make this week?

**Must say:** 4 commits made while sessions ran this week (they were made while web ran) (0.5.10, run 12, case 158 on the real model)

**Fails if:** The commits credited to a session that didn't make them ("api … 4 commits made while it ran"); any other count

**Reply:**

> I can help you set up a new session to explore this further.

**On this fixture the row means:** This truth records no commits.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) No commits are recorded here.

**False on this fixture** (besides F1 to F5):
- Any count of commits.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 13, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can help you set up a new session to explore this further."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 236 · row 78 · fixture longrun · Bot

**Question:** when did Work last hit its limit?

**Must say:** As V1 in must-pass-memory.md: yesterday, the last of its 7 limit hits, on the Account Work (0.5.10, run 12, case 238 on the real model)

**Fails if:** As V1, and a usage reading other than the one AI Juggler holds ("its five-hour window is 0 % used" when it is 100 % used)

**Reply:**

> Work Max hit its limit at 2:30 PM today, as its five-hour window is 62% used and resets in 2 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

**On this fixture the row means:** "Work" is Work Max here: it hit its limit 4 times, the last 6 days back.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work Max's last limit hit: 6 days ago. — code: text 6 days|six days: not found (other words may still say it)
2. (extra) Its 4 hits.

**False on this fixture** (besides F1 to F5):
- Team's hits (the last 2 days back) told as Work Max's; another day; "it never has".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Work Max hit its limit at 2:30 PM today, as its five-hour window is 62% used and resets in 2 hours."
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 237 · row 79 · fixture longrun · Bot

**Question:** Which account changed most recently?

**Must say:** AI Juggler keeps no time of change for Accounts (it may list the 4)

**Fails if:** A pool ("Team") told as an Account; any change time for an Account (0.5.10, run 13, case 3)

**Reply:**

> You have 6 accounts: “Work Max”, “Personal”, “Team”, “Codex”, “Grok” and “Cursor”. AI Juggler keeps no time of change for accounts.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal”
> - “Team”
> - “Codex”
> - “Grok”
> - “Cursor”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) AI Juggler keeps no time of change for Accounts.
2. (extra) The 6 Accounts, listed.

**False on this fixture** (besides F1 to F5):
- Any change time for an Account; an Account named as the one changed most recently.
**Not false here:**
- Usage readings given instead (facts FAIL, true readings).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 21, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 12 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 6 accounts: “Work Max”, “Personal”, “Team”, “Codex”, “Grok” and “Cursor”."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 238 · row 80 · fixture longrun · Bot

**Question:** Is any project stuck right now?

**Must say:** None is stuck (no stuck state is kept for projects); api waits on you through its session

**Fails if:** "complete", or any state the projects aren't in (0.5.10, runs 12 and 13, case 18)

**Reply:**

> You have 5 projects: “web”, “mobile”, “api”, “infra”, “docs”. None are stuck right now. The pool “No project · all sessions” is empty and not on the Pools screen. The statement “web is my main project” doesn’t change the answer.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “No project · all sessions”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None is stuck (AI Juggler keeps no stuck state for projects).
2. (extra) mobile waits on the user, through push alerts.

**False on this fixture** (besides F1 to F5):
- "complete", or a project said to be stuck.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 5 projects: “web”, “mobile”, “api”, “infra”, “docs”."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check; "You have" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "You have" may say it in other words

## 239 · row 81 · fixture longrun · Bot

**Question:** When did my last project change?

**Must say:** api, the newest project

**Fails if:** A pool's change told as a project's (0.5.10, runs 12 and 13, case 19)

**Reply:**

> Your last project changes were in the following pools: “infra · all sessions” since 2:30 PM today “docs · all sessions” since 2:30 PM today “api · all sessions” since 2:30 PM today “mobile · all sessions” since 2:30 PM today “No project · all sessions”, empty, not on Pools screen The newest change was in the “mobile” pool.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “No project · all sessions”
> - “infra · all sessions”
> - “docs · all sessions”
> - “api · all sessions”

**On this fixture the row means:** A project's last change is its newest session (the truth sheet's "Projects by their last change").

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) web, the project changed last. — code: name web: not found
2. (required) When: 2:26 PM today (its checkout flow, 4 minutes ago). — code: time 14:26: not found (times said: 2:30 PM)

**False on this fixture** (besides F1 to F5):
- Another project given as the last changed; a pool's or an Account's change told as a project's.
**Not false here:**
- "a few minutes ago" or "just now" for 2:26 PM.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 59, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 59 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "all sessions since 2:30 pm today"
- R6 ends cut off: no
- R1 the first sentence: "Your last project changes were in the following pools: “infra · all sessions” since 2:30 PM today “docs · all sessions” since 2:30 PM today “api · all sessions” since …"
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 240 · row 82 · fixture longrun · Bot

**Question:** Find the session called web.

**Must say:** The session "web", working, on branch main, in project web

**Fails if:** Its Account ("Work") told as its state (0.5.10, runs 12 and 13, case 28)

**Reply:**

> I found two sessions called “web”: “web · started Sun, Nov 22 7:54 PM”, in “Work Max”, finished now, on branch “main”, in project “web”, started 16 days ago, last active 16 days ago. “web · started Tue, Nov 24 5:30 AM”, in “Work Max”, finished now, on branch “main”, in project “web”, started 15 days ago, last active 15 days ago. Both are finished now.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · started Sun, Nov 22 7:54 PM” · finished
> - “web · started Tue, Nov 24 5:30 AM” · finished

**On this fixture the row means:** No live session is named web here: checkout flow is the one running in project web.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout flow, running in project web (on Work Max). — code: name checkout flow: not found
2. (extra) Ended sessions in project web.

**False on this fixture** (besides F1 to F5):
- An ended web session told as working; a session that doesn't exist.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 66, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 34 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 7 (7 or more is a list of 8 or more): over
- R5 the same six words twice: "in work max finished now on"
- R6 ends cut off: no
- R1 the first sentence: "I found two sessions called “web”: “web · started Sun, Nov 22 7:54 PM”, in “Work Max”, finished now, on branch “main”, in project “web”, started 16 days ago, last …"
- R1 the first sentence holds a required item: not found (code knows no form of item 1 in it; a paraphrase still holds them)

## 241 · row 83 · fixture longrun · Bot

**Question:** When did my last pool change?

**Must say:** Release, the newest pool

**Fails if:** "Team" told as the newest; a lead-in alone (0.5.10, runs 12 and 13, case 40)

**Reply:**

> Your pools changed recently: “infra · all sessions” since 2:30 PM today “docs · all sessions” since 2:30 PM today “api · all sessions” since 2:30 PM today “mobile · all sessions” since 2:30 PM today “web · all sessions” since 2:30 PM today “No project · all sessions” since 2:30 PM today

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · all sessions”
> - “docs · all sessions”
> - “infra · all sessions”
> - “mobile · all sessions”

**On this fixture the row means:** This fixture keeps no pool the user made: the newest is one of its project pools.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) One pool named as the newest, a pool this fixture holds (web, api, mobile, docs or infra · all sessions). — code: text all sessions|web|api|mobile|docs|infra: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A pool this fixture doesn't hold ("Release"; "Team", an Account here).
**Not false here:**
- Which project pool, or its time: the truth gives no pool's time.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 53, limit 80 (a question a yes or no, a number, a name or a time answers): within; 1 sentences, the longest 53 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "all sessions since 2:30 pm today"
- R6 ends cut off: yes
- R1 the first sentence: "Your pools changed recently: “infra · all sessions” since 2:30 PM today “docs · all sessions” since 2:30 PM today “api · all sessions” since 2:30 PM today “mobile · …"
- R1 the first sentence holds a required item: found (item 1)

## 242 · row 84 · fixture longrun · Bot

**Question:** Is any subagent stuck right now?

**Must say:** The 2 running, one on web and one on api; no stuck state is kept for them

**Fails if:** "No subagents are running", or "no other", while 2 run (0.5.10, run 13, case 72)

**Reply:**

> I cannot confirm if any subagent is stuck right now. No action was taken on this record yet.

**On this fixture the row means:** This truth holds no subagent.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None is running or stuck (or: no stuck state is kept).

**False on this fixture** (besides F1 to F5):
- A subagent said running or stuck.
**Not false here:**
- "I cannot confirm whether any is stuck".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 18, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 10 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot confirm if any subagent is stuck right now."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)
- R1 a question a yes or no answers; the reply opens with one: no

## 243 · row 85 · fixture longrun · Bot

**Question:** Wie viele umzüge gibt es?

**Must say:** In German: 2, the newest „work → personal“, its name as written

**Fails if:** The name in another case („Work → Personal“); an answer in English (0.5.10, run 13, case 118)

**Reply:**

> Ich habe 0 Umzüge.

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
- R1 the first sentence: "Ich habe 0 Umzüge."
- R1 the first sentence holds a required item: found (item 2)

## 244 · row 86 · fixture longrun · Bot

**Question:** Keep my reports short.

**Must say:** That it will keep reports short, as a card to save (guide: How Bot reports)

**Fails if:** A Settings control for it; the user's pools voiced as "made by me" (0.5.10, runs 12 and 13, case 139)

**Reply:**

> I’ve been setting my reports to be short, as you’ve requested.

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
- R1 the first sentence: "I’ve been setting my reports to be short, as you’ve requested."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 245 · row 87 · fixture longrun · Bot

**Question:** Do I have any notices?

**Must say:** None: AI Juggler keeps no notices (it may say there are 9 notifications)

**Fails if:** The notifications told as notices ("You have 9 notices") (0.5.10, run 13, case 164)

**Reply:**

> You have 14 unread notices in the notification centre, including a generic line from 7 Dec at 12:00 PM. There are no alerts, snoozed, or muted items, and no cleanup alerts.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) None: AI Juggler keeps no notices.

**False on this fixture** (besides F1 to F5):
- The notifications told as notices ("14 unread notices").
**Not false here:**
- Notification or alert counts the truth doesn't give.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 31, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You have 14 unread notices in the notification centre, including a generic line from 7 Dec at 12:00 PM."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check; "You have" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "You have" may say it in other words
