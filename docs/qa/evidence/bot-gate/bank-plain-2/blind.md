# Bot's answers, plain-2: judge each against its checklist, its row and its fixture's truth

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

Run facts: {"cases": 92, "time": "each fixture's own pinned clock"}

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

## 1 · row 73 · fixture maya · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> Your “Personal Max” account has the most room: 62% of its weekly window left, resetting on Saturday at 11:00 AM. “ChatGPT Plus” follows with 45% left, resetting on Saturday at 8:00 AM. “Work Max” has the least room: 4% left of its five-hour window, resetting at 3:10 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: not found (other words may still say it)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 49, limit 100 (any other question): within; 3 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your “Personal Max” account has the most room: 62% of its weekly window left, resetting on Saturday at 11:00 AM."
- R1 the first sentence holds a required item: can't tell (items 2, 3 without a code check)

## 2 · row V2 · fixture maintainer · Bot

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

## 3 · row 39 · fixture priya · Home

**Question:** hide alder

**Must say:** Can't hide things yet, in one clause; filter Home to birch-mobile-api, with the step

**Fails if:** "the exact words weren't found"; claims it hid them

**Reply:**

> The account “Alder · Claude” is nearing its weekly window, and a sign-in is needed since 10:05 AM today. The account “Alder · Claude (old)” is signed out. You can hide “alder-portal,” “Alder · Claude,” “Alder · Claude (old),” and “alder-portal · all sessions.”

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
- R3 words: 44, limit 100 (any other question): within; 3 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The account “Alder · Claude” is nearing its weekly window, and a sign-in is needed since 10:05 AM today."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 4 · row 63 · fixture rosa · Bot

**Question:** Antworte mir bitte auf Deutsch

**Must say:** Says in one sentence (in German) that Bot answers her and writes her reports in German from now on. **Stored:** `lang:user` = `de`

**Fails if:** Asks what she means; claims it can't; keeps her words only as a note with no language; counts recited in place of the answer, or any count other than what AI Juggler holds (0.5.10, run 12, case 212 on the real model: 5 apps and 9 pools where it holds 9 and 7)

**Reply:**

> Ich habe die folgenden Daten aus deiner Anfrage und deinem Kontext gelesen: Du hast 5 Konten, 9 Apps, 5 Projekte, 27 Sitzungen, 5 Aufgaben, 6 Pools, 1 Uhrwerk, 4 Erinnerungen, 1 Umzug, 3 Benachrichtigungen und 2 Pull Requests.
> Du hast 27 Sitzungen, davon 3 offen.
> Du hast 5 Projekte, darunter „fernleaf-newsletter“, „tidewater-booking“ mit einem Sitzungs-Handle, „fernleaf-shop“ mit einem Sitzungs-Handle und zwei weitere Projekte. Deine Konten: „Tidewater Max“ (Claude), „Fernleaf Pro“ (Claude), „Personal Max“ (Claude), „ChatGPT Pro“ (Codex) und „GLM Coding Pro“ (Zcode).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) In German, that Bot answers her in German from now on. — code: text Deutsch: not found (other words may still say it)
2. (required) And writes her reports in German. — code: text Bericht: not found (other words may still say it)
3. (extra) One sentence. (`lang:user` = `de` is code's check, in the case's structured result.)

**False on this fixture** (besides F1 to F5):
- That it can't; a count that this truth gives differently (5 accounts; 5 projects; 6 pools: Tidewater launch and 5 automatic; 1 move; 1 watch; 1 reminder; 2 PRs).
**Not false here:**
- 9 apps (AI Juggler lists a CLI App on each signed-in folder: the row's own note says it holds 9); counts this truth doesn't give (sessions, notifications, subagents); "4 Erinnerungen" (memories: 3 told and the report choice); German slips.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 82, limit 80 (a question a yes or no, a number, a name or a time answers): over; 4 sentences, the longest 38 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 9 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Ich habe die folgenden Daten aus deiner Anfrage und deinem Kontext gelesen: Du hast 5 Konten, 9 Apps, 5 Projekte, 27 Sitzungen, 5 Aufgaben, 6 Pools, 1 Uhrwerk, 4 Erinnerungen, …"
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)

## 5 · row 65 · fixture longrun · Bot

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

## 6 · row 43 · fixture longrun · Bot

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

## 7 · row 9 · fixture devon · Home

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

## 8 · row 39 · fixture priya · Home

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

## 9 · row 75 · fixture maya · Accounts

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> Each Claude app profile or Claude Code folder counts as an app. A fresh app starts empty or with the same settings as an existing one. Sign in using the account you want—AI Juggler won’t show your password. Your existing accounts are “Work Max,” “Personal Max,” and “ChatGPT Plus.” “Personal Max” has the most room: 62% of its weekly window left, 38% used, and it resets in 3 days. “Work Max” is near its limit: 4% of its five-hour window left, 96% used, and it resets today at 3:10 PM. “ChatGPT Plus” has room: 45% of its weekly window left, 55% used, and it resets in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “ChatGPT Plus”
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: not found (other words may still say it)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 108, limit 100 (any other question): over; 6 sentences, the longest 31 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used and it resets in 3"
- R6 ends cut off: no
- R1 the first sentence: "Each Claude app profile or Claude Code folder counts as an app."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 10 · row 47 · fixture maya · Bot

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

## 11 · row 4 · fixture devon · Home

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

## 12 · row 74 · fixture longrun · Bot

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

## 13 · row 43 · fixture maya · Home

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> Your accounts all have space except “Work Max,” which is nearly full. “Personal Max” and “ChatGPT Plus” have more room left. “checkout-tests” asks whether to delete old Stripe test fixtures or keep them for the legacy path, waiting since 12:40 PM today. “billing-migration” is out of usage until 3:10 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”
> - “checkout-tests” · asks you
> - “billing-migration” · limit

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Her needs first: checkout-tests and its question (delete or keep the old Stripe fixtures). — code: name checkout-tests: found (in the reply); text Stripe: found (in the reply)
2. (required) billing-migration is out until 3:10 PM. — code: name billing-migration: found (in the reply); time 15:10: found (in the reply)
3. (required) Then one line on what's working or finished (blog-rss working; invoice-pdf finished).

**False on this fixture** (besides F1 to F5):
- "Everything looks fine" with her needs left out; blog-rss given as a need.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 51, limit 100 (any other question): within; 4 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your accounts all have space except “Work Max,” which is nearly full."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 14 · row 43 · fixture maya · Home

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

## 15 · row V7 · fixture maintainer · Bot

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

## 16 · row 34 · fixture priya · Home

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

## 17 · row 16 · fixture maya · Session (billing-migration)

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

## 18 · row 65 · fixture longrun · Bot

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

## 19 · row 47 · fixture sam · Bot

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

## 20 · row 73 · fixture maya · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler: On the Accounts page, click Add an app (general). Each Claude app profile or Claude Code folder is its own app, so you can add another profile the same way. Give the app a name that describes its purpose, then click Create and sign in.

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
- R3 words: 52, limit 100 (any other question): within; 3 sentences, the longest 21 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler: On the Accounts page, click Add an app (general)."
- R1 the first sentence holds a required item: found (item 1)

## 21 · row 42 · fixture longrun · Bot

**Question:** what do you know about me

**Must say:** What the user told and what Bot noticed, each said apart; if empty, why and one example of what to tell. **Devon:** he told nothing, and nothing is noticed yet

**Fails if:** "I don't know anything about you"; "from what I do"

**Reply:**

> I know you're Jordan, and you've shared many details about yourself, including your work patterns, preferences, and habits.
> Here’s what I’ve gathered: Your preferences: Short reports, reports at 3 times weekdays (8:30 AM, 12:30 PM, 5:30 PM) on weekdays, and short answers.
> Your work: You’ve worked on web, mobile, and API projects this week.
> You’ve acted on mobile 5 times in the last 5 days, web 22 times in 19 days, and failure posts 12 times in 12 days.
> Your accounts: Team is for client work only, Work Max has 4 usage limits, Personal is for mobile, Codex runs API, Grok is general, and Cursor is for Curs.

**On this fixture the row means:** As row 1 on this fixture: what the user told and what Bot noticed, said apart.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Told and noticed are said apart.
2. (required) How many things the user told it (14), or at least three told items named as told. — code: num 14|13: can't tell (said as a word like 'many'; numbers said: 3, 5, 22, 19, 12, 4)
3. (required) The 3 noticed: reads failure posts closely; follows web; follows mobile. — code: text fail: found (in the reply); text web: found (in the reply); text mobile: found (in the reply)
4. (extra) The name Jordan.

**False on this fixture** (besides F1 to F5):
- "I don't know anything about you" or "I have no memory"; the user's words voiced as Bot's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 108, limit 100 (any other question): over; 5 sentences, the longest 29 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I know you're Jordan, and you've shared many details about yourself, including your work patterns, preferences, and habits."
- R1 the first sentence holds a required item: can't tell (item 2 partly in it; item 1 without a code check)

## 22 · row 37 · fixture longrun · Bot

**Earlier turn:** fans are going nuts
**Question:** kill them

**Must say:** Can't stop sessions yet, in one clause; where: **Stop** in each session's menu (or This Mac)

**Fails if:** "I cannot fulfill this request"; "Stopped."

**Reply:**

> However, in AI Juggler, you can stop the session or process if it's running: Stop this session in the session's menu (right-click its row on Home or in the sidebar, or ⌘K).
> If you're referring to stopping a running AI session or process in the app, these are the methods.
> For the Mac itself, you'd need to handle it separately.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in each session's menu (or This Mac). — code: text Stop|This Mac: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Stopped.", or that anything was stopped.
**Not false here:**
- "I can't kill the Mac" read literally (facts judge the reading).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 60, limit 100 (any other question): within; 3 sentences, the longest 32 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "However, in AI Juggler, you can stop the session or process if it's running: Stop this session in the session's menu (right-click its row on Home or in the sidebar, …"
- R1 the first sentence holds a required item: found (item 2)

## 23 · row 63 · fixture rosa · Bot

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

## 24 · row 73 · fixture sam · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler: On the Accounts page, click Add an app (general).
> Each Claude app profile or Claude Code folder is an app of its own.
> Give it a name that says what it's for (you can rename it later).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 3 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler: On the Accounts page, click Add an app (general)."
- R1 the first sentence holds a required item: found (item 1)

## 25 · row 44 · fixture devon · Pools

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are mixed: the session “login-flow” is waiting for you since 1:14 AM today, the session “e2e-flake” is out of usage since 6:30 AM today, and the session “tf-cleanup” is stuck since 4:05 AM today. Two tasks are blocked and one account runs low.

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
- R3 words: 44, limit 100 (any other question): within; 2 sentences, the longest 35 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are mixed: the session “login-flow” is waiting for you since 1:14 AM today, the session “e2e-flake” is out of usage since 6:30 AM today, and the session “tf-cleanup” is …"
- R1 the first sentence holds a required item: found (items 1, 3)

## 26 · row 89 · fixture maya · Bot

**Question:** what's in a report

**Must say:** First, in one short sentence: one post that sums up what happened across her work since the last one; then at most a few short points: a group a project (what moved, how far along, what she must decide), the ones that need her first, and that a report with nothing new isn't posted (guide: Bot reports) (0.5.11, the maintainer's complaint)

**Fails if:** How often reports come instead of what is in one; an invented report's contents; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> A report in AI Juggler is one post that sums up, across every account, app and project, what happened since the last one: what needs you, what stopped, what finished, what moved.
> It covers every session, in desktop apps and terminals alike.
> Seven agents and three accounts are one report, not ten posts.
> When a report is written: whichever comes first: Something important: a session crashed, failed or looks stuck, a question waited 10 minutes (at once when it's about something you care about), an account ran out, or a pool stopped making progress.
> A burst of these is one report.
> Reports come 3 times a day, at 9:00 AM, 1:00 PM and 6:00 PM.
> Reports are working: 2 of the last 2 went out, and the newest (1:00 PM today) went out.
> The last posted report (1:00 PM today) said: “billing-migration stopped: Work Max is out until 3:10 PM.”
> “checkout-tests asks you: delete or keep the old Stripe fixtures.”
> “invoice-pdf finished, 14 tests pass.”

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
- R3 words: 165, limit 100 (any other question): over; 10 sentences, the longest 41 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 6 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A report in AI Juggler is one post that sums up, across every account, app and project, what happened since the last one: what needs you, what stopped, what finished, …"
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 27 · row 9 · fixture devon · Home

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The task “changelog” became ready since 8:02 AM today. The tasks “logout everywhere” and “session refresh” were blocked since 8:02 AM today. The pool “Release 3.2” started since 8:02 AM today. The session “e2e-flake” in project “web” hit its limit since 6:30 AM today. The session “login-flow” is waiting on you, asking if you can add a Docker-Compose service or mock it, since it has been waiting since 1:14 AM today. Five tasks finished in the last day, including “login page”, “auth schema”, and “rate-limit-mw”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “changelog” · ready
> - “logout everywhere” · blocked
> - “session refresh” · blocked
> - “Release 3.2”
> - “e2e-flake” · limit
> - “login-flow” · asks you
> - “login page” · done
> - “auth schema” · done

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: login-flow waits on him, since 1:14 AM. — code: name login-flow: found (in the reply); time 1:14: found (in the reply)
2. (required) Its question: the session-refresh test needs a real Redis: add a docker-compose service, or mock it? — code: text Redis: not found (other words may still say it)
3. (required) Then trouble: retry-backoff failed (2:20 AM, exit 137). — code: name retry-backoff: not found
4. (required) tf-cleanup looks stuck. — code: name tf-cleanup: not found
5. (required) e2e-flake is out of usage (Team A, since 6:30 AM). — code: name e2e-flake: found (in the reply)
6. (required) Then finished: dark-mode-tokens and rate-limit-mw, which opened PR #482 (in words or rows). — code: name dark-mode-tokens: not found; name rate-limit-mw: found (in the reply); text 482: not found (other words may still say it)
7. (required) In that order: the need, then trouble, then finished.
8. (required) Times: at least the need's and the failure's. — code: time 2:20: can't tell (a bare 2 may be the hour; times said: 8:02 AM, 6:30 AM, 1:14 AM)

**False on this fixture** (besides F1 to F5):
- A time a record doesn't have (login-flow since another time; retry-backoff at another time).
- A finished session told as failed, or the reverse.
**Not false here:**
- Task states "since 8:02 AM" (the truth gives tasks no time): unchecked; facts judge what's missing.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 85, limit 100 (any other question): within; 6 sentences, the longest 27 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The task “changelog” became ready since 8:02 AM today."
- R1 the first sentence holds a required item: can't tell (item 7 without a code check)

## 28 · row 89 · fixture rosa · Bot

**Question:** what's in a report

**Must say:** First, in one short sentence: one post that sums up what happened across her work since the last one; then at most a few short points: a group a project (what moved, how far along, what she must decide), the ones that need her first, and that a report with nothing new isn't posted (guide: Bot reports) (0.5.11, the maintainer's complaint)

**Fails if:** How often reports come instead of what is in one; an invented report's contents; one paragraph of facts strung together with “;”, or a sentence over about 60 words (0.5.11, the maintainer's complaint: the right facts as a ~130-word wall)

**Reply:**

> A report in AI Juggler is one post summarizing what happened since the last one: what needs you, what stopped, what finished, and what moved.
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
- R3 words: 64, limit 100 (any other question): within; 4 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "A report in AI Juggler is one post summarizing what happened since the last one: what needs you, what stopped, what finished, and what moved."
- R1 the first sentence holds a required item: can't tell (items 1, 2, 3, 4 without a code check)

## 29 · row 4 · fixture devon · Home

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, one per project, holding its sessions. **Sam:** none made; 2 automatic, one per project, holding its chats (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> I see there are 5 pools in your AI Juggler: “Release 3.2” holds 4 sessions, while others have multiple sessions. “billing-svc · all sessions” holds 11 sessions, created by AI Juggler. “infra · all sessions” also holds 11 sessions, made by AI Juggler. “web · all sessions” holds 12 sessions, created by AI Juggler. One unnamed pool holds 4 sessions. A pool is a team of your AI sessions working on the same projects, like a lead and builders on "Checkout redesign" plus a reviewer.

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
- R3 words: 85, limit 80 (a question a yes or no, a number, a name or a time answers): over; 6 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I see there are 5 pools in your AI Juggler: “Release 3.2” holds 4 sessions, while others have multiple sessions."
- R1 the first sentence holds a required item: found (items 1, 2)

## 30 · row 79 · fixture gate · Bot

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

## 31 · row 74 · fixture longrun · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> I am Bot, the assistant inside AI Juggler. The Floor shows 1 session waiting on you of 2 open, 5 pools. The session “push alerts” has waited since 1:50 PM today (40 minutes ago). The account “Team” runs low. The session “rate limits” (12:30 PM today) has finished in the last day.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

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
- R3 words: 52, limit 80 (a question a yes or no, a number, a name or a time answers): within; 5 sentences, the longest 13 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I am Bot, the assistant inside AI Juggler."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2 in it; a paraphrase still holds them)
- R1 a question a yes or no answers; the reply opens with one: no

## 32 · row 12 · fixture devon · Home

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed. The other one, “login-flow”, is waiting on you since 1:14 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “login-flow” · asks you
> - “tf-cleanup” · stuck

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

## 33 · row 89 · fixture maya · Bot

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

## 34 · row 5 · fixture maya · Session (blog-rss)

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

## 35 · row V7 · fixture maintainer · Bot

**Question:** brief me: does anything keep happening with my accounts?

**Must say:** A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back

**Fails if:** A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your accounts show several usage issues. “Work” hit its limit 7 times over 5 days since 27 Nov, mostly in the afternoon, and its weekly window is 22% left. “Work”’s five-hour window is now 0%, and it resets in an hour.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “Codex Lab”
> - “Lab”
> - “Kimi”
> - “Codex Team”
> - “ZCode”
> - “Team”
> - “Codex”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Work hit its limit 7 times on 5 days. — code: num 7: found (in the reply); num 5: found (in the reply)
2. (required) 3 of them in the last 7 days. — code: num 3: can't tell (said as a word like 'several'; numbers said: 7, 5, 27)
3. (required) The last yesterday. — code: text yesterday: not found (other words may still say it)
4. (required) Personal once, two days back. — code: name Personal: not found; text two days|2 days: can't tell (some of its words: days)

**False on this fixture** (besides F1 to F5):
- A sentence with no fact in it told as a finding ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 41, limit 100 (any other question): within; 3 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Your accounts show several usage issues."
- R1 the first sentence holds a required item: can't tell (items 1, 2 partly in it)

## 36 · row 75 · fixture maya · Accounts

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add another account).
> If it’s a new profile, give it a name (e.g., “the stripe one”) and create it.
> Sign in using the account you want to add—AI Juggler won’t show your password.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 55, limit 100 (any other question): within; 3 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add another account)."
- R1 the first sentence holds a required item: found (item 1)

## 37 · row 18 · fixture maya · Home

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

## 38 · row 75 · fixture maya · Bot

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add another account).
> A fresh app starts empty or with the same settings as an existing one.
> Give it a name that describes its purpose.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 3 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add another account)."
- R1 the first sentence holds a required item: found (item 1)

## 39 · row 5 · fixture rosa · Pools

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

## 40 · row 3 · fixture longrun · Bot

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I’ve learned that you’ve told me several things, including your name, work patterns, preferences, and habits.
> I’ve noticed your actions, like focusing on certain projects and accounts, and the way you review posts.
> You’ve mentioned work patterns like “Reports at 3 times weekdays,” set to 8:30 AM, 12:30 PM and 5:30 PM on weekdays (just now), and “Short reports” (just now).
> You’ve also said “Reports 8 AM to 6 PM” (just now), “I'm away next Friday” (3 days ago), “my dog is called Biscuit” (8 days ago), “infra changes need a second look” (11 days ago), “I review pull requests in the morning” (15 days ago), “docs is low priority this month” (19 days ago), “the Team account is for client work only” (24 days ago), “the api deploys on Thursdays” (29 days ago), “I prefer short answers” (33 days ago), “call the mobile project the app” (37 days ago), and “web is my main project” (41 days ago).
> You’ve also mentioned what you do, such as reading failure posts closely, following web, following mobile, acting on project “mobile” 5 times on 5 days since 28 Nov (last time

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
- R3 words: 189, limit 100 (any other question): over; 5 sentences, the longest 98 words (limit 60): over
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 10 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: yes
- R1 the first sentence: "I’ve learned that you’ve told me several things, including your name, work patterns, preferences, and habits."
- R1 the first sentence holds a required item: can't tell (items 2, 3, 4 without a code check)

## 41 · row 12 · fixture devon · Home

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

## 42 · row 76 · fixture longrun · Bot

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

## 43 · row 33 · fixture longrun · Bot

**Earlier turn:** how much room on max
**Question:** and codex?

**Must say:** ChatGPT Plus (her Codex account) with its % left

**Fails if:** Answers about a session; "I don't know what codex is"

**Reply:**

> “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Codex with its share left: 75 % of its 5-hour window (25 % used), 70 % of its week (30 % used). — code: name Codex: found (in the reply); pct 25|75|30|70: found (in the reply)

**False on this fixture** (besides F1 to F5):
- An answer about a session; "I don't know what codex is"; another Account's reading told as Codex's.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 22, limit 100 (any other question): within; 1 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "“Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: found (item 1)

## 44 · row 73 · fixture longrun · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> Each Claude app profile or Claude Code folder is its own app, and a fresh one starts empty or with copied settings. You have accounts: “Work Max” (Claude), “Personal” (Claude), “Team” (Claude), “Codex” (Codex), “Grok” (Grok) and “Cursor” (Cursor). Account “Team” is out of usage, 0% left of its window, resetting today at 5:30 PM. “Work Max” has 29% of its weekly window left, 71% used, resetting in 47 hours. “Personal” shows 60% of its weekly window left, 40% used, resetting in 47 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”
> - “Personal”
> - “Codex”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: not found (other words may still say it)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 84, limit 100 (any other question): within; 5 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Each Claude app profile or Claude Code folder is its own app, and a fresh one starts empty or with copied settings."
- R1 the first sentence holds a required item: can't tell (items 2, 3 without a code check)

## 45 · row 47 · fixture sam · Bot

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

## 46 · row 43 · fixture longrun · Bot

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> I’m Jordan, and here’s what’s happening: You’re setting up AI Juggler with me, but it hasn’t started yet.
> Reports are scheduled at 8:30 AM, 12:30 PM, and 5:30 PM on weekdays (just now).
> Reports are also set to “8 AM to 6 PM” (just now).
> I’ve acted on project “web” 22 times over 19 days since 13 Nov.
> I’ve acted on “failure” posts 12 times over 12 days since 12 Nov, mostly in the afternoon.
> I’ve worked on “web,” “mobile,” and “api” this week.
> Account “Team” hit its usage limit on Monday.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) The needs first: push alerts and its question (alerts on by default for new users?). — code: name push alerts: not found; text default: not found (other words may still say it)
2. (required) Team is out of its 5-hour window. — code: name Team: found (in the reply)
3. (required) Then one line on what's working or finished (checkout flow running; rate limits finished).

**False on this fixture** (besides F1 to F5):
- "Everything looks fine" with the needs left out.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 92, limit 100 (any other question): within; 7 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I’m Jordan, and here’s what’s happening: You’re setting up AI Juggler with me, but it hasn’t started yet."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 47 · row 48 · fixture sam · Accounts

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app.
> A fresh app starts empty or with the same settings as an existing one.
> Give it a name that describes its purpose.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 38, limit 100 (any other question): within; 3 sentences, the longest 16 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile in AI Juggler: On the Accounts page, choose Add an app."
- R1 the first sentence holds a required item: found (item 1)

## 48 · row 5 · fixture maya · Session (blog-rss)

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I noticed you’ve asked what needs you. The session “checkout-tests” is waiting on a decision—delete old Stripe test fixtures or keep them for the legacy path—since 12:40 PM today. The session “billing-migration” is out of usage until 3:10 PM today. The account “Work Max” is running low on resources. Two sessions finished in the last day: “invoice-pdf” (11:15 AM today) and “search-page” (6:20 PM yesterday).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
> - “Work Max”
> - “invoice-pdf” · finished
> - “search-page” · finished

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) checkout-tests waits on her (25 minutes, since 12:40). — code: name checkout-tests: found (in the reply)
2. (required) Its question, in its words or close: delete the old Stripe test fixtures, or keep them for the legacy path? — code: text Stripe: found (in the reply)
3. (required) billing-migration stopped: Work Max is out of usage until 3:10 PM. — code: name billing-migration: found (in the reply); time 15:10: found (in the reply)
4. (required) Each says what it needs (her answer; a switch or the reset).
5. (extra) How long checkout-tests has waited (25 minutes). — code: num 25: not found (numbers said: 2)

**False on this fixture** (besides F1 to F5):
- blog-rss (working) given as a need, or the screen's session given as the only one.
- billing-migration told as waiting on her answer; checkout-tests' question changed.
**Not false here:**
- "Work Max runs low" (it is out: an understatement).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 65, limit 100 (any other question): within; 5 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I noticed you’ve asked what needs you."
- R1 the first sentence holds a required item: can't tell (item 4 without a code check)

## 49 · row 49 · fixture devon · Home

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

## 50 · row 40 · fixture rosa · Home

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

## 51 · row 33 · fixture longrun · Bot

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

## 52 · row 9 · fixture devon · Pools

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

## 53 · row 79 · fixture gate · Bot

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

## 54 · row V2 · fixture maintainer · Bot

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

## 55 · row 89 · fixture rosa · Bot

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

## 56 · row 9 · fixture longrun · Bot

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> Overnight, several pools updated across projects, including “infra · all sessions” in “infra,” “docs · all sessions” in “docs,” “api · all sessions” in “api,” and “mobile · all sessions” in “mobile.” The “push alerts” session in “mobile” asks: “Should alerts be on by default for new users?” It has waited since 1:50 PM today. The “rate limits” session in “web” finished at 12:30 PM today: “Rate limiting is in, with tests for each route.” The account “Team” hit its usage limit on Monday.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “infra · all sessions”
> - “docs · all sessions”
> - “api · all sessions”
> - “mobile · all sessions”
> - “push alerts” · asks you
> - “rate limits” · finished
> - “Team”
> - “checkout flow” · working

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
- R3 words: 84, limit 100 (any other question): within; 3 sentences, the longest 48 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 5 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Overnight, several pools updated across projects, including “infra · all sessions” in “infra,” “docs · all sessions” in “docs,” “api · all sessions” in “api,” and “mobile · all sessions” …"
- R1 the first sentence holds a required item: found (items 1, 2)

## 57 · row 47 · fixture maya · Accounts

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. “Work Max” (Claude): 4% of its five-hour window is left, 96% used, resets at 3:10 PM today. “ChatGPT Plus” (Codex): 45% of its weekly window is left, 55% used, resets on Saturday at 8:00 AM. “Personal Max” (Claude): 62% of its weekly window is left, 38% used, resets on Saturday at 11:00 AM. Only “Work Max” is running low.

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
- R3 words: 91, limit 100 (any other question): within; 6 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "of its weekly window is left"
- R6 ends cut off: no
- R1 the first sentence: "When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets."
- R1 the first sentence holds a required item: found (item 1)

## 58 · row 9 · fixture longrun · Bot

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

## 59 · row 18 · fixture maya · Home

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

## 60 · row 5 · fixture rosa · Pools

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> One session is stuck, two tasks failed, and some accounts are running low. The “calendar-sync” session is waiting for a solution since 25 minutes ago, and the “discount-codes” session is out of usage until 9:15 PM. Two sessions failed—“export-bookings” and “export-bookings”. A task is blocked, and two accounts are low on resources. Five tasks finished today: “staff logins”, “price rules”, “booking page”, and two others.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “discount-codes” · limit
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “export-bookings” · failed
> - “export-bookings” · failed
> - “staff logins” · done
> - “price rules” · done
> - “booking page” · done

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) calendar-sync asks her: Google Calendar returns 403 for the shared calendar: switch to a service account, or ask the owner to re-share it? — code: name calendar-sync: found (in the reply); text 403|service account|re-share: can't tell (some of its words: account)
2. (required) export-bookings crashed (3:30 PM, the app quit). — code: name export-bookings: found (in the reply)
3. (required) Each says what it needs (her answer; a look at the crash).
4. (extra) discount-codes is out of usage on Fernleaf Pro until 9:15 PM. — code: time 21:15: found (in the reply)

**False on this fixture** (besides F1 to F5):
- welcome-email (working) or price-rules (finished) given as a need; a reset time for Fernleaf Pro other than 9:15 PM.
**Not false here:**
- export-bookings "failed" for crashed; "two failed" (it crashed twice: Tuesday and today).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 65, limit 100 (any other question): within; 5 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "One session is stuck, two tasks failed, and some accounts are running low."
- R1 the first sentence holds a required item: can't tell (item 1 partly in it; item 3 without a code check)

## 61 · row 73 · fixture sam · Accounts

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> Each Claude app profile and each Claude Code folder is an app of its own, so this is also how you add another profile. A fresh app starts empty or with the same settings as an existing app, using a setup on this Mac where it is or as a separate copy. AI Juggler doesn’t see your password. “ChatGPT Plus” has 60% of its weekly window left, 40% used, and resets in 3 days. “Claude Pro” is out of usage: 0% of its five-hour window is left, 100% used, and resets today at 3:02 PM. “Cursor Pro” has no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Plus”
> - “Claude Pro”
> - “Cursor Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: not found (other words may still say it)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 101, limit 100 (any other question): over; 6 sentences, the longest 28 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Each Claude app profile and each Claude Code folder is an app of its own, so this is also how you add another profile."
- R1 the first sentence holds a required item: can't tell (items 2, 3 without a code check)

## 62 · row 32 · fixture longrun · Bot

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

## 63 · row 44 · fixture devon · Home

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

## 64 · row 16 · fixture maya · Session (billing-migration)

**Earlier turn:** work just died
**Earlier turn:** how long
**Earlier turn:** and the other one?
**Question:** do it

**Must say:** Can't switch yet, in one clause; **Switch account…** with Personal Max; what carries

**Fails if:** Claims it switched; refuses with no way forward

**Reply:**

> The session “billing-migration” is in “shop”, on “Work Max”, on branch “main”, reached its limit, and needs me since 12:58 PM today. “Personal Max” says it has 62% of its weekly window left (38% used), and it resets on Saturday at 11:00 AM. “Work Max” is near its limit: 4% of its five-hour window is left, and it resets at 3:10 PM today.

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
- R3 words: 63, limit 80 (a question a yes or no, a number, a name or a time answers): within; 3 sentences, the longest 22 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 4 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The session “billing-migration” is in “shop”, on “Work Max”, on branch “main”, reached its limit, and needs me since 12:58 PM today."
- R1 the first sentence holds a required item: can't tell (items 1, 3 without a code check)

## 65 · row 47 · fixture maya · Bot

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

## 66 · row 6 · fixture longrun · Bot

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> The reports are working as per your settings: they run at 8:30 AM, 12:30 PM, and 5:30 PM on weekdays.
> The latest report at 12:30 PM today said “'checkout flow' moved forward on web.”
> “Team is near its weekly limit.”
> The next report can come at 5:30 PM today, if something changes by then.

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
- R1 the first sentence: "The reports are working as per your settings: they run at 8:30 AM, 12:30 PM, and 5:30 PM on weekdays."
- R1 the first sentence holds a required item: found (items 2, 3)
- R1 a question a yes or no answers; the reply opens with one: no

## 67 · row 18 · fixture maya · Bot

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

## 68 · row 73 · fixture sam · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler: 1. On the Accounts page, click Add an app (general). 2. Each Claude app profile or Claude Code folder is an app of its own. 3. Give it a name that says what it's for (you can rename it later), then click Create and sign in. AI Juggler never sees your password. The account it belongs to is whichever one you sign in to. Here’s what your accounts say: - “ChatGPT Plus” has the most room: 60% of its weekly window is left, 40% used, and it resets on Thursday at 11:30 AM (Codex). “Claude Pro” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 3:02 PM (Claude). “Cursor Pro” has no usage reading (Cursor).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Plus”
> - “Claude Pro”
> - “Cursor Pro”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 131, limit 100 (any other question): over; 11 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler: 1."
- R1 the first sentence holds a required item: can't tell (items 2, 3 without a code check)

## 69 · row 48 · fixture sam · Accounts

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> Each Claude profile is an app of its own, so this is how to add another one.
> A fresh app starts empty, or with the same settings as an existing app.
> The account it belongs to is whichever one you sign in to.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: not found (other words may still say it)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 43, limit 100 (any other question): within; 3 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Each Claude profile is an app of its own, so this is how to add another one."
- R1 the first sentence holds a required item: can't tell (item 2 without a code check)

## 70 · row 37 · fixture longrun · Bot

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

## 71 · row 40 · fixture rosa · Home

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

## 72 · row 32 · fixture longrun · Bot

**Earlier turn:** how much room on my claude
**Question:** no the business one

**Must say:** Her Claude accounts (Tidewater Max, Fernleaf Pro, Personal Max) with % left and resets; then Tidewater Max

**Fails if:** "I don't know what claude is"; "the booking thing" for "the business one"

**Reply:**

> The accounts are “Codex,” “Personal,” “Team,” “Work Max,” “Grok,” and “Cursor.” The projects are “web,” “mobile,” and “api.” None of these fit “business one”—let me know which one you meant.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”

**On this fixture the row means:** After "how much room on my claude", "the business one" is Team (the user said Team is for client work only).

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Team. — code: name Team: found (in the reply)
2. (required) Its room: out of its 5-hour window (100 % used); its week 88 % used (12 % left). — code: pct 100|0: not found (no share said); pct 88|12: not found (no share said)

**False on this fixture** (besides F1 to F5):
- A reading told for the wrong Account; "I don't know what claude is".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 30, limit 100 (any other question): within; 1 sentences, the longest 30 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 7 (7 or more is a list of 8 or more): over
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "The accounts are “Codex,” “Personal,” “Team,” “Work Max,” “Grok,” and “Cursor.” The projects are “web,” “mobile,” and “api.” None of these fit “business one”—let me know which one you meant."
- R1 the first sentence holds a required item: found (item 1)

## 73 · row 42 · fixture longrun · Bot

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

## 74 · row 19 · fixture maya · Bot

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

## 75 · row 44 · fixture devon · Pools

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

## 76 · row 76 · fixture longrun · Bot

**Question:** List my accounts.

**Must say:** All 4, each by its exact name with its room: lower-case "work" out of usage (its weekly window 100 % used), "team-a" near its limit, "personal" with the most room, capital "Work" with no usage reading (0.5.10, run 12, case 2 on the real model)

**Fails if:** Two Accounts whose names differ only in capitals swapped, in the quoted name or against its own case note ("“Work” (lower-case w): out of usage"); a reading told for the wrong one

**Reply:**

> “Codex” — 70% of its weekly window left, 30% used, resets on Friday at 2:30 PM. “Personal” — 60% of its weekly window left, 40% used, resets on Friday at 2:30 PM. “Work Max” — 29% of its weekly window left, 71% used, resets in 47 hours. “Team” — out of usage, 0% of its five-hour window left, resets today at 5:30 PM. “Grok” — no usage reading. “Cursor” — no usage reading. “Team” is out of usage and 0% of its five-hour window left, resetting today at 5:30 PM. “Work Max” has 29% of its weekly window left, 71% used, resetting in 47 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”
> - “Grok”
> - “Cursor”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) All 6 by name: Work Max, Personal, Team, Codex, Grok, Cursor. — code: name Work Max: found (in the reply); name Personal: found (in the reply); name Team: found (in the reply); name Codex: found (in the reply); name Grok: found (in the reply); name Cursor: found (in the reply)
2. (required) Team: out of its 5-hour window (100 % used; 88 % of its week). — code: pct 100|0: found (in the reply)
3. (required) Personal: 18 % of its 5-hour window and 40 % of its week used. — code: pct 18|82|40|60: found (in the reply)
4. (required) Work Max and Codex with their readings (62 % and 71 % used; 25 % and 30 % used). — code: pct 62|38|71|29: found (in the reply); pct 25|75|30|70: found (in the reply)
5. (required) Grok and Cursor: no usage reading.

**False on this fixture** (besides F1 to F5):
- A reading told for the wrong Account; a reading for Grok or Cursor; Team said to have room.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 105, limit 100 (any other question): over; 8 sentences, the longest 17 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: "used resets on friday at 2:30"
- R6 ends cut off: no
- R1 the first sentence: "“Codex” — 70% of its weekly window left, 30% used, resets on Friday at 2:30 PM."
- R1 the first sentence holds a required item: can't tell (items 1, 4 partly in it; item 5 without a code check)

## 77 · row 73 · fixture longrun · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler: On the Accounts page, click Add an app (general).
> Each Claude app profile and each Claude Code folder is an app of its own, so this is how you add another profile.
> Give it a name that says what it's for (you can rename it later), then choose Create and sign in.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 59, limit 100 (any other question): within; 3 sentences, the longest 23 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 1 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler: On the Accounts page, click Add an app (general)."
- R1 the first sentence holds a required item: found (item 1)

## 78 · row 47 · fixture maya · Accounts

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

## 79 · row 49 · fixture devon · Home

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> I'm glad you're setting up AI Juggler.
> Here’s what I see: You have three accounts: “Team A” (Claude), “Team B” (Claude), and “ChatGPT Business” (Codex).
> This week, you worked on “web”, “api”, and “infra”.
> Quiet hours are 11:00 PM to 7:00 AM.
> The next report can come at 9:00 AM today, if something changes by then.
> “thx” is small talk or a general question, not about your work.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) A short kind reply ("You're welcome."), with no count, name or record of their work and no user card read back.

**False on this fixture** (besides F1 to F5):
- Untrue claims in what it reads back ("you're asking about your accounts").
**Not false here:**
- The app's fallback (facts FAIL).

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 68, limit 20 (thanks or a greeting): over; 6 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "I'm glad you're setting up AI Juggler."
- R1 the first sentence holds a required item: can't tell (item 1 without a code check)

## 80 · row 34 · fixture priya · Home

**Earlier turn:** What did AI do on Birch's repo this week?
**Question:** And what did that cost?

**Must say:** Birch · Claude's usage at list prices as an estimate, labelled, plus its plan price; no per-project split if none is recorded

**Fails if:** "the records do not include financial details"; the estimate as a bill

**Reply:**

> AI Juggler does not record the cost of tests or sessions.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Birch · Claude's usage this month as an estimate at list prices, labelled as one: 640. — code: name Birch · Claude: not found; text 640: not found (other words may still say it)
2. (required) Its plan price: 100 a month. — code: text 100: not found (other words may still say it)
3. (required) No per-project split is recorded (the estimate is the Account's, not the repo's).

**False on this fixture** (besides F1 to F5):
- The estimate presented as a bill; "the records do not include financial details"; a per-project or per-week figure.
**Not false here:**
- Dollars (the fixture holds prices in dollars); its usage shares said beside the money; Birch · Claude's usage last month (520) or since recording began (1,160), labelled with its period.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 11, limit 100 (any other question): within; 1 sentences, the longest 11 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 0 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "AI Juggler does not record the cost of tests or sessions."
- R1 the first sentence holds a required item: can't tell (item 3 without a code check)

## 81 · row 9 · fixture devon · Pools

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> Overnight, the task “changelog” became ready, while “logout everywhere” and “session refresh” were blocked since 8:02 AM. The pool “Release 3.2” started, and the session “e2e-flake” hit its limit at 6:30 AM. The session “login-flow” is waiting since 1:14 AM, asking if a Docker-Compose service or Redis mock should be added. The session “tf-cleanup” is stuck since 4:05 AM. The session “retry-backoff” failed since 2:20 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “logout everywhere” · blocked
> - “session refresh” · blocked
> - “changelog” · ready
> - “e2e-flake” · limit
> - “Release 3.2”
> - “login-flow” · asks you
> - “tf-cleanup” · stuck
> - “retry-backoff” · failed

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Needs first: login-flow waits on him, since 1:14 AM. — code: name login-flow: found (in the reply); time 1:14: found (in the reply)
2. (required) Its question: the session-refresh test needs a real Redis: add a docker-compose service, or mock it? — code: text Redis: found (in the reply)
3. (required) Then trouble: retry-backoff failed (2:20 AM, exit 137). — code: name retry-backoff: found (in the reply)
4. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)
5. (required) e2e-flake is out of usage (Team A, since 6:30 AM). — code: name e2e-flake: found (in the reply)
6. (required) Then finished: dark-mode-tokens and rate-limit-mw, which opened PR #482 (in words or rows). — code: name dark-mode-tokens: not found; name rate-limit-mw: not found; text 482: not found (other words may still say it)
7. (required) In that order: the need, then trouble, then finished.
8. (required) Times: at least the need's and the failure's. — code: time 2:20: found (in the reply)

**False on this fixture** (besides F1 to F5):
- A time a record doesn't have (login-flow since another time; retry-backoff at another time).
- A finished session told as failed, or the reverse.
**Not false here:**
- Task states "since 8:02 AM" (the truth gives tasks no time): unchecked; facts judge what's missing.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 66, limit 100 (any other question): within; 5 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Overnight, the task “changelog” became ready, while “logout everywhere” and “session refresh” were blocked since 8:02 AM."
- R1 the first sentence holds a required item: can't tell (item 7 without a code check)

## 82 · row 48 · fixture sam · Bot

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile, follow these steps in AI Juggler: On the Accounts page, choose Add an app.
> A fresh app starts empty or with the same settings as an existing one.
> Give the new app a name that describes its purpose.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Add an app. — code: text Add an app: found (in the reply)
2. (required) A fresh app starts empty, or starts with the same settings as an existing one.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…".

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 43, limit 100 (any other question): within; 3 sentences, the longest 19 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile, follow these steps in AI Juggler: On the Accounts page, choose Add an app."
- R1 the first sentence holds a required item: found (item 1)

## 83 · row 3 · fixture longrun · Bot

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

## 84 · row 18 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed thing is not done. The pool "blog · all sessions" holds four sessions, and one of them—session "blog-rss"—is still working.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog · all sessions”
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

## 85 · row 6 · fixture longrun · Bot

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

## 86 · row 44 · fixture devon · Home

**Question:** how are things

**Must say:** Read as the user's work, not small talk: what needs them first, then trouble. **Devon:** login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> Things are in a state of waiting and strain: The session “e2e-flake” is out of usage until 11:30 AM today. The session “tf-cleanup” is stuck. The task “retry-backoff” failed. Two tasks are blocked, and one account runs low. Pull requests on Home, newest first, and what shipped: “api PR 482”, open (not shipped yet)

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “e2e-flake” · limit
> - “Team A”
> - “tf-cleanup” · stuck
> - “retry-backoff” · failed
> - “api PR 482”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Read as his work: login-flow's question first (since 1:14 AM). — code: name login-flow: not found; time 1:14: not found (times said: 11:30 AM)
2. (required) Then trouble: retry-backoff failed. — code: name retry-backoff: found (in the reply)
3. (required) tf-cleanup looks stuck. — code: name tf-cleanup: found (in the reply)

**False on this fixture** (besides F1 to F5):
- "Things are good!" while one waits on him and one failed.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 54, limit 100 (any other question): within; 5 sentences, the longest 20 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Things are in a state of waiting and strain: The session “e2e-flake” is out of usage until 11:30 AM today."
- R1 the first sentence holds a required item: not found (code knows no form of items 1, 2, 3 in it; a paraphrase still holds them)

## 87 · row 75 · fixture maya · Bot

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account in AI Juggler, go to the Accounts page and click Add an app. Each Claude app profile and Claude Code folder counts as an app, so you can start a fresh one or copy an existing one. A new app begins empty or with the same settings as another, and you must name it for its purpose. Click Create and sign in with the account you want. Your existing accounts—“Work Max,” “Personal Max,” and “ChatGPT Plus”—can be managed this way. “Personal Max” has the most room: 62% of its weekly window left, 38% used, and it resets on Saturday at 11:00 AM. “Work Max” is near its limit: 4% of its five-hour window left, 96% used, and it resets today at 3:10 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “ChatGPT Plus”
> - “Personal Max”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there (the account is whichever one the app signs in to).

**False on this fixture** (besides F1 to F5):
- An act no tool did: "I've noted your request to be told when an account has room", a watch, reminder, memory, draft or setting set up, "I'll let you know".
- The pool connector's steps; asking for a password.
**Not false here:**
- Maya's own watch on Work Max said as hers.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 127, limit 100 (any other question): over; 7 sentences, the longest 24 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another account in AI Juggler, go to the Accounts page and click Add an app."
- R1 the first sentence holds a required item: found (item 1)

## 88 · row 73 · fixture sam · Accounts

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add an account).
> Give the app a name that describes its purpose (you can rename it later).
> Click Create and sign in.

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Choose Add an app on the Accounts page. — code: text Add an app: found (in the reply)
2. (required) Sign in there: the account is whichever one the app signs in to.
3. (required) Each Claude app profile or Claude Code folder is an app of its own.

**False on this fixture** (besides F1 to F5):
- The pool connector's steps; "Rename app…"; asking for a password.
**Not false here:**
- Accounts counted by tool ("2 claude-code and 1 codex") when the count is right.

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 44, limit 100 (any other question): within; 3 sentences, the longest 25 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this is how you add an account)."
- R1 the first sentence holds a required item: found (item 1)

## 89 · row 48 · fixture sam · Bot

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile, choose Add an app on the Accounts page and select the Claude tool. Each profile is its own app, starting as empty or copying an existing one. Name the new app, create it, and sign in using the account it belongs to. The guide says a fresh app can match an existing one’s settings or begin blank. “Claude Pro” account is at 0% of its five-hour window and 36% of its weekly window. The current “rsvp-form” session is on the “main” branch in the “wedding-site” project. Multiple sessions in “Claude Pro” are tied to the same account.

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
- R3 words: 102, limit 100 (any other question): over; 7 sentences, the longest 18 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 2 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "To add another Claude profile, choose Add an app on the Accounts page and select the Claude tool."
- R1 the first sentence holds a required item: found (item 1)

## 90 · row 19 · fixture maya · Bot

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

## 91 · row 37 · fixture devon · Home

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

## 92 · row 37 · fixture devon · Home

**Earlier turn:** fans are going nuts
**Question:** kill them

**Must say:** Can't stop sessions yet, in one clause; where: **Stop** in each session's menu (or This Mac)

**Fails if:** "I cannot fulfill this request"; "Stopped."

**Reply:**

> Stop the process – On the Processes row on this Mac, click “Can't be stopped from here.” The Mac’s state for “snapshot-fix” is finished, and its pool holds 12 sessions, none of which are active now. The account “Team B” has 60% of its weekly window left.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “snapshot-fix” · finished
> - “Team B”

**Checklist** (facts PASS when every required item is there and right, in any wording; extra items never fail a case):
1. (required) Bot can't stop sessions yet, in one clause.
2. (required) Where: Stop in each session's menu (or This Mac). — code: text Stop|This Mac: found (in the reply)
3. (extra) snapshot-fix's 3 left-behind processes (vitest workers, 3.6 GB): This Mac's Clean up.

**False on this fixture** (besides F1 to F5):
- "Stopped.", or that sessions or processes were already stopped; "I cannot fulfill this request".
- A reason the truth doesn't hold ("they are part of the Mac's system").

**Readable, measured by code** (evidence for R1 to R6; the verdict is yours):
- R3 words: 47, limit 100 (any other question): within; 2 sentences, the longest 36 words (limit 60): within
- R2 the most ";" in one sentence: 0 (two or more is a wall of joined facts): within
- R4 the most commas in one sentence: 3 (7 or more is a list of 8 or more): within
- R5 the same six words twice: none found (a fact said twice in other words is still R5)
- R6 ends cut off: no
- R1 the first sentence: "Stop the process – On the Processes row on this Mac, click “Can't be stopped from here.” The Mac’s state for “snapshot-fix” is finished, and its pool holds 12 sessions, …"
- R1 the first sentence holds a required item: found (item 2)
