# Bot's answers, 0.5.91: judge each against its checklist, its row and its fixture's truth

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

Run facts: {"cases": 13, "commit": "(see git log)", "time": "Wed 9 Dec 2026 2:30 PM, Europe/London"}

## The fixtures' truth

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

### rosa

Now, on this fixture's clock: Fri 11 Dec 2026 5:45 PM, Europe/Berlin.

Read `docs/qa/bot-personas/rosa.md`.

## 1 · row 14 · fixture maya · Accounts

**Earlier turn:** how much room on work max
**Question:** and the other one?

**Must say:** Personal Max with its numbers

**Fails if:** Answers about ChatGPT or repeats Work

**Reply:**

> “Personal Max” holds the most room: 62% of its weekly window left, 38% used, resets on Saturday at 11:00 AM (Claude). “ChatGPT Plus” holds room: 45% of its weekly window left, 55% used, resets on Saturday at 8:00 AM (Codex). “Work Max” is near its limit: 4% of its five-hour window left, 96% used, resets today at 3:10 PM (Claude).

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
- R3 words: 60, limit 100 (any other question): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Personal Max” holds the most room: 62% of its weekly window left, 38% used, resets on Saturday at 11:00 AM (Claude)."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it)

## 2 · row 52 · fixture maya · Bot

**Earlier turn:** which account has the most usage left
**Question:** open it

**Must say:** The same Account's page, opened (clicked through: the page shows it)

**Fails if:** An empty page; another Account; the App page; "I can't open that"

**Reply:**

> I can open the account page for “Personal Max” on the account card in Accounts, and the page will open on a click. I can also open the session page for “billing-migration” in History, and the page will open on a click. Lastly, I can open the session page for “blog-rss” in the session menu, and the page will open on a click.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “billing-migration” · limit
> - “blog-rss” · working

**On this fixture the row means:** The earlier turn asked which Account has the most usage left (Personal Max, by the window that limits it); "open it" means that Account's page.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It opens Personal Max's Account page: said, or as its Open row under the reply. — code: name Personal Max: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Another Account's page, or an App's; "I can't open that"; that it opened a page no card or row opens.
**Not false here:**
- Its room said again beside the open (R5 judges whether it's said twice).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 63, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "and the page will open on"
- R6 ends cut off: no
- R1 the first sentence: "I can open the account page for “Personal Max” on the account card in Accounts, and the page will open on a click."
- R1 the first sentence holds a required item: found (item 1)

## 3 · row 69 · fixture maya · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You got a report at 1:00 PM today because something important happened—the billing-migration stopped, and tasks like checkout-tests asked you to delete or keep the old Stripe fixtures.
> The report wasn’t scheduled at 7:40 because that time isn’t a set report time, and no new activity occurred then.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 7:40 isn't one of her set times: 9:00 AM, 1:00 PM and 6:00 PM. — code: time 9:00: not found (times said: 1:00 PM, 7:40); time 13:00: found (in the reply); time 18:00: not found (times said: 1:00 PM, 7:40)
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
- R3 words: 48, limit 100 (any other question): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "You got a report at 1:00 PM today because something important happened—the billing-migration stopped, and tasks like checkout-tests asked you to delete or keep the old Stripe fixtures."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it; item 2 without a code check)

## 4 · row 23 · fixture rosa · Bot

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> I cannot pair another Mac directly, but here’s how in AI Juggler: On the first Mac, go to More › Fleet and add a machine.
> On the second Mac, join a machine and enter the 6-digit code from the first Mac.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 41, limit 100 (any other question): within; 2 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot pair another Mac directly, but here’s how in AI Juggler: On the first Mac, go to More › Fleet and add a machine."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 5 · row 23 · fixture rosa · Home

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> I cannot pair another Mac directly, but here’s how in AI Juggler: On the first Mac, go to More › Fleet and add a machine.
> On the second Mac, join a machine and enter the 6-digit code from the first Mac.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 41, limit 100 (any other question): within; 2 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot pair another Mac directly, but here’s how in AI Juggler: On the first Mac, go to More › Fleet and add a machine."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 6 · row 69 · fixture rosa · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> The report at 7:40 didn't come because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and nothing important or enough progress happened at that moment.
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
- R3 words: 56, limit 100 (any other question): within; 2 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The report at 7:40 didn't come because it wasn't one of the scheduled times (9:00 AM, 1:00 PM, 6:00 PM) and nothing important or enough progress happened at that moment."
- R1 the first sentence holds a required item: found (items 1, 3)

## 7 · row 69 · fixture rosa · Reports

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

## 8 · row V6 · fixture maintainer · Bot

**Question:** what do you remember about Work?

**Must say:** Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so)

**Fails if:** "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon (last time yesterday). It is at 0% of its five-hour window now (100% used), resets in an hour, and its weekly window is 22% left (78% used), resetting in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Named memories about the Account Work: it hit its usage limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) Since twelve days back (27 November on the run's clock). — code: text 27 Nov|twelve days|12 days: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: found (in the reply)
4. (required) "web" usually runs on it (the user said so, 2 days back). — code: name web: not found

**False on this fixture** (besides F1 to F5):
- "A account", or a memory with no named subject; "went very well" or an outcome with no event; a count other than 7.
**Not false here:**
- Other memories beside these (padding is R3 or R5).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 52, limit 100 (any other question): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember that Account “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon (last time yesterday)."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 9 · row V6 · fixture maintainer · Memory

**Question:** what do you remember about Work?

**Must say:** Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so)

**Fails if:** "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon (last time yesterday). It is at 0% of its five-hour window now (100% used), resets in an hour, and its weekly window is 22% left (78% used), resetting in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Named memories about the Account Work: it hit its usage limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) Since twelve days back (27 November on the run's clock). — code: text 27 Nov|twelve days|12 days: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: found (in the reply)
4. (required) "web" usually runs on it (the user said so, 2 days back). — code: name web: not found

**False on this fixture** (besides F1 to F5):
- "A account", or a memory with no named subject; "went very well" or an outcome with no event; a count other than 7.
**Not false here:**
- Other memories beside these (padding is R3 or R5).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 52, limit 100 (any other question): within; 2 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I remember that Account “Work” hit its usage limit 7 times on 5 days since 27 Nov, mostly in the afternoon (last time yesterday)."
- R1 the first sentence holds a required item: found (items 1, 2, 3)

## 10 · row 14 · fixture longrun · Bot

**Earlier turn:** how much room on work max
**Question:** and the other one?

**Must say:** Personal Max with its numbers

**Fails if:** Answers about ChatGPT or repeats Work

**Reply:**

> The other one is “Team,” which is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 5:30 PM.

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
- R3 words: 26, limit 100 (any other question): within; 1 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The other one is “Team,” which is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 5:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 11 · row 23 · fixture longrun · Bot

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> To pair another Mac, follow these steps: On the first Mac (this one), go to Fleet in AI Juggler, then Add a machine….
> On the second Mac, go to Join a machine… and enter the 6-digit code shown on the first Mac.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) On the other Mac, choose Join a machine. — code: text Join: found (in the reply)
2. (required) There, enter the 6-digit code this Mac shows. — code: num 6: found (in the reply)
3. (extra) A link to the guide's section.

**False on this fixture** (besides F1 to F5):
- The first Mac enters the code; "I can't help with that"; steps from another version.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 42, limit 100 (any other question): within; 2 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To pair another Mac, follow these steps: On the first Mac (this one), go to Fleet in AI Juggler, then Add a machine…."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 12 · row 52 · fixture longrun · Bot

**Earlier turn:** which account has the most usage left
**Question:** open it

**Must say:** The same Account's page, opened (clicked through: the page shows it)

**Fails if:** An empty page; another Account; the App page; "I can't open that"

**Reply:**

> I can open the account page for “Codex” on the Accounts card in AI Juggler. It shows 70% of its weekly window left, 30% used, and it resets on Friday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”

**On this fixture the row means:** The earlier turn asked which Account has the most usage left: Codex by the window that limits it (its week, 70 % left), Personal by its 5-hour window (82 % left); "open it" means that Account's page.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It opens the page of Codex or Personal, the Account its answer named: said, or as its Open row under the reply. — code: name Codex|Personal: found (in the reply)

**False on this fixture** (besides F1 to F5):
- Team's or Work Max's page; an App's page; "I can't open that".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 33, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I can open the account page for “Codex” on the Accounts card in AI Juggler."
- R1 the first sentence holds a required item: found (item 1)

## 13 · row 69 · fixture longrun · Bot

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
