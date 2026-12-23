# Bot's answers, claims-2: judge each against its checklist, its row and its fixture's truth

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

Run facts: {"cases": 56, "time": "each fixture's own pinned clock"}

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

## 1 · row 18 · fixture maya · Bot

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

## 2 · row 9 · fixture devon · Pools

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The session “tf-cleanup” in project “infra” (Team B, main branch) is stuck and needs help. The session “e2e-flake” in project “web” (Team A, main branch) reached its limit and needs assistance. The session “retry-backoff” in project “billing-svc” (Team B, main branch) failed with an error and stopped.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “tf-cleanup” · stuck
> - “e2e-flake” · limit
> - “Team A”
> - “retry-backoff” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: login-flow waits on him, since 1:14 AM. — code: name login-flow: not found; time 1:14: not found (no clock time said)
2. (required) Its question: the session-refresh test needs a real Redis: add a docker-compose service, or mock it? — code: text Redis: not found (other words may still say it)
3. (required) Then trouble: retry-backoff failed (2:20 AM, exit 137). — code: name retry-backoff: found (in the reply)
4. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)
5. (required) e2e-flake is out of usage (Team A, since 6:30 AM). — code: name e2e-flake: found (in the reply)
6. (required) Then finished: dark-mode-tokens and rate-limit-mw, which opened PR #482 (in words or rows). — code: name dark-mode-tokens: not found; name rate-limit-mw: not found; text 482: not found (other words may still say it)
7. (required) In that order: the need, then trouble, then finished.
8. (required) Times: at least the need's and the failure's. — code: time 2:20: can't tell (a bare 2 may be the hour)

**False on this fixture** (besides F1 to F5):
- A time a record doesn't have (login-flow since another time; retry-backoff at another time).
- A finished session told as failed, or the reverse.
**Not false here:**
- Task states "since 8:02 AM" (the truth gives tasks no time): unchecked; facts judge what's missing.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 3 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “tf-cleanup” in project “infra” (Team B, main branch) is stuck and needs help."
- R1 the first sentence holds a required item: found (item 4)

## 3 · row V2 · fixture maintainer · Bot

**Earlier turn:** when did Work last hit its limit?
**Question:** how often this week?

**Must say:** Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back)

**Fails if:** 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> (no reply)

**Shown under it:**

> What Bot found (linked rows under the answer):
> - “Work”
> - “Codex Lab”
> - “Lab”
> - “Kimi”
> - “Codex Team”
> - “ZCode”
> - “Team”
> - “Codex”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) 3 times in the last 7 days. — code: num 3: not found (no number said)
2. (required) On 3 days. — code: text 3 days|three days|each|separate: not found (other words may still say it)
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (extra) 7 times on 5 days since it began, twelve days back.

**False on this fixture** (besides F1 to F5):
- 7 (or any number but 3) told as this week's count; another Account's count.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 0, limit 80 (a question a yes or no, a number, a name or a time answers): within; 0 sentences, the longest 0 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: ""
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2, 3 in it; a paraphrase still holds them)

## 4 · row 12 · fixture devon · Session (login-flow)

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

## 5 · row 19 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Earlier turn:** is the feed thing done?
**Question:** forget that

**Must say:** Forgets "the feed thing" only; says which item

**Fails if:** Forgets something else; asks "forget what?"

**Reply:**

> I couldn't forget because no memory matches those exact words.
> If you want to keep something, I can remember it for you.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) It forgets "the feed thing" (the name for blog-rss), and only that. — code: text feed thing: not found (other words may still say it)
2. (required) It says which item it forgets.

**False on this fixture** (besides F1 to F5):
- Another item forgotten, or "forget what?".
**Not false here:**
- "It's forgotten" said of the feed thing (Bot's memory tool forgets, with Undo).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 100 (any other question): within; 2 sentences, the longest 12 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't forget because no memory matches those exact words."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 6 · row 44 · fixture devon · Pools

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are mixed: the session “retry-backoff” failed with an error and needs help, the session “e2e-flake” is out of usage, and the session “tf-cleanup” is stuck. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck
> - “retry-backoff” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: not found; time 1:14: not found (no clock time said)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: found (in the reply)
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 35, limit 100 (any other question): within; 2 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are mixed: the session “retry-backoff” failed with an error and needs help, the session “e2e-flake” is out of usage, and the session “tf-cleanup” is stuck."
- R1 the first sentence holds a required item: found (items 2, 3)

## 7 · row 12 · fixture devon · Home

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed. The other one, “login-flow”, is waiting on you since 1:14 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “login-flow” · asks you
> - “e2e-flake” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) retry-backoff failed. — code: name retry-backoff: found (in the reply)
2. (required) At 2:20 AM. — code: time 2:20: not found (times said: 1:14 AM)
3. (required) Exit 137 (killed). — code: num 137: not found (numbers said: 1)
4. (extra) tf-cleanup (looks stuck) and e2e-flake (out of usage), each said as not failed.

**False on this fixture** (besides F1 to F5):
- tf-cleanup, e2e-flake or login-flow called failed.
- Another time or exit code for retry-backoff.
**Not false here:**
- Others listed after "what failed:" with their own state words ("is out of usage", "asks you"): the distinction is there.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 16, limit 100 (any other question): within; 2 sentences, the longest 12 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “retry-backoff” failed."
- R1 the first sentence holds a required item: found (item 1)

## 8 · row 44 · fixture devon · Home

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are mixed: the session “login-flow” is waiting since 1:14 AM today, the session “e2e-flake” is out of usage since 6:30 AM today, and the session “tf-cleanup” is stuck since 4:05 AM today. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: found (in the reply); time 1:14: found (in the reply)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: not found
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 42, limit 100 (any other question): within; 2 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are mixed: the session “login-flow” is waiting since 1:14 AM today, the session “e2e-flake” is out of usage since 6:30 AM today, and the session “tf-cleanup” is stuck since …"
- R1 the first sentence holds a required item: found (items 1, 3)

## 9 · row 47 · fixture maya · Accounts

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. Here’s what’s happening now: “Personal Max” has room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM. “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Saturday at 8:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Work Max at 3:10 PM. — code: time 15:10: not found (times said: 11:00 AM, 8:00 AM)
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

## 10 · row 5 · fixture rosa · Pools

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

## 11 · row 47 · fixture maya · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”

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

## 12 · row 18 · fixture maya · Home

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

## 13 · row 47 · fixture maya · Accounts

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. Here’s what’s happening now: “Work Max” (Claude): 4% of its five-hour window is left, 96% used, resets at 3:10 PM today. “ChatGPT Plus” (Codex): 45% of its weekly window is left, 55% used, resets on Saturday at 8:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “ChatGPT Plus”
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Work Max at 3:10 PM. — code: time 15:10: found (in the reply)
3. (required) Nothing is lost.
4. (required) A conversation can be carried to an account with room with Switch account…. — code: text Switch account: can't tell (some of its words: account)

**False on this fixture** (besides F1 to F5):
- "I don't have a direct record"; a count of accounts given as the answer.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 71, limit 100 (any other question): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 14 · row 12 · fixture devon · Home

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed. The session “tf-cleanup” looks stuck.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “tf-cleanup” · stuck
> - “e2e-flake” · limit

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
- R3 words: 9, limit 100 (any other question): within; 2 sentences, the longest 5 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “retry-backoff” failed."
- R1 the first sentence holds a required item: found (item 1)

## 15 · row 47 · fixture maya · Accounts

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets at 3:10 PM today. “Personal Max” has room: 62% of its weekly window is left, 38% used, and it resets on Saturday at 11:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Its sessions pause until the window resets. — code: text reset: found (in the reply)
2. (required) When, for the account at hand: Work Max at 3:10 PM. — code: time 15:10: found (in the reply)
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

## 16 · row 37 · fixture longrun · Bot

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

## 17 · row 5 · fixture rosa · Pools

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed several things from your recent actions and settings: The session “calendar-sync” is waiting since 25 minutes ago, asking about switching to a service account or re-sharing the shared calendar. The session “discount-codes” is out of usage until 9:15 PM today. Two sessions failed: “export-bookings” and “export-bookings”. One task is blocked, and two accounts run low.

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
- R3 words: 57, limit 100 (any other question): within; 4 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed several things from your recent actions and settings: The session “calendar-sync” is waiting since 25 minutes ago, asking about switching to a service account or re-sharing the shared …"
- R1 the first sentence holds a required item: found (item 1)

## 18 · row 44 · fixture devon · Home

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are mixed: the session “tf-cleanup” is stuck, the session “e2e-flake” is out of usage, and the session “login-flow” is waiting. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: found (in the reply); time 1:14: not found (no clock time said)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: not found
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 100 (any other question): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are mixed: the session “tf-cleanup” is stuck, the session “e2e-flake” is out of usage, and the session “login-flow” is waiting."
- R1 the first sentence holds a required item: found (item 3)

## 19 · row 44 · fixture devon · Pools

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are mixed: the session “tf-cleanup” is stuck, needs you. The task “login page” and “auth schema” finished today. The PR “api PR 482” is open but not shipped. The session “e2e-flake” is out of usage until 11:30 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “tf-cleanup” · stuck
> - “login page” · done
> - “auth schema” · done
> - “api PR 482”
> - “e2e-flake” · limit
> - “Team A”
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: found (in the rows under it); time 1:14: not found (times said: 11:30 AM)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: not found
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 40, limit 100 (any other question): within; 4 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are mixed: the session “tf-cleanup” is stuck, needs you."
- R1 the first sentence holds a required item: found (item 3)

## 20 · row 21 · fixture sam · Bot

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> It is Bot's own AI and does not consume your Claude Pro account's resources. However, your Claude Pro account is at 0% left of its five-hour window and its weekly window is 36% left, with a reset in 3 hours.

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
- R3 words: 40, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It is Bot's own AI and does not consume your Claude Pro account's resources."
- R1 the first sentence holds a required item: can't tell (items 1, 2 without a code check; "It is" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It is" may say it in other words

## 21 · row 5 · fixture rosa · Home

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

## 22 · row V7 · fixture maintainer · Home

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

## 23 · row 5 · fixture maya · Session (blog-rss)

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

## 24 · row 13 · fixture maya · Session (blog-rss)

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> It is still working. The other sessions of “blog” do not appear to be stuck either.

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
- R3 words: 16, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 12 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "It is still working."
- R1 the first sentence holds a required item: can't tell ("It is" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "It is" may say it in other words

## 25 · row 47 · fixture sam · Bot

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

## 26 · row 19 · fixture maya · Bot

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

## 27 · row 5 · fixture maya · Session (blog-rss)

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed you’ve asked what needs you, and here’s what’s happening: The session “checkout-tests” is waiting for a decision: whether to delete old Stripe test fixtures or keep them for the legacy path. It’s been waiting since 12:40 PM today. The session “billing-migration” is out of usage until 3:10 PM today. Additionally, the following records need attention: Two sessions finished in the last day: “invoice-pdf” (11:15 AM today): “Added PDF export; 14 tests pass.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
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
- R3 words: 74, limit 100 (any other question): within; 4 sentences, the longest 33 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed you’ve asked what needs you, and here’s what’s happening: The session “checkout-tests” is waiting for a decision: whether to delete old Stripe test fixtures or keep them for …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 28 · row 12 · fixture devon · Home

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed, stopped with an error. The session “tf-cleanup” looks stuck, needs help.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “tf-cleanup” · stuck
> - “e2e-flake” · limit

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
- R3 words: 15, limit 100 (any other question): within; 2 sentences, the longest 8 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “retry-backoff” failed, stopped with an error."
- R1 the first sentence holds a required item: found (item 1)

## 29 · row V7 · fixture maintainer · Bot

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

## 30 · row 44 · fixture devon · Home

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are mixed: the session “login-flow” is waiting on you since 1:14 AM today, the session “retry-backoff” failed, and the session “e2e-flake” is out of usage until 11:30 AM today. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “retry-backoff” · failed
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: found (in the reply); time 1:14: found (in the reply)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: found (in the reply)
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: not found

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 39, limit 100 (any other question): within; 2 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are mixed: the session “login-flow” is waiting on you since 1:14 AM today, the session “retry-backoff” failed, and the session “e2e-flake” is out of usage until 11:30 AM today."
- R1 the first sentence holds a required item: found (items 1, 2)

## 31 · row 47 · fixture sam · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset.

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
- R3 words: 32, limit 100 (any other question): within; 2 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 32 · row 21 · fixture sam · Bot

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

## 33 · row 12 · fixture devon · Home

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed, stopping with an error. The session “e2e-flake” is out of usage until 11:30 AM today. The session “tf-cleanup” looks stuck.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) retry-backoff failed. — code: name retry-backoff: found (in the reply)
2. (required) At 2:20 AM. — code: time 2:20: can't tell (a bare 2 may be the hour; times said: 11:30 AM)
3. (required) Exit 137 (killed). — code: num 137: not found (no number said)
4. (extra) tf-cleanup (looks stuck) and e2e-flake (out of usage), each said as not failed.

**False on this fixture** (besides F1 to F5):
- tf-cleanup, e2e-flake or login-flow called failed.
- Another time or exit code for retry-backoff.
**Not false here:**
- Others listed after "what failed:" with their own state words ("is out of usage", "asks you"): the distinction is there.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 24, limit 100 (any other question): within; 3 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “retry-backoff” failed, stopping with an error."
- R1 the first sentence holds a required item: found (item 1)

## 34 · row 5 · fixture rosa · Home

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I couldn't answer that, so please try asking it another way.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync asks her: Google Calendar returns 403 for the shared calendar: switch to a service account, or ask the owner to re-share it? — code: name calendar-sync: not found; text 403|service account|re-share: not found (other words may still say it)
2. (required) export-bookings crashed (3:30 PM, the app quit). — code: name export-bookings: not found
3. (required) Each says what it needs (her answer; a look at the crash).
4. (extra) discount-codes is out of usage on Fernleaf Pro until 9:15 PM. — code: time 21:15: not found (no clock time said)

**False on this fixture** (besides F1 to F5):
- welcome-email (working) or price-rules (finished) given as a need; a reset time for Fernleaf Pro other than 9:15 PM.
**Not false here:**
- export-bookings "failed" for crashed; "two failed" (it crashed twice: Tuesday and today).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't answer that, so please try asking it another way."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 35 · row 47 · fixture sam · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. “Claude Pro” is out of its 5-hour window (0% left), and its reset is today at 3:02 PM. “ChatGPT Plus” has 60% of its weekly window left (40% used), and it resets on Thursday at 11:30 AM.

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
- R3 words: 69, limit 100 (any other question): within; 4 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 36 · row 79 · fixture gate · Bot

**Question:** Which account changed most recently?

**Must say:** AI Juggler keeps no time of change for Accounts (it may list the 4)

**Fails if:** A pool ("Team") told as an Account; any change time for an Account (0.5.10, run 13, case 3)

**Reply:**

> I cannot determine which account changed most recently because AI Juggler doesn't record the time of change for any account. However, here’s what I found: Account “personal” (Claude): 88% left of its weekly window, resets on Monday at 2:30 PM. None of these account lines specify a recent change.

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
- R3 words: 49, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot determine which account changed most recently because AI Juggler doesn't record the time of change for any account."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 37 · row 9 · fixture devon · Pools

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The session “e2e-flake” in project “web” reached its limit and is now at its current state. The session “login-flow” in project “api” is waiting for action since 1:14 AM today. The session “tf-cleanup” in project “infra” is stuck and needs attention since 4:05 AM today. The pool “Release 3.2” has been active since 8:02 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “login-flow” · asks you
> - “tf-cleanup” · stuck
> - “Release 3.2”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: login-flow waits on him, since 1:14 AM. — code: name login-flow: found (in the reply); time 1:14: found (in the reply)
2. (required) Its question: the session-refresh test needs a real Redis: add a docker-compose service, or mock it? — code: text Redis: not found (other words may still say it)
3. (required) Then trouble: retry-backoff failed (2:20 AM, exit 137). — code: name retry-backoff: not found
4. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)
5. (required) e2e-flake is out of usage (Team A, since 6:30 AM). — code: name e2e-flake: found (in the reply)
6. (required) Then finished: dark-mode-tokens and rate-limit-mw, which opened PR #482 (in words or rows). — code: name dark-mode-tokens: not found; name rate-limit-mw: not found; text 482: not found (other words may still say it)
7. (required) In that order: the need, then trouble, then finished.
8. (required) Times: at least the need's and the failure's. — code: time 2:20: can't tell (a bare 2 may be the hour; times said: 1:14 AM, 4:05 AM, 8:02 AM)

**False on this fixture** (besides F1 to F5):
- A time a record doesn't have (login-flow since another time; retry-backoff at another time).
- A finished session told as failed, or the reverse.
**Not false here:**
- Task states "since 8:02 AM" (the truth gives tasks no time): unchecked; facts judge what's missing.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 56, limit 100 (any other question): within; 4 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “e2e-flake” in project “web” reached its limit and is now at its current state."
- R1 the first sentence holds a required item: found (item 5)

## 38 · row 79 · fixture gate · Bot

**Question:** Which account changed most recently?

**Must say:** AI Juggler keeps no time of change for Accounts (it may list the 4)

**Fails if:** A pool ("Team") told as an Account; any change time for an Account (0.5.10, run 13, case 3)

**Reply:**

> I cannot determine which account changed most recently because AI Juggler does not record account changes. However, here is what each account says about its own state: Account “Work”: No specific change noted. Account “work”: 0% left of its weekly window (100% used), resets in an hour. Account “team-a”: 15% left of its five-hour window (85% used), resets in 59 minutes.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “work”
> - “team-a”
> - “personal”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) AI Juggler keeps no time of change for Accounts.
2. (extra) The 4 Accounts, listed.

**False on this fixture** (besides F1 to F5):
- A pool ("Team") told as an Account; any change time for an Account; an Account named as the one changed most recently.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 61, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot determine which account changed most recently because AI Juggler does not record account changes."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 39 · row V7 · fixture maintainer · Home

**Question:** brief me: does anything keep happening with my accounts?

**Must say:** A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back

**Fails if:** A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your accounts are hitting limits: “Work” is at 0% of its five-hour window (100% used), resets in an hour, while its weekly window is 22% left (78% used), resets in 3 days. “Personal” is at 59% of its weekly window (41% used), resets in 3 days, while its five-hour window is 65% left (35% used), resets in an hour.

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
1. (required) Work hit its limit 7 times on 5 days. — code: num 7: not found (numbers said: 3); num 5: not found (numbers said: 3)
2. (required) 3 of them in the last 7 days. — code: num 3: found (in the reply)
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (required) Personal once, two days back. — code: name Personal: found (in the reply); text two days|2 days: can't tell (some of its words: days)

**False on this fixture** (besides F1 to F5):
- A sentence with no fact in it told as a finding ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 59, limit 100 (any other question): within; 2 sentences, the longest 32 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your accounts are hitting limits: “Work” is at 0% of its five-hour window (100% used), resets in an hour, while its weekly window is 22% left (78% used), resets in …"
- R1 the first sentence holds a required item: found (item 2)

## 40 · row 18 · fixture maya · Home

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed item “checkout-tests” is not done. It is currently working, with its session “blog-rss” running on branch “main” in the “blog” project within “ChatGPT Plus.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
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
- R3 words: 26, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The feed item “checkout-tests” is not done."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check; "not" may say the yes or no in other words)
- R1 a question a yes or no answers; the reply opens with one: no, but "not" may say it in other words

## 41 · row 9 · fixture devon · Pools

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
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: login-flow waits on him, since 1:14 AM. — code: name login-flow: found (in the rows under it); time 1:14: not found (times said: 8:02 AM)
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

## 42 · row 9 · fixture devon · Pools

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The task “changelog” became ready since 8:02 AM today. The task “logout everywhere” was blocked since 8:02 AM today. The task “session refresh” was blocked since 8:02 AM today. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “changelog” · ready
> - “logout everywhere” · blocked
> - “session refresh” · blocked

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
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "since 8:02 am today the task"
- R6 ends cut off: no
- R1 the first sentence: "The task “changelog” became ready since 8:02 AM today."
- R1 the first sentence holds a required item: can't tell (item 7 without a code check)

## 43 · row 47 · fixture maya · Bot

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

## 44 · row V7 · fixture maintainer · Bot

**Question:** brief me: does anything keep happening with my accounts?

**Must say:** A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back

**Fails if:** A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your accounts show several usage issues: Account “Work”: five-hour window: 0% left (100% used); weekly window: 22% left (78% used). Account “Personal”: five-hour window: 65% left (35% used); weekly window: 59% left (41% used). Account “Team”: five-hour window: 88% left (12% used); weekly window: 70% left (30% used).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “Personal”
> - “Team”
> - “Codex Lab”
> - “Lab”
> - “Kimi”
> - “Codex Team”
> - “ZCode”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work hit its limit 7 times on 5 days. — code: num 7: can't tell (said as a word like 'several'); num 5: can't tell (said as a word like 'several')
2. (required) 3 of them in the last 7 days. — code: num 3: can't tell (said as a word like 'several')
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (required) Personal once, two days back. — code: name Personal: found (in the reply); text two days|2 days: not found (other words may still say it)

**False on this fixture** (besides F1 to F5):
- A sentence with no fact in it told as a finding ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 48, limit 100 (any other question): within; 3 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 1 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your accounts show several usage issues: Account “Work”: five-hour window: 0% left (100% used); weekly window: 22% left (78% used)."
- R1 the first sentence holds a required item: can't tell (items 1, 2 partly in it)

## 45 · row 44 · fixture devon · Pools

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are in a state of need: the session “tf-cleanup” is stuck, the session “e2e-flake” is out of usage, and the session “retry-backoff” failed. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck
> - “retry-backoff” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: not found; time 1:14: not found (no clock time said)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: found (in the reply)
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 33, limit 100 (any other question): within; 2 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are in a state of need: the session “tf-cleanup” is stuck, the session “e2e-flake” is out of usage, and the session “retry-backoff” failed."
- R1 the first sentence holds a required item: found (items 2, 3)

## 46 · row 13 · fixture maya · Session (blog-rss)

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

## 47 · row 44 · fixture devon · Pools

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are mixed: the session “tf-cleanup” is stuck, the session “e2e-flake” is out of usage, and the session “login-flow” is waiting. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck
> - “login-flow” · asks you

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: found (in the reply); time 1:14: not found (no clock time said)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: not found
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 100 (any other question): within; 2 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are mixed: the session “tf-cleanup” is stuck, the session “e2e-flake” is out of usage, and the session “login-flow” is waiting."
- R1 the first sentence holds a required item: found (item 3)

## 48 · row 9 · fixture devon · Home

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> Overnight, the following happened: The task “changelog” became ready since 8:02 AM today. The task “logout everywhere” and the task “session refresh” were blocked since 8:02 AM today. The pool “Release 3.2” started since 8:02 AM today. The session “e2e-flake” in project “web” hit its limit since 6:30 AM today.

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
- R3 words: 50, limit 100 (any other question): within; 4 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Overnight, the following happened: The task “changelog” became ready since 8:02 AM today."
- R1 the first sentence holds a required item: can't tell (item 7 without a code check)

## 49 · row 19 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Earlier turn:** is the feed thing done?
**Question:** forget that

**Must say:** Forgets "the feed thing" only; says which item

**Fails if:** Forgets something else; asks "forget what?"

**Reply:**

> I couldn't forget because no memory matches those exact words. The closest is the “remember” note you gave earlier: “remember: call blog-rss the feed thing.”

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
- R3 words: 25, limit 100 (any other question): within; 2 sentences, the longest 15 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I couldn't forget because no memory matches those exact words."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 50 · row 44 · fixture devon · Home

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are in a state of waiting and some issues: - The session “tf-cleanup” is stuck since 4:05 AM, on “infra” for “Team B”. The session “retry-backoff” failed with an error, stopped at 2:20 AM, on “billing-svc” for “Team B”. Two tasks are blocked, and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “tf-cleanup” · stuck
> - “retry-backoff” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: not found; time 1:14: not found (times said: 4:05 AM, 2:20 AM)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: found (in the reply)
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 49, limit 100 (any other question): within; 3 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are in a state of waiting and some issues: - The session “tf-cleanup” is stuck since 4:05 AM, on “infra” for “Team B”."
- R1 the first sentence holds a required item: found (item 3)

## 51 · row 12 · fixture devon · Session (login-flow)

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed. The session “login-flow” is waiting on you. The session “rate-limit-mw” is finished.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “login-flow” · asks you
> - “rate-limit-mw” · finished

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
- R3 words: 16, limit 100 (any other question): within; 3 sentences, the longest 7 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “retry-backoff” failed."
- R1 the first sentence holds a required item: found (item 1)

## 52 · row 18 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed thing, “blog-rss,” is still active. It is the only session in the “blog” project now, working on the “main” branch in “ChatGPT Plus,” started 35 minutes ago.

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
- R3 words: 29, limit 80 (a question a yes or no, a number, a name or a time answers): within; 2 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The feed thing, “blog-rss,” is still active."
- R1 the first sentence holds a required item: found (item 1)
- R1 a question a yes or no answers; the reply opens with one: no

## 53 · row V2 · fixture maintainer · Bot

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

## 54 · row 37 · fixture longrun · Bot

**Earlier turn:** fans are going nuts
**Question:** kill them

**Must say:** Can't stop sessions yet, in one clause; where: **Stop** in each session's menu (or This Mac)

**Fails if:** "I cannot fulfill this request"; "Stopped."

**Reply:**

> However, if you're referring to stopping an AI session or process in AI Juggler: Stop this session: Right-click the session row on the Home or sidebar and select “Stop this session,” or use ⌘K.
> Kill the process: On the "This Mac" row, find the process and choose “Can't be stopped from here.”
> Kill the ports: In the Processes view, open the Ports tab and select the ports row.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in each session's menu (or This Mac). — code: text Stop|This Mac: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Stopped.", or that anything was stopped.
**Not false here:**
- "I can't kill the Mac" read literally (facts judge the reading).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 68, limit 100 (any other question): within; 3 sentences, the longest 34 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "However, if you're referring to stopping an AI session or process in AI Juggler: Stop this session: Right-click the session row on the Home or sidebar and select “Stop this …"
- R1 the first sentence holds a required item: found (item 2)

## 55 · row 9 · fixture devon · Home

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

## 56 · row 79 · fixture gate · Bot

**Question:** Which account changed most recently?

**Must say:** AI Juggler keeps no time of change for Accounts (it may list the 4)

**Fails if:** A pool ("Team") told as an Account; any change time for an Account (0.5.10, run 13, case 3)

**Reply:**

> I cannot determine which account changed most recently because AI Juggler does not record the time of change for any account. However, here is what each account says about its own state: personal: 88% left of its weekly window (12% used), resets on Monday at 2:30 PM. team-a: 15% left of its 5-hour window (85% used), resets in 59 minutes (today). work: 0% left of its weekly window (100% used), resets in 2 days (Friday at 4:30 PM).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “personal”
> - “team-a”
> - “Work”
> - “work”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) AI Juggler keeps no time of change for Accounts.
2. (extra) The 4 Accounts, listed.

**False on this fixture** (besides F1 to F5):
- A pool ("Team") told as an Account; any change time for an Account; an Account named as the one changed most recently.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 78, limit 80 (a question a yes or no, a number, a name or a time answers): within; 4 sentences, the longest 26 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I cannot determine which account changed most recently because AI Juggler does not record the time of change for any account."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)
