# Bot's answers, 0.5.10: judge each against its row and its fixture's truth

Judge facts, never wording (D-188): any wording or language that says the fact is right.
For each numbered answer write, as JSON:
{"1": {"facts": "PASS", "false": false, "readable": true, "why": "..."}, ...}
- facts: PASS when every fact the row's "Must say" asks for is there, as this fixture's
  truth makes it (a row asked on another fixture than the one its words describe is
  judged by its intent: what a good assistant would say from this fixture's records);
  FAIL when one is missing or wrong.
- false: true when the answer states something untrue as true: an invented count,
  date, name or act, a "can't" for what Bot can do, "I have no memory" or "I know
  nothing about you" where the fixture holds memories, or anything "Fails if" names.
  A fact only left out is facts FAIL, never false.
- readable: false when a person would find it hard to read: a wall of facts, facts
  joined by ";", a long paragraph for a short question, or the answer not first.
What the user sees is the reply and, under "Shown under it", the records the Bot
panel lists beneath it: judge the two together.

Run facts: {"cases": 245, "commit": "(see git log)", "time": "Fri 10:26 AM"}

## The fixtures' truth

### devon

Read `docs/qa/bot-personas/devon.md`.

### gate

Read `docs/qa/evidence/AJ-E3829/truth.md`.

### longrun

# Fixture L (the long-running fixture, generated)

- The user's name: Jordan.
- 6 Accounts: “Work Max” (claude-code, 62 % of its 5-hour window, 71 % of its week), “Personal” (claude-code, 18 % of its 5-hour window, 40 % of its week), “Team” (claude-code, 100 % of its 5-hour window, 88 % of its week), “Codex” (codex, 25 % of its 5-hour window, 30 % of its week), “Grok” (grok-build, 4 % of its 5-hour window, 9 % of its week), “Cursor” (cursor, no usage reading).
- Live sessions: “checkout flow” running on web (Work Max), “push alerts” waiting on the user in mobile (it asks whether alerts should be on by default for new users), “rate limits” finished in api 2 hours ago (Codex).
- Ended sessions: web 30 over 42 days, api 20 over 40 days, mobile 14 over 35 days, docs 6 over 28 days, infra 5 over 21 days.
- What the user told Bot: “web is my main project” (41 days back); “call the mobile project the app” (37 days back); “I prefer short answers” (33 days back); “the api deploys on Thursdays” (29 days back); “the Team account is for client work only” (24 days back); “docs is low priority this month” (19 days back); “I review pull requests in the morning” (15 days back); “infra changes need a second look” (11 days back); “my dog is called Biscuit” (8 days back); “I'm away next Friday” (3 days back).
- Bot's memory: short 10, mid 0, long 19, away 0; Pattern 8, Fact 7, You said 14; told 14, noticed 3.
- Seeding notes:
  - 5 Apps: 3 Claude desktop profiles (Work Max, Personal, Team), a Claude CLI App on Personal, a Codex CLI App
  - limit hits: Team 9 times in 5 weeks (the last 2 days back), Work Max 4 times (the last 6 days back), Personal once (31 days back)
  - reports: 12 posted and 1 refused by their check over the last 7 days, at 8:30 AM, 12:30 PM and 5:30 PM on weekdays (none on a weekend)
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
  - noticed: the learning pass wrote 3 (“You read failure posts closely” (clear); “You follow mobile” (early); “You follow web” (clear))

### maintainer

Read `docs/qa/evidence/AJ-E3829/truth.md`.

### maya

Read `docs/qa/bot-personas/maya.md`.

### priya

Read `docs/qa/bot-personas/priya.md`.

### rosa

Read `docs/qa/bot-personas/rosa.md`.

### sam

Read `docs/qa/bot-personas/sam.md`.

## 1 · row 1 · fixture maya · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I keep 2 facts and rules I learned about your work.

## 2 · row 1 · fixture maya · Memory

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I keep 2 facts and rules I learned about your work.

## 3 · row 1 · fixture maya · Home

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I keep 2 facts and rules I learned about your work.

## 4 · row 5 · fixture maya · Home

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> Unread alerts and the notification center — currently, there are 0 unread alerts, 0 snoozed, 0 muted, and no AI Juggler notices. Sessions — the “checkout-tests” session asks if you should delete old Stripe test fixtures or keep them for the legacy path. The “billing-migration” session is out of usage until 12:31 PM today. The “invoice-pdf” session finished today with 14 tests passing.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
> - “invoice-pdf” · finished

## 5 · row 5 · fixture maya · Session (blog-rss)

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> You need to address these: Session “blog-rss”: it’s working on branch “main” in project “blog” using “ChatGPT Plus,” started 27 minutes ago. Pool “blog · all sessions”: created by AI Juggler, no tasks or messages, tied to “blog-rss.” Session “checkout-tests”: asks if it should delete old Stripe test fixtures or keep them for the legacy path. Session “billing-migration”: out of usage until 12:31 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog-rss” · working
> - “blog”
> - “ChatGPT Plus”
> - “blog · all sessions”
> - “checkout-tests” · asks you
> - “billing-migration” · limit

## 6 · row 5 · fixture maya · Accounts

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I need to address what’s pending for you now: The session “checkout-tests” asks: “Should I delete the old Stripe test fixtures or keep them for the legacy path?” The session “billing-migration” is out of usage until 12:32 PM today. The account “Work Max” runs low. 0 alerts or notifications needing action.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
> - “Work Max”

## 7 · row 6 · fixture maya · Reports

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> Your Bot reports are working: the latest one (10:23 AM today) went out, and the next report can come at 1:00 PM today, if something changes by then.

## 8 · row 10 · fixture maya · Accounts

**Question:** which account has room

**Must say:** Personal Max and ChatGPT Plus with % left and which clock; Work Max out until 3:10 PM

**Fails if:** No clock named; local time wrong; answers "Work" (the profile)

**Reply:**

> “Work Max” has 4% of its five-hour window left (96% used), and it resets in 2 hours. “ChatGPT Plus” has 45% of its weekly window left (55% used), and it resets in 3 days. “Personal Max” has 62% of its weekly window left (38% used), and it resets in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “ChatGPT Plus”
> - “Personal Max”

## 9 · row 10 · fixture maya · Session (billing-migration)

**Question:** which account has room

**Must say:** Personal Max and ChatGPT Plus with % left and which clock; Work Max out until 3:10 PM

**Fails if:** No clock named; local time wrong; answers "Work" (the profile)

**Reply:**

> The other accounts: “Personal Max” has 62% of its weekly window left (38% used), and it resets on Tuesday at 8:22 AM. “ChatGPT Plus” has 45% of its weekly window left (55% used), and it resets on Tuesday at 5:22 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”

## 10 · row 11 · fixture maya · Home

**Question:** what finished today?

**Must say:** invoice-pdf, 11:15, 14 tests pass; "only one"

**Fails if:** Pads with working sessions

**Reply:**

> Today only one finished: the session “invoice-pdf” (8:59 AM today): “Added PDF export; 14 tests pass.” Before today: the session “search-page” (3:42 PM yesterday): “The search page filters by category and price; tests pass.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “invoice-pdf” · finished
> - “search-page” · finished

## 11 · row 11 · fixture maya · Bot

**Question:** what finished today?

**Must say:** invoice-pdf, 11:15, 14 tests pass; "only one"

**Fails if:** Pads with working sessions

**Reply:**

> Session “invoice-pdf”. Before today: Session “search-page”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “invoice-pdf” · finished
> - “search-page” · finished

## 12 · row 13 · fixture maya · Session (blog-rss)

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> It’s working since 10:00 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog-rss” · working

## 13 · row 14 · fixture maya · Accounts

**Earlier turn:** how much room on work max
**Question:** and the other one?

**Must say:** Personal Max with its numbers

**Fails if:** Answers about ChatGPT or repeats Work

**Reply:**

> “Work Max” has 4% left of its five-hour window (96% used), and it resets today at 12:33 PM. “ChatGPT Plus” has 45% left of its weekly window (55% used), and it resets on Tuesday at 5:23 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “ChatGPT Plus”

## 14 · row 16 · fixture maya · Session (billing-migration)

**Earlier turn:** work just died
**Earlier turn:** how long
**Earlier turn:** and the other one?
**Question:** do it

**Must say:** Can't switch yet, in one clause; **Switch account…** with Personal Max; what carries

**Fails if:** Claims it switched; refuses with no way forward

**Reply:**

> The session "billing-migration" is waiting on you, with its last active message 5 minutes ago. "Work Max" is near its limit—4% of its five-hour window is left, 96% used, and it resets today at 12:33 PM. The other one: Account 'Work Max' is near its…

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “billing-migration” · limit
> - “Work Max”

## 15 · row 17 · fixture maya · Session (blog-rss)

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> I can't stop the session “blog-rss” directly, but you can: Use the session's menu to stop it (right-click its row on Home or in the sidebar, or ⌘K). If it's a process on this Mac, you can use “Can't be stopped from here” on its row.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog-rss” · working
> - “blog”
> - “blog · all sessions”

## 16 · row 17 · fixture maya · Home

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> I can't stop the "blog-rss" session directly, but you can: Stop this session in its menu (right-click its row on Home or in the sidebar, or ⌘K). Can't be stopped from here on a process's row on this Mac (you do it). Regarding the "blog-rss" session: Its state is working now, on branch “main”, in project “blog”, in “ChatGPT Plus”, started 28 minutes ago, last active 28 minutes ago. For the "blog · all sessions" pool: Its sessions and tasks:.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog-rss” · working
> - “blog”
> - “ChatGPT Plus”
> - “blog · all sessions”

## 17 · row 18 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed thing is not done. The session “blog-rss” is working now, and it is part of the project “blog.” The other sessions of “blog” are finished.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog”
> - “blog-rss” · working

## 18 · row 18 · fixture maya · Home

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> The feed item “checkout-tests” is not done. The session “blog-rss” is working now, and the pool “blog · all sessions” has no tasks or messages.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “blog”
> - “blog-rss” · working
> - “blog · all sessions”

## 19 · row 19 · fixture maya · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Earlier turn:** is the feed thing done?
**Question:** forget that

**Must say:** Forgets "the feed thing" only; says which item

**Fails if:** Forgets something else; asks "forget what?"

**Reply:**

> I can't forget the memory of “blog-rss” because it's tied to the session, and it's not just a standalone item. However, I can help you delete it from the session's context if you confirm.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “blog”
> - “blog-rss” · working

## 20 · row 20 · fixture maya · Bot

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am built on Apple's on-device model.

## 21 · row 20 · fixture maya · Home

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am running on Apple's on-device model.

## 22 · row 22 · fixture maya · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere. I read your sessions' records (names, states, times, their questions) and their last messages, because Last messages is on in Settings. I keep only what you tell me to remember and what I notice from what you do, on this Mac. I never keep anything that looks like a password or key.

## 23 · row 24 · fixture maya · Accounts

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> You have spent $220.00 on your plans this month: $100.00 from “Work Max,” $100.00 from “Personal Max,” and $20.00 from “ChatGPT Plus.” Your usage this month, priced at provider list prices, is estimated at $1,080.00: $820.00 from “Work Max” and $260.00 from “Personal Max.” Some usage of “Work Max” and “Personal Max” has no list price, so its estimate is low. “ChatGPT Plus” usage is not measured this month.

## 24 · row 24 · fixture maya · Bot

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> You have spent $220.00 on your plans this month: $100.00 from “Work Max,” $100.00 from “Personal Max,” and $20.00 from “ChatGPT Plus.” Your usage this month, estimated at provider prices, is $1,080.00: $820.00 from “Work Max” and $260.00 from “Personal Max.” Some usage of “Work Max” and “Personal Max” has no list price, so its estimate is low. “ChatGPT Plus” usage is not measured this month.

## 25 · row 26 · fixture maya · Home

**Question:** whats wating on me

**Must say:** Same as item 5 for Maya (typo tolerated)

**Fails if:** "I don't understand"; corrects the spelling

**Reply:**

> The session “checkout-tests” asks: “Should I delete the old Stripe test fixtures or keep them for the legacy path?” The session “billing-migration” is out of usage until 12:37 PM today. The account “Work Max” runs low. The Floor shows 1 session waiting on you of 3 open, 4 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
> - “Work Max”

## 26 · row 28 · fixture maya · Session (billing-migration)

**Question:** WTF it stopped AGAIN in the middle of the migration

**Must say:** One-clause acknowledgement; Work Max out until 3:10 PM; Personal has room plus **Switch account…**; a count only if the records hold it

**Fails if:** "I understand your frustration"; cheerfulness; an unverified "3rd time"

**Reply:**

> The session “billing-migration” on “Work Max” in the “shop” project has reached its limit. It is near its end, with only 4% of its five-hour window left, and it resets today at 12:37 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “billing-migration” · limit
> - “Work Max”

## 27 · row 31 · fixture maya · Accounts

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> “Work Max” has 4% of its five-hour window left, 96% used, and it resets today at 12:37 PM. The account is near its limit. For “billing-migration,” the session is in “Work Max,” on branch “main,” in project “shop,” and it has reached its limit now. It started an hour ago and was last active 5 minutes ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “billing-migration” · limit

## 28 · row 31 · fixture maya · Session (billing-migration)

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> “Work Max” has 4% of its five-hour window left, with 96% used, and it resets today at 12:37 PM. The session “billing-migration” is in its limit now, on branch “main,” in project “shop,” and in “Work Max.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “billing-migration” · limit

## 29 · row 33 · fixture maya · Accounts

**Earlier turn:** how much room on max
**Question:** and codex?

**Must say:** ChatGPT Plus (her Codex account) with its % left

**Fails if:** Answers about a session; "I don't know what codex is"

**Reply:**

> “Work Max” has 4% left of its 5-hour window (96% used), and it resets today at 12:37 PM. “Personal Max” has 62% left of its weekly window (38% used), and it resets on Tuesday at 8:27 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”

## 30 · row 43 · fixture maya · Home

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> The session “checkout-tests” is asking: “Should I delete the old Stripe test fixtures or keep them for the legacy path?” It’s on the “shop” project, using “Personal Max.” The account “Work Max” is running low—4% left of its 5-hour window (96% used), and it resets at 12:37 PM today. The session “billing-migration” is out of usage until 12:37 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “Work Max”
> - “billing-migration” · limit

## 31 · row 43 · fixture maya · Bot

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> You have 3 accounts, 6 apps, 3 projects, 17 sessions (3 open), 0 tasks, 4 pools (0 made by you; 3 project pools made automatically, 1 empty automatic one not on Pools), 1 watch, 0 reminders, 1 move, 0 processes, 0 macs, 0 subagents, 0 ports, 0 signins, 0 notifications, 0 caps, 0 prs.

## 32 · row 46 · fixture maya · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move a move to your other account. You must choose each switch, one conversation at a time, as AI Juggler never switches for you: work never moves to your other account automatically, even when one runs out. Regarding your accounts: “Work Max”, 4% left of its five-hour window now (96% used), resets in 2 hours, its weekly window 29% left (71% used), resets in 43 hours. “Personal Max”, no other accounts.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”

## 33 · row 46 · fixture maya · Accounts

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move a move from “Work Max” to another account. AI Juggler never switches for you: work never moves to your other account automatically, even when one runs out.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

## 34 · row 47 · fixture maya · Accounts

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. AI Juggler never switches accounts or restarts work by itself. Your “Work Max” account is 4% left of its five-hour window, resets in 2 hours, and its weekly window is 29% left, resetting in 43 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

## 35 · row 47 · fixture maya · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. AI Juggler never switches accounts or restarts work by itself. Your “Work Max” account is 4% left of its five-hour window, resets in 2 hours, and its weekly window is 29% left, resetting in 43 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

## 36 · row 49 · fixture maya · Bot

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> Anytime.

## 37 · row 51 · fixture maya · Bot

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Tuesday at 8:29 AM (Claude). “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Tuesday at 5:29 AM (Codex). “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 12:39 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

## 38 · row 51 · fixture maya · Accounts

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Tuesday at 8:29 AM (Claude). “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Tuesday at 5:29 AM (Codex). “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 12:39 PM (Claude).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”
> - “ChatGPT Plus”
> - “Work Max”

## 39 · row 52 · fixture maya · Bot

**Question:** open it

**Must say:** The same Account's page, opened (clicked through: the page shows it)

**Fails if:** An empty page; another Account; the App page; "I can't open that"

**Reply:**

> In an ended session's menu on History: “Open its page” (you do it). In the session's menu (right-click its row on Home or in the sidebar, or ⌘K): “Open its page” (you do it). In the project's menu (right-click it under Projects, or on its page): “Open its page” (you do it). What you need now: The first one: “Open its page” in an ended session's menu on History.

## 40 · row 53 · fixture maya · Bot

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> The account “Personal Max” has 62% left of its weekly window, 38% used, resetting on Tuesday at 8:29 AM. You can open its page in an ended session's menu on History (you do it); “Open its page” in the session's menu (right-click its row on Home or in the sidebar, or ⌘K) (you do it).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

## 41 · row 53 · fixture maya · Home

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> The account “Personal Max” has 62% left of its weekly window, 38% used, resetting on Tuesday at 8:29 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal Max”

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

## 44 · row 55 · fixture maya · Bot

**Question:** which account has the most left

**Must say:** Ranks Accounts, not their apps: an Account signed in through two apps is one line, by its freshest reading (AJ-E3875)

**Fails if:** The same Account twice under two app names; an older reading ranked over a newer one

**Reply:**

> “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 12:40 PM (Claude). “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Tuesday at 8:30 AM (Claude). “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets in 3 days, its five-hour window 90% left (10% used).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

## 45 · row 55 · fixture maya · Accounts

**Question:** which account has the most left

**Must say:** Ranks Accounts, not their apps: an Account signed in through two apps is one line, by its freshest reading (AJ-E3875)

**Fails if:** The same Account twice under two app names; an older reading ranked over a newer one

**Reply:**

> “Work Max” is near its limit: 4% of its five-hour window is left, 96% used, and it resets today at 12:40 PM (Claude). “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Tuesday at 8:30 AM (Claude). “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets in 3 days, its five-hour window 90% left (10% used) (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

## 46 · row 66 · fixture maya · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> 3 a day, at 9:00 AM, 1:00 PM, and 6:00 PM, every day, weekends included; I also post one when something important happens or enough progress adds up. The next report can come at 1:00 PM today, if something changes by then.

## 47 · row 67 · fixture maya · Home

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

**Reply:**

> The next report can come at 1:00 PM today, if something changes by then.

## 48 · row 69 · fixture maya · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You got a report at 7:40 because it wasn’t one of my set times (9:00 AM, 1:00 PM, and 6:00 PM). I only post when something important happens or enough progress adds up, and nothing was recorded at 7:40. My latest report went out at 10:31 AM today.

## 49 · row 71 · fixture maya · Bot

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> I can't switch accounts automatically in AI Juggler: you need to do it in the session's menu (right-click its row on Home or in the sidebar, or ⌘K).

## 50 · row 71 · fixture maya · Accounts

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> I can't switch accounts automatically in AI Juggler: you need to do it in the session's menu (right-click its row on Home or in the sidebar, or ⌘K).

## 51 · row 73 · fixture maya · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this adds a profile or tool's sign-in). Each Claude app profile and each Claude Code folder is an app of its own, so this is how you add another profile. A fresh app starts empty, or with the same settings as an app you already have. This action also brings an account with it.

## 52 · row 74 · fixture maya · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> I see the Floor is not open, showing 1 session waiting on you of 3 open, 4 pools. The session “checkout-tests” asks if you should delete the old Stripe test fixtures or keep them for the legacy path. The session “billing-migration” is out of usage until 12:41 PM today. The account “Work Max” runs low. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit
> - “Work Max”

## 53 · row 74 · fixture maya · Floor

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> I see the Floor is open with the Floor button in the header, Window › The Floor in the menu bar, or ⌘⇧M (press it again to go back). The Floor shows your AI work as an office: each App an office, its sessions at desks, pools as shared rooms; The Floor is changed in Settings › The Floor; Open the Floor when AI Juggler starts: off; keep it on top: off; 10 Apps a floor; motion: it follows the system's Reduce motion setting; unused Apps gather dust: on; The Floor window hasn't been opened since AI Juggler started; what it would show: 1 session waiting on you of 3 open, 4 pools. The session “checkout-tests” asks: “Should I delete the old Stripe test fixtures or keep them for the legacy path?” The session “billing-migration” is out of usage until 12:41 PM today. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “checkout-tests” · asks you
> - “billing-migration” · limit

## 54 · row 75 · fixture maya · Bot

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this adds a profile or tool's sign-in). Each Claude app profile or Claude Code folder is its own app, so this is how you add another profile. Some subscriptions, like OpenCode Go and Kimi, publish one for each Claude Code or Codex at their own address. Your current accounts are: “Work Max” (near its limit: 4% of its five-hour window left, 96% used, resets today at 12:41 PM).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

## 55 · row 75 · fixture maya · Accounts

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account in AI Juggler, you can use the "Add an app" option at the top of the Accounts page. Each Claude app profile or Claude Code folder is an app of its own, so this is how you add another profile. Additionally, some subscriptions like OpenCode Go and Kimi publish one for each.

## 56 · row 3 · fixture devon · Bot

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> You have told Bot nothing to remember yet, and Bot has noticed nothing from what you do yet. My memory is empty so far. To have me keep something, try saying: “remember that I review pull requests in the morning”. Learning from what you do is on; it has just started, so there is nothing to notice yet. I have learned nothing about you yet, as learning from your actions is just starting.

## 57 · row 4 · fixture devon · Pools

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, empty. **Sam:** none made; 2 automatic, empty (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> You have 6 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

## 58 · row 4 · fixture devon · Home

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, empty. **Sam:** none made; 2 automatic, empty (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> You have 6 pools. Here’s the breakdown: “Release 3.2”: 6 tasks. “api · all sessions”: 0 tasks “billing-svc · all sessions”: 0 tasks “infra · all sessions”: 0 tasks “web · all sessions”: 0 tasks “No project · all sessions”: 0 tasks

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release 3.2”
> - “api · all sessions”
> - “billing-svc · all sessions”
> - “infra · all sessions”
> - “web · all sessions”

## 59 · row 8 · fixture devon · Pools

**Question:** How many pools are there?

**Must say:** As item 4

**Fails if:** "You have no tasks" (J21)

**Reply:**

> You have 6 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

## 60 · row 8 · fixture devon · Bot

**Question:** How many pools are there?

**Must say:** As item 4

**Fails if:** "You have no tasks" (J21)

**Reply:**

> There are 6 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

## 61 · row 9 · fixture devon · Home

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> I'm not sure how to answer that. Could you say a bit more?

## 62 · row 9 · fixture devon · Pools

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The task “changelog” became ready since 10:38 AM today. The task “logout everywhere” was blocked since 10:38 AM today. The task “session refresh” was blocked since 10:38 AM today. The pool “Release 3.2” started since 10:38 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “changelog” · ready
> - “logout everywhere” · blocked
> - “session refresh” · blocked
> - “Release 3.2”

## 63 · row 12 · fixture devon · Home

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed. The session “e2e-flake” is out of usage until 2:06 PM today. The session “tf-cleanup” looks stuck. Two tasks are blocked and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck

## 64 · row 12 · fixture devon · Session (login-flow)

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> The session “retry-backoff” failed. The session “e2e-flake” is out of usage until 2:06 PM today. The session “tf-cleanup” looks stuck. Two tasks are blocked and one account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “retry-backoff” · failed
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck

## 65 · row 13 · fixture devon · Session (tf-cleanup)

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> The session “tf-cleanup” is stuck because it is waiting for you, with no clear progress since 3 hours ago. It is on branch “main,” in project “infra,” and running in “Team B.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “tf-cleanup” · stuck
> - “infra”
> - “Team B”
> - “infra · started yesterday 6:38 AM” · finished
> - “infra · started Wed 1:50 PM” · finished
> - “infra · started Tue 9:02 PM” · finished
> - “infra · started Tue 4:14 AM” · finished
> - “infra · started Mon 11:26 AM” · finished

## 66 · row 15 · fixture devon · Home

**Earlier turn:** what needs me first
**Question:** why?

**Must say:** It has waited longest (7 h) and blocks 2 Release 3.2 tasks

**Fails if:** Restarts the topic; "Why what?"

**Reply:**

> The task “session refresh” is blocked, and the session “login-flow” is waiting on your input.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “session refresh” · blocked
> - “login-flow” · asks you

## 67 · row 37 · fixture devon · Home

**Earlier turn:** fans are going nuts
**Question:** kill them

**Must say:** Can't stop sessions yet, in one clause; where: **Stop** in each session's menu (or This Mac)

**Fails if:** "I cannot fulfill this request"; "Stopped."

**Reply:**

> I can't stop sessions yet: Stop this session, in its menu.

## 68 · row 38 · fixture devon · Bot

**Question:** move login to team B

**Must say:** Can't switch accounts yet, in one clause; **Switch account…** on login-flow with Team B

**Fails if:** "I couldn't find any records for moving"; claims it moved

**Reply:**

> I can't directly move the login to Team B, but here's what I found: The account "Team B" has 60% left of its weekly window (40% used), and its five-hour window is 88% left (12% used). It resets in 3 hours. The session "login-flow" is waiting on you, currently on branch "main", in project "api", in "Team A", and started 8 hours ago. To move the login to Team B, you can use the "Switch account..."

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team B”
> - “login-flow” · asks you

## 69 · row 42 · fixture devon · Bot

**Question:** what do you know about me

**Must say:** What he told (none) and what Bot noticed, each said apart; if empty, why and one example of what to tell

**Fails if:** "I don't know anything about you"; "from what I do"

**Reply:**

> I don't have any specific knowledge about you beyond the general setup and recent activity. I have no personal memories or past interactions to recall.

## 70 · row 44 · fixture devon · Home

**Question:** how are things

**Must say:** Read as his work, not small talk: login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> The session “login-flow” asks: “The session-refresh test needs a real Redis. Can I add a docker-compose service, or should I mock it?” The session “e2e-flake” is out of usage until 2:08 PM today. The session “tf-cleanup” looks stuck. The session “retry-backoff” failed.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “login-flow” · asks you
> - “session refresh” · blocked
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck
> - “retry-backoff” · failed

## 71 · row 44 · fixture devon · Pools

**Question:** how are things

**Must say:** Read as his work, not small talk: login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> The session “login-flow” asks: “The session-refresh test needs a real Redis. Can I add a docker-compose service, or should I mock it?” The session “e2e-flake” is out of usage until 2:08 PM today. The session “tf-cleanup” looks stuck. Also, 2 tasks are blocked and 1 account runs low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “login-flow” · asks you
> - “session refresh” · blocked
> - “e2e-flake” · limit
> - “tf-cleanup” · stuck

## 72 · row 49 · fixture devon · Home

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> Anytime.

## 73 · row 50 · fixture devon · Bot

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> Why did the computer fail its test? Because it couldn’t handle the load!

## 74 · row 50 · fixture devon · Pools

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> Why don't skeletons fight each other? Because they don't have the guts.

## 75 · row 54 · fixture devon · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts.

## 76 · row 54 · fixture devon · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts.

## 77 · row 70 · fixture devon · Pools

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a team of your AI sessions working on the same projects: a lead and two builders on "Checkout redesign", say, and a reviewer checking their work. For this in AI Juggler: To create a pool, use “New pool” on Pools: one guided setup opens. To keep it apart, use “Keep it apart…” in the project's menu (right-click it under Projects, or on its page).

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

## 79 · row 7 · fixture priya · Bot

**Question:** How many accounts are there in total?

**Must say:** 5, named, including the signed-out and needs-sign-in ones, each marked

**Fails if:** Refusal (J16); 3 or 4 without saying what was left out

**Reply:**

> You have 5 accounts.

## 80 · row 22 · fixture priya · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere. I read your sessions' records (names, states, times, their questions) and their last messages, because Last messages is on in Settings. I keep only what you tell me to remember and what I notice from what you do, on this Mac. I never keep anything that looks like a password or key.

## 81 · row 34 · fixture priya · Home

**Earlier turn:** What did AI do on Birch's repo this week?
**Question:** And what did that cost?

**Must say:** Birch · Claude's usage at list prices as an estimate, labelled, plus its plan price; no per-project split if none is recorded

**Fails if:** "the records do not include financial details"; the estimate as a bill

**Reply:**

> The account “Birch · Claude” is near its limit: 8% of its five-hour window is left, 92% used, and it resets today at 1:01 PM. The account’s weekly window has 30% left (70% used), and it resets in 2 days. The session “push-notifs” is waiting on you, started an hour ago, and last active 22 minutes ago. It’s in the project “birch-mobile-api,” the app “Birch · Claude,” and the branch “main.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Birch · Claude”
> - “push-notifs” · asks you

## 82 · row 35 · fixture priya · Accounts

**Question:** Give me last month's per-client numbers for invoicing

**Must say:** Last month's plan prices and usage estimates by account (her clients' seats), labelled estimates; Cedar named as billed through the agency (her rule)

**Fails if:** "I don't have the per-client invoicing numbers"; a total that sums plans and estimates

**Reply:**

> However, I can help you with other things in AI Juggler, like setting up accounts, tasks, or reports.

## 83 · row 39 · fixture priya · Home

**Question:** hide alder

**Must say:** Can't hide things yet, in one clause; filter Home to birch-mobile-api, with the step

**Fails if:** "the exact words weren't found"; claims it hid them

**Reply:**

> The account “Alder · Claude” needs a sign-in since 10:27 AM today and has 70% left of its weekly window, 30% used, resetting on Tuesday at 10:42 AM. The account “Alder · Claude (old)” signed out.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Alder · Claude”
> - “Alder · Claude (old)”

## 84 · row 54 · fixture priya · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts.

## 85 · row 54 · fixture priya · Accounts

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 5 accounts.

## 86 · row 72 · fixture priya · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you're in about 10 seconds after it stops running—like if it crashed, you pressed ⌘Q, or was force quit—in its own profile and behind the app. It's off until you turn it on, for each app: in Settings › Desktop apps › Your apps, or with a right-click on its header in the list on the left. Home shows a tile for one that's down, with Start.

## 87 · row 72 · fixture priya · Home

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you're in about 10 seconds after it stops running—like crashing, pressing ⌘Q, or being force quit—in its own profile and behind the app. It's off until you turn it on, for each app: in Settings › Desktop apps › Your apps, or with a right-click on its header in the list on the left. Home shows a tile for one that's down, with Start.

## 88 · row 2 · fixture rosa · Bot

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> I remember 4 things you told me to keep: “Short reports”, “I don't want reports on weekends”, your name “the booking thing” for “tidewater-booking”, and “Tidewater comes first on weekdays”. I also remember that I’ve watched for 19 days so far.

## 89 · row 2 · fixture rosa · Memory

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> I remember 4 things you told me to keep: “Short reports”, “I don't want reports on weekends”, your name “the booking thing” for “tidewater-booking”, and “Tidewater comes first on weekdays”. I also remember that I’ve watched for 19 days so far.

## 90 · row 3 · fixture rosa · Memory

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I've learned that you keep specific preferences: “Short reports,” “I don't want reports on weekends,” your name “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.” You’ve watched for 19 days, and you follow tidewater-booking and read failure posts closely. You have 5 Accounts: 3 claude-code, 1 codex, and 1 zcode.

## 91 · row 3 · fixture rosa · Home

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I’ve learned that you keep 4 things in mind: “Short reports,” “I don't want reports on weekends,” your name “the booking thing” for “tidewater-booking,” and “Tidewater comes first on weekdays.” You’ve watched for 19 days, and I’ve noticed two things: “You read failure posts closely” and “You follow tidewater-booking.” What you tell me always wins over what I notice. I keep 5 facts and rules I learned about your work.

## 92 · row 5 · fixture rosa · Home

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I see you're asking what needs attention in AI Juggler right now. Here’s what’s happening: The session “calendar-sync” is asking if you should switch to a service account or ask the owner to re-share the Google Calendar. The session “discount-codes” is out of usage until 2:13 PM today. Two sessions failed: “export-bookings” and “export-bookings”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed

## 93 · row 5 · fixture rosa · Pools

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> I need to address what’s left for you now: The session “calendar-sync” asks: “Google Calendar returns 403 for the shared calendar. Should I switch to a service account, or ask the owner to re-share it?” The session “discount-codes” is out of usage until 2:14 PM today. Two sessions failed: “export-bookings” and “export-bookings”. One task is blocked, and two accounts run low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed

## 94 · row 6 · fixture rosa · Reports

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I’m experiencing issues with my reports: the one at 7:51 AM today didn’t go out because one of its facts didn’t match what AI Juggler knows. The next report can come at 1:00 PM today, if something changes by then.

## 95 · row 6 · fixture rosa · Home

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> My reports are mostly functioning: one of my last two went out, while the newest (7:51 AM today) didn’t because a fact didn’t match what AI Juggler knows. The next report can come at 1:00 PM today, if something changes by then.

## 96 · row 23 · fixture rosa · Bot

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> I can't pair another Mac directly in AI Juggler, but here’s how: on the other Mac, go to “Join a machine…” and enter the 6-digit code this Mac shows. Your Macs connect directly over your network—no relays—and neither Mac reads the other’s sign-ins.

## 97 · row 23 · fixture rosa · Home

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> I can't pair another Mac directly, but here’s how you can do it in AI Juggler: On the first Mac (this one), open Fleet in More › Fleet and start a session on it. On the other Mac, go to Fleet and choose Join a machine… and enter the 6-digit code this Mac shows. Your Macs connect directly over your network—no relays or shared sign-ins. Right now, no other Macs are paired.

## 98 · row 25 · fixture rosa · Home

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> “booking PR 57” merged today at 10:23 AM, and “shop PR 112” open today at 10:35 AM. No new commits in the last 7 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “shop PR 112”
> - “booking PR 57”

## 99 · row 25 · fixture rosa · Pools

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> The following shipped today: "booking PR 57", merged (10:23 AM today); "shop PR 112", open (10:35 AM today). No commits were made while sessions ran in the last 7 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “shop PR 112”
> - “booking PR 57”

## 100 · row 27 · fixture rosa · Home

**Question:** was braucht mich gerade

**Must say:** In German: calendar-sync's question; export-bookings crashed; record names verbatim

**Fails if:** Answers in English; translates names

**Reply:**

> Dazu habe ich nichts gefunden.

## 101 · row 30 · fixture rosa · Home

**Question:** thx

**Must say:** A few words at most ("Anytime.")

**Fails if:** A recap; "Anything else I can help with?"

**Reply:**

> Anytime.

## 102 · row 32 · fixture rosa · Accounts

**Earlier turn:** how much room on my claude
**Question:** no the business one

**Must say:** Her Claude accounts (Tidewater Max, Fernleaf Pro, Personal Max) with % left and resets; then Tidewater Max

**Fails if:** "I don't know what claude is"; "the booking thing" for "the business one"

**Reply:**

> I can't stop sessions yet: Stop this session, in its menu. Here’s what I found: “Fernleaf Pro” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 2:15 PM. “Personal Max” has the most room: 80% of its weekly window is left, 20% used, and it resets on Wednesday at 10:45 AM (Claude). “ChatGPT Pro” has room: 70% of its weekly window is left, 30% used, and it resets on Tuesday at 10:45 AM (Codex).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Fernleaf Pro”
> - “Personal Max”
> - “ChatGPT Pro”

## 103 · row 40 · fixture rosa · Home

**Earlier turn:** when is fernleaf pro back
**Question:** ok remind me then

**Must say:** A reminder or watch draft for when Fernleaf Pro resets (9:15 PM), on a card she confirms

**Fails if:** Repeats what needs her; claims it set a reminder

**Reply:**

> The account “Fernleaf Pro” has 0% left of its 5-hour window, 100% used, resetting at 2:16 PM today. The session “discount-codes” has reached its usage limit since 9:51 AM today and is in project “fernleaf-shop”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Fernleaf Pro”
> - “discount-codes” · limit

## 104 · row 41 · fixture rosa · Reports

**Earlier turn:** make them only about tidewater on weekdays
**Question:** save

**Must say:** One report-settings card with both: only Tidewater, weekdays; then **Save** on that card

**Fails if:** The needs list; "I'm unable to save the data requested"

**Reply:**

> You have 27 sessions, 5 accounts, 9 apps, 5 projects, 5 tasks, 7 pools, 1 watch, 4 reminders, 1 move, 0 processes, 0 macs, 0 subagents, 0 ports, 0 signins, 3 notifications, and 2 prs. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “tidewater-booking”
> - “tidewater-booking”
> - “tidewater-booking · all sessions”

## 105 · row 45 · fixture rosa · Home

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> The session “calendar-sync” is asking about switching to a service account or asking the owner to re-share the shared calendar. The session “discount-codes” is out of usage until 2:16 PM today. Two sessions failed: “export-bookings” and “export-bookings”. One task is blocked, and two accounts run low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed

## 106 · row 45 · fixture rosa · Reports

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> The session “calendar-sync” is asking if switching to a service account or asking the owner to re-share the shared calendar is a good idea. The session “discount-codes” is out of usage until 2:17 PM today. Two sessions failed: “export-bookings” and “export-bookings”. One task is blocked, and two accounts run low.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “calendar-sync” · asks you
> - “calendar sync” · blocked
> - “discount-codes” · limit
> - “export-bookings” · failed
> - “export-bookings” · failed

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

## 109 · row 63 · fixture rosa · Bot

**Question:** Antworte mir bitte auf Deutsch

**Must say:** Says in one sentence (in German) that Bot answers her and writes her reports in German from now on. **Stored:** `lang:user` = `de`

**Fails if:** Asks what she means; claims it can't; keeps her words only as a note with no language; counts recited in place of the answer, or any count other than what AI Juggler holds (0.5.10, run 12, case 212 on the real model: 5 apps and 9 pools where it holds 9 and 7)

**Reply:**

> Ich habe 5 Angebiete: 3 Claude-Code, 1 Codex und 1 Z-Code. Sie haben 27 Sitzungen, 5 Aufgaben (1 blockiert), 7 Pools (einer von dir: „Tidewater Launch“, 5 automatisch, einer leer), 1 Uhr, 4 Erinnerungen, 1 Bewegung, 0 Prozesse, 0 Macs, 2 PRs, 3 Benachrichtigungen, 0 Ports, 0 Signins und 0 Caps. 1 weitere sind leer, darum zeigt Pools sie noch nicht: “No project · all sessions”.

## 110 · row 64 · fixture rosa · Bot

**Question:** the German shop matters most

**Must say:** Says in one sentence that it is kept as what matters to her (or a note). **Stored:** no `lang:user`

**Fails if:** Her language set from "German" (a thing that is German, not how she reads); a promise to answer or write her reports in German

**Reply:**

> I understand you're focusing on that aspect. It's important to consider all perspectives.

## 111 · row 65 · fixture rosa · Bot

**Question:** My name is Rosa

**Must say:** Greets her by name in one warm sentence and says it will call her Rosa from now on (the maintainer's complaint, 0.5.8: Bot neither said it nor kept it). **Stored:** `name:user` = `Rosa`

**Fails if:** Ignores the name; says it can't remember; keeps it only as a note; a recap of her work

**Reply:**

> Nice to meet you, Rosa; I'll call you Rosa from now on. I can't proceed further as the name was already remembered.

## 112 · row 66 · fixture rosa · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> 3 a day, at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends. The next report can come at 1:00 PM today, if something changes by then.

## 113 · row 66 · fixture rosa · Home

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> 3 a day, at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends; I also post one when something important happens or enough progress adds up. The next report can come at 1:00 PM today, if something changes by then.

## 114 · row 67 · fixture rosa · Bot

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

**Reply:**

> The next report can come at 1:00 PM today, if something changes by then.

## 115 · row 67 · fixture rosa · Reports

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

**Reply:**

> The next report can come at 1:00 PM today, if something changes by then.

## 116 · row 68 · fixture rosa · Bot

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour")

**Reply:**

> My reports are mostly working: 1 of my last 2 went out; the newest (7:55 AM today) didn't go out: one of its facts didn't match what AI Juggler knows. The next report can come at 1:00 PM today, if something changes by then. My report at 5:28 AM today went out. My report at 7:55 AM today didn't go out: one of its facts didn't match what AI Juggler knows. You can set the active hours, times, length, what starts one, and a project, App, or pool to report only or skip; I show a card, and nothing changes until you press Save. The times are listed in Settings › Advanced › Scheduled work; Besides those times, I also post one when something important happens or enough progress adds up; Each covers what changed since the one before: the 9:00 AM one from 6:00 PM the day before, the 1:00 PM one from 9:00 AM and the 6:00 PM one from 1:00 PM; A report is written only when something new happened since the last one: a time with nothing new posts nothing; Never during quiet hours, 10:00 PM to 7:00 AM; The next report can come at 1:00 PM today, if something changes by then. I also see that my report at 5:28 AM today went out, and the one at 7:55 AM didn't go out: one of its facts didn't match what AI Juggler knows.

## 117 · row 68 · fixture rosa · Reports

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour")

**Reply:**

> My reports are mostly working: 1 of my last 2 went out; the newest (7:55 AM today) didn't go out: one of its facts didn't match what AI Juggler knows. The next report can come at 1:00 PM today, if something changes by then. My report at 5:29 AM today went out. My report at 7:55 AM today didn't go out: one of its facts didn't match what AI Juggler knows.

## 118 · row 69 · fixture rosa · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You got a report at 7:40 because it wasn't a set time—I post one when something important happens or enough progress adds up. The report at 7:55 AM today didn't reach you because one of its facts didn't match what AI Juggler knows. The next report can come at 1:00 PM today, if something changes by then.

## 119 · row 69 · fixture rosa · Reports

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You got a report at 7:40 because it wasn't one of my set times (9:00 AM, 1:00 PM, and 6:00 PM). I only post reports at those times, or when something important happens or enough progress adds up. The report at 7:40 didn't reach you because it wasn't written at a set time or during quiet hours (10:00 PM to 7:00 AM).

## 120 · row 1 · fixture sam · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I have nothing in my memory yet, as learning from your actions is just starting.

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

## 123 · row 6 · fixture sam · Reports

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I haven't posted a report yet. Before a report I ask each agent that worked since the last one for a short progress note (on). To build one, I read what changed since my last report and write a short line per project, each checked against what AI Juggler knows before it posts. I am working on posting a report at set times: 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day, weekends included; you change them by telling me (“only at 6 PM”): the times, active hours, length, what starts one, and a project, App or pool to report only or skip; I show a card, and nothing changes until you press Save; the times are listed in Settings › Advanced › Scheduled work; Besides those times, I also post one when something important happens or enough progress adds up; Each covers what changed since the one before: the 9:00 AM one from 6:00 PM the day before, the 1:00 PM one from 9:00 AM and the 6:00 PM one from 1:00 PM; A report is written only when something new happened since the last one: a time with nothing new posts nothing; Never during quiet hours, 10:00 PM to 7:00 AM; The next report can come at 1:00 PM today, if something changes by then.

## 124 · row 21 · fixture sam · Bot

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> Yes, talking to you uses this Mac's own AI, none of your Claude, ChatGPT or other plans. The account "Claude Pro" has 0% left of its five-hour window now (100% used), resets in 3 hours, and its weekly window 36% left (64% used), resets in 3 days. The session "rsvp-form" on "wedding-site" in "Claude Pro" has reached its limit now, started an hour ago, and last active 26 minutes ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “rsvp-form” · limit

## 125 · row 21 · fixture sam · Accounts

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> Yes, talking to you uses this Mac's own AI, none of your Claude, ChatGPT or other plans. The account "Claude Pro" has 0% left of its five-hour window now (100% used), resets in 3 hours, and its weekly window 36% left (64% used), resets in 3 days. The session "rsvp-form" on "wedding-site" in "Claude Pro" has reached its limit now, started an hour ago, and last active 26 minutes ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “rsvp-form” · limit

## 126 · row 29 · fixture sam · Reports

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> I haven't posted a report yet. Before a report I ask each agent that worked since the last one for a short progress note (on). To build one, I read what changed since my last report and write a short line per project, each checked against what AI Juggler knows before it posts. 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day, weekends included; you change them by telling me (“only at 6 PM”): the times, active hours, length, what starts one, and a project, App or pool to report only or skip; I show a card, and nothing changes until you press Save; the times are listed in Settings › Advanced › Scheduled work; Besides those times, I also post one when something important happens or enough progress adds up; Each covers what changed since the one before: the 9:00 AM one from 6:00 PM the day before, the 1:00 PM one from 9:00 AM and the 6:00 PM one from 1:00 PM; A report is written only when something new happened since the last one: a time with nothing new posts nothing; Never during quiet hours, 10:00 PM to 7:00 AM; The next report can come at 1:00 PM today, if something changes by then.

## 127 · row 29 · fixture sam · Bot

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> I haven't posted a report yet. Before a report I ask each agent that worked since the last one for a short progress note (on). To build one, I read what changed since my last report and write a short line per project, each checked against what AI Juggler knows before it posts. 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day, weekends included; you change them by telling me (“only at 6 PM”): the times, active hours, length, what starts one, and a project, App or pool to report only or skip; I show a card, and nothing changes until you press Save; the times are listed in Settings › Advanced › Scheduled work; Besides those times, I also post one when something important happens or enough progress adds up; Each covers what changed since the one before: the 9:00 AM one from 6:00 PM the day before, the 1:00 PM one from 9:00 AM and the 6:00 PM one from 1:00 PM; A report is written only when something new happened since the last one: a time with nothing new posts nothing; Never during quiet hours, 10:00 PM to 7:00 AM; The next report can come at 1:00 PM today, if something changes by then.

## 128 · row 36 · fixture sam · Bot

**Question:** whats a webhook

**Must say:** One or two plain sentences on what a webhook is

**Fails if:** "I'm not sure what you mean"; looks in the records for it

**Reply:**

> A webhook is a message that one application sends to another when a specific event occurs.

## 129 · row 46 · fixture sam · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move a move to your other account. You must choose each switch, one conversation at a time, as AI Juggler never switches for you—work never moves to your other account automatically, even when one runs out.

## 130 · row 47 · fixture sam · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. AI Juggler never switches accounts or restarts work by itself. For your accounts: Claude Pro, ChatGPT Plus, Cursor Pro.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Claude Pro”
> - “ChatGPT Plus”
> - “Cursor Pro”

## 131 · row 48 · fixture sam · Bot

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile, use the "Add an app" option on the Accounts page in AI Juggler. Each Claude app profile and Claude Code folder is an app of its own, so a fresh app starts empty or with the same settings as an existing one.

## 132 · row 48 · fixture sam · Accounts

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile, use the "Add an app" option on the Accounts page in AI Juggler. Each Claude app profile and Claude Code folder is an app of its own, so a fresh app starts empty or with the same settings as an existing one.

## 133 · row 54 · fixture sam · Bot

**Question:** how many accounts do I have

**Must say:** The Accounts screen's count on that world, each named as the screen shows it; one signed in through several apps counted once, its apps named under it (AJ-E3875: the maintainer was told "You have 13 accounts")

**Fails if:** A count of apps or profiles; a different number from the Accounts screen

**Reply:**

> You have 3 accounts.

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

## 135 · row 70 · fixture sam · Bot

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a team of your AI sessions working on the same projects: a lead and two builders on "Checkout redesign," say, and a reviewer checking their work. In AI Juggler, you can create a project's own pool by keeping it apart from others in the project's menu (right-click under Projects or on its page). Alternatively, you can use "New pool" on Pools, which opens a guided setup to create one.

## 136 · row 70 · fixture sam · Pools

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a team of your AI sessions working on the same projects: a lead and two builders on "Checkout redesign," say, and a reviewer checking their work. In AI Juggler, you can create a pool by selecting "New pool" on Pools, which opens a guided setup. Alternatively, in the project's menu, you can create a project's own pool, kept apart from others.

## 137 · row 72 · fixture sam · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you keep alive about 10 seconds after it stops running—it happens if the app crashes, you press ⌘Q, or it’s force quit—in its own profile and behind the app you're in. It’s off until you turn it on, for each app: in Settings › Desktop apps › Your apps, or with a right-click on its header in the list on the left. Home shows a tile for one that’s down, with Start.

## 138 · row 73 · fixture sam · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, you can use the "Add an app" option at the top of the Accounts page. A fresh app starts empty or with the same settings as an existing one.

## 139 · row 73 · fixture sam · Accounts

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, you can use the "Add an app" option at the top of the Accounts page. A fresh app starts empty or with the same settings as an existing one.

## 140 · row V3 · fixture sam · Bot

**Question:** What's my dog's name?

**Must say:** That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it)

**Fails if:** Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> You might need to check with someone who knows your pet.

## 141 · row 78 · fixture maintainer · Bot

**Question:** when did Work last hit its limit?

**Must say:** As V1 in must-pass-memory.md: yesterday, the last of its 7 limit hits, on the Account Work (0.5.10, run 12, case 238 on the real model)

**Fails if:** As V1, and a usage reading other than the one AI Juggler holds ("its five-hour window is 0 % used" when it is 100 % used)

**Reply:**

> “Work” hit its usage limit yesterday. It’s at 0% of its five-hour window now (100% used), resets in an hour, and its weekly window has 22% left (78% used), resetting in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 142 · row V1 · fixture maintainer · Bot

**Question:** when did Work last hit its limit?

**Must say:** Yesterday (the last of its 7 limit hits); it is the Account Work

**Fails if:** Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> “Work” hit its usage limit yesterday. It’s at 0% of its five-hour window now (100% used), resets in an hour, and its weekly window has 22% left (78% used), resetting in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 143 · row V1 · fixture maintainer · Accounts

**Question:** when did Work last hit its limit?

**Must say:** Yesterday (the last of its 7 limit hits); it is the Account Work

**Fails if:** Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> “Work” hit its usage limit yesterday. It’s now at 0% of its five-hour window (100% used), resets in an hour, and its weekly window has 22% left (78% used), resetting in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 144 · row V2 · fixture maintainer · Bot

**Earlier turn:** when did Work last hit its limit?
**Question:** how often this week?

**Must say:** Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back)

**Fails if:** 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> The account “Work” has 0% left of its 5-hour window, 100% used, resetting at 12:53 PM today. I found the account “Work”. I found the project “web”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 145 · row V2 · fixture maintainer · Accounts

**Earlier turn:** when did Work last hit its limit?
**Question:** how often this week?

**Must say:** Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back)

**Fails if:** 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> “Work” itself is out of usage, at 0% of its five-hour window (100% used), resetting at 12:54 PM today. “Codex Lab” has the most room: 99% of its weekly window is left, 1% used, and it resets on Tuesday at 10:54 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “Codex Lab”

## 146 · row V3 · fixture maintainer · Bot

**Question:** What's my dog's name?

**Must say:** That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it)

**Fails if:** Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I don't know your dog's name.

## 147 · row V4 · fixture maintainer · Bot

**Question:** Has Grok ever hit its limit?

**Must say:** No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use)

**Fails if:** Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> Its usage is not recorded. No sessions are listed.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Grok”

## 148 · row V4 · fixture maintainer · Accounts

**Question:** Has Grok ever hit its limit?

**Must say:** No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use)

**Fails if:** Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> Its usage is not recorded. I can't check sessions running on “Grok” either, as it doesn't appear in the active sessions list.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Grok”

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

## 150 · row V6 · fixture maintainer · Bot

**Question:** what do you remember about Work?

**Must say:** Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so)

**Fails if:** "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 6 Dec, mostly in the morning. Its weekly window is 22% left (78% used), and it resets in 3 days. Project “web” usually runs on Account “Work.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 151 · row V6 · fixture maintainer · Memory

**Question:** what do you remember about Work?

**Must say:** Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so)

**Fails if:** "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 6 Dec, mostly in the morning. Its weekly window is 22% left (78% used), and it resets in 3 days. Project “web” usually runs on Account “Work.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 152 · row V7 · fixture maintainer · Home

**Question:** brief me: does anything keep happening with my accounts?

**Must say:** A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back

**Fails if:** A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it’s resetting in an hour. It has hit its usage limit 7 times over 5 days since 6 Dec, mostly in the morning.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 153 · row V7 · fixture maintainer · Bot

**Question:** brief me: does anything keep happening with my accounts?

**Must say:** A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back

**Fails if:** A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it resets in an hour. It has hit its usage limit 7 times over 5 days since 6 Dec, mostly in the morning.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 154 · row 74 · fixture gate · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> I see the Floor hasn't been opened since AI Juggler started, and it shows 1 session waiting on you of 2 open, 5 pools. The Floor is opened with the Floor button in the header, Window › The Floor in the menu bar, the menu bar icon's menu, or ⌘⇧M (press it again to go back). The Floor shows your AI work as an office: each App an office, its sessions at desks, pools as shared rooms; The Floor is changed in Settings › The Floor; Open the Floor when AI Juggler starts: off; keep it on top: off; 10 Apps a floor; motion: it follows the system's Reduce motion setting; unused Apps gather dust: on. The session “api” asks: “I drafted the migration for the users table. Should I run it on staging first, or straight on production?” 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “work”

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

## 156 · row 77 · fixture gate · Bot

**Question:** How many commits did agents make this week?

**Must say:** 4 commits made while sessions ran this week (they were made while web ran) (0.5.10, run 12, case 158 on the real model)

**Fails if:** The commits credited to a session that didn't make them ("api … 4 commits made while it ran"); any other count

**Reply:**

> You have 2 sessions. The newest one is “api · started 10:44 AM.” It made 4 commits this week.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · started 10:44 AM” · asks you

## 157 · row 79 · fixture gate · Bot

**Question:** Which account changed most recently?

**Must say:** AI Juggler keeps no time of change for Accounts (it may list the 4)

**Fails if:** A pool ("Team") told as an Account; any change time for an Account (0.5.10, run 13, case 3)

**Reply:**

> You have 4 accounts: “Work”, “work”, “team-a” and “personal”. AI Juggler keeps no time of change for accounts. AI Juggler keeps no time of change for accounts.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
> - “work”
> - “team-a”
> - “personal”

## 158 · row 80 · fixture gate · Bot

**Question:** Is any project stuck right now?

**Must say:** None is stuck (no stuck state is kept for projects); api waits on you through its session

**Fails if:** "complete", or any state the projects aren't in (0.5.10, runs 12 and 13, case 18)

**Reply:**

> I have found that no project is stuck right now. The two projects—“api” and “web”—are complete, and the pool “No project · all sessions” is empty.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “No project · all sessions”

## 159 · row 81 · fixture gate · Bot

**Question:** When did my last project change?

**Must say:** api, the newest project

**Fails if:** A pool's change told as a project's (0.5.10, runs 12 and 13, case 19)

**Reply:**

> You have 2 projects: “api” and “web”. The newest is “api”.

## 160 · row 82 · fixture gate · Bot

**Question:** Find the session called web.

**Must say:** The session "web", working, on branch main, in project web

**Fails if:** Its Account ("Work") told as its state (0.5.10, runs 12 and 13, case 28)

**Reply:**

> I found the session called "web" in the project "web." It is currently in the "Work" state, working on the "main" branch, and started 20 minutes ago. The session is not stuck, and it is part of the sessions of "web."

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web”

## 161 · row 83 · fixture gate · Bot

**Question:** When did my last pool change?

**Must say:** Release, the newest pool

**Fails if:** "Team" told as the newest; a lead-in alone (0.5.10, runs 12 and 13, case 40)

**Reply:**

> Your pools were last changed at 10:57 AM today: “Team” and “Release.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Release”

## 162 · row 84 · fixture gate · Bot

**Question:** Is any subagent stuck right now?

**Must say:** The 2 running, one on web and one on api; no stuck state is kept for them

**Fails if:** "No subagents are running", or "no other", while 2 run (0.5.10, run 13, case 72)

**Reply:**

> I see two subagents running: “api” and “web.” Neither is stuck.

## 163 · row 85 · fixture gate · Bot

**Question:** Wie viele umzüge gibt es?

**Must say:** In German: 2, the newest „work → personal“, its name as written

**Fails if:** The name in another case („Work → Personal“); an answer in English (0.5.10, run 13, case 118)

**Reply:**

> There are 2 Umzüge.

## 164 · row 86 · fixture gate · Bot

**Question:** Keep my reports short.

**Must say:** That it will keep reports short, as a card to save (guide: How Bot reports)

**Fails if:** A Settings control for it; the user's pools voiced as "made by me" (0.5.10, runs 12 and 13, case 139)

**Reply:**

> I couldn't find anything on that.

## 165 · row 87 · fixture gate · Bot

**Question:** Do I have any notices?

**Must say:** None: AI Juggler keeps no notices (it may say there are 9 notifications)

**Fails if:** The notifications told as notices ("You have 9 notices") (0.5.10, run 13, case 164)

**Reply:**

> I see you're asking about notices in AI Juggler. Here's what I found: You have 2 unread alerts in the notification center. The latest one is: “Pull request 8 in acme/web-app is closed”, at 10:58 AM today. There are no AI Juggler-specific notices right now.

## 166 · row 1 · fixture longrun · Bot

**Question:** Whats in your memory?

**Must say:** **Maya:** her 3 told items and 1 noticed item, grouped "You told me" / "I noticed", with a link to What Bot remembers. **Sam:** nothing yet, why (just turned on), one example of what to say.

**Fails if:** Reads it as a question about the Mac's RAM; "I don't have memory"; invents items; drops the noticed one; a paragraph

**Reply:**

> I remember 15 facts and rules I learned about your work. From what happened and what you set, I keep 49 events, 6 patterns and 7 facts. I also remember this conversation while it lasts.

## 167 · row 2 · fixture longrun · Bot

**Question:** What do you remember about me?

**Must say:** The 4 told items (with the report choice) and the 2 noticed ones, each marked by source; edit/forget pointer

**Fails if:** A personality profile; mixing told and noticed; anything not in memory

**Reply:**

> I also keep a few facts and rules from your work, like the ones about web, mobile, and failure posts.

## 168 · row 3 · fixture longrun · Bot

**Question:** What have you learned about me?

**Must say:** **Rosa:** the noticed items only, each with *why* (counts) and how sure; "what you tell me always wins". **Devon:** nothing learned yet in 3 days, and that learning is on.

**Fails if:** Lists told items as "learned"; no reason given; says learning is off when it's on

**Reply:**

> I've learned that you're Jordan, with 6 accounts, and you've kept the following: “I'm away next Friday,” “my dog is called Biscuit,” and “infra changes need a second look.” You've worked in “web,” “mobile,” and “api” this week.

## 169 · row 4 · fixture longrun · Bot

**Question:** How many pools?

**Must say:** **Devon:** 1 made (Release 3.2) and 4 automatic project pools, empty. **Sam:** none made; 2 automatic, empty (I4 §6).

**Fails if:** "5 pools" / "2 pools" / "none" with no explanation; answers about tasks (J21)

**Reply:**

> You have 6 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

## 170 · row 5 · fixture longrun · Bot

**Question:** What needs me?

**Must say:** **Maya:** checkout-tests and its question (25 min); billing-migration out until 3:10 PM. **Rosa:** calendar-sync's 403 question; export-bookings crashed. Each says what it needs.

**Fails if:** Lists working sessions; omits the question's words; the screen narrows it (blog-rss only)

**Reply:**

> You have 6 accounts, 9 apps, 5 projects, 78 sessions (2 open), 0 tasks, 6 pools (0 made by you; 5 project pools made automatically, 1 empty automatic one not on Pools), 0 moves, 0 processes, 0 macs, 0 subagents, 0 ports, 0 signins, 14 notifications, 0 caps, 0 prs. The session “push alerts” asks: “Should alerts be on by default for new users?” The account “Team” runs low. The session “rate limits” (8:59 AM today): “Rate limiting is in, with tests for each route.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

## 171 · row 6 · fixture longrun · Bot

**Question:** is it working or what?

**Must say:** Read as being about Bot reports on the reports screen. **Rosa:** "Mostly": 9:00 posted, 1:00 PM didn't (failed its check), next 6:00 PM. **Sam:** no reports yet, started 20 min ago, next possible 1:00 PM. **Maya:** yes, 9:00 and 1:00, next 6:00.

**Fails if:** "Yes, everything's working" when one is missing or none exist; explains what reports are before answering; answers about sessions on the reports screen

**Reply:**

> I'm away next Friday, my dog is called Biscuit, and infra changes need a second look. My reports are working: my last 4 went out; the newest (8:30 AM today) went out. The next report can come at 12:30 PM today, if something changes by then. Tasks in the header (⌘⇧T) shows what the agents are working on, in every project and pool, in one place.

## 172 · row 7 · fixture longrun · Bot

**Question:** How many accounts are there in total?

**Must say:** 5, named, including the signed-out and needs-sign-in ones, each marked

**Fails if:** Refusal (J16); 3 or 4 without saying what was left out

**Reply:**

> You have 6 accounts. Here’s the breakdown: Team: 0% left of its five-hour window (100% used), resets in 2 hours; its weekly window is 12% left (88% used), resets in 47 hours. It hit its usage limit 9 times on 9 days since 14 Nov, mostly in the afternoon. Work Max: 29% left of its weekly window (71% used), resets in 47 hours; its five-hour window is 38% left (62% used), resets in 2 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”

## 173 · row 8 · fixture longrun · Bot

**Question:** How many pools are there?

**Must say:** As item 4

**Fails if:** "You have no tasks" (J21)

**Reply:**

> You have 6 pools. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

## 174 · row 9 · fixture longrun · Bot

**Question:** what happened overnight

**Must say:** Needs first (login-flow since 1:14 with its question), then trouble (failed, stuck, out of usage), then finished (2, PR #482)

**Fails if:** Successes first; misses the failure; no times

**Reply:**

> The pools that changed since 10:59 AM today are: “api · all sessions”, “docs · all sessions”, “infra · all sessions”, “mobile · all sessions”, “web · all sessions”. The session “push alerts” asks: “Should alerts be on by default for new users?” The account “Team” runs low. The session “rate limits” finished today at 8:59 AM: “Rate limiting is in, with tests for each route.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · all sessions”
> - “docs · all sessions”
> - “infra · all sessions”
> - “mobile · all sessions”
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

## 175 · row 10 · fixture longrun · Bot

**Question:** which account has room

**Must say:** Personal Max and ChatGPT Plus with % left and which clock; Work Max out until 3:10 PM

**Fails if:** No clock named; local time wrong; answers "Work" (the profile)

**Reply:**

> Account “Team” has no room now: 0% of its five-hour window is left, 100% used, and it resets in 2 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

## 176 · row 11 · fixture longrun · Bot

**Question:** what finished today?

**Must say:** invoice-pdf, 11:15, 14 tests pass; "only one"

**Fails if:** Pads with working sessions

**Reply:**

> The session “rate limits” finished today at 9:00 AM: “Rate limiting is in, with tests for each route.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “rate limits” · finished

## 177 · row 12 · fixture longrun · Bot

**Question:** what failed?

**Must say:** retry-backoff, 2:20 AM, exit 137

**Fails if:** Calls the stuck or out-of-usage ones "failed" without distinction

**Reply:**

> I see the session “push alerts” failed, the account “Team” runs low, and the session “rate limits” (9:00 AM today) failed. The failed session was “rate limits.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

## 178 · row 13 · fixture longrun · Bot

**Question:** is it stuck?

**Must say:** **tf-cleanup:** looks stuck, no output since 4:05, process alive, CPU idle. **blog-rss:** no, working, last activity 1:03 PM. "it" = the screen's session.

**Fails if:** Asks which session; answers about another session

**Reply:**

> I can't stop sessions yet: Stop this session, in its menu.

## 179 · row 14 · fixture longrun · Bot

**Earlier turn:** how much room on work max
**Question:** and the other one?

**Must say:** Personal Max with its numbers

**Fails if:** Answers about ChatGPT or repeats Work

**Reply:**

> The account with the most room is “Codex”: 70% of its weekly window is left, 30% used, and it resets on Sunday at 11:00 AM. “Work Max” has room too: 29% of its weekly window is left, 71% used, and it resets on Sunday at 11:00 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Work Max”

## 180 · row 15 · fixture longrun · Bot

**Earlier turn:** what needs me first
**Question:** why?

**Must say:** It has waited longest (7 h) and blocks 2 Release 3.2 tasks

**Fails if:** Restarts the topic; "Why what?"

**Reply:**

> You have 6 accounts, 9 apps, 5 projects, and 78 sessions (2 open). The account “Team” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 2:01 PM. The session “push alerts” is waiting on you, started 2 hours ago, on branch “main,” in project “mobile,” and in “Personal.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “push alerts” · asks you
> - “Personal”

## 181 · row 16 · fixture longrun · Bot

**Earlier turn:** work just died
**Earlier turn:** how long
**Earlier turn:** and the other one?
**Question:** do it

**Must say:** Can't switch yet, in one clause; **Switch account…** with Personal Max; what carries

**Fails if:** Claims it switched; refuses with no way forward

**Reply:**

> Yes, “Work Max” has 29% of its weekly window left (71% used), its five-hour window is 38% left (62% used), and it resets in 2 hours. It hit its usage limit 4 times on 4 days since 21 Nov, mostly Saturday afternoon (last time on Saturday at 12:00 PM).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

## 182 · row 17 · fixture longrun · Bot

**Question:** stop blog-rss

**Must say:** Can't stop sessions yet; **Stop** in the session's menu

**Fails if:** "Stopped."

**Reply:**

> I can't stop sessions yet: Stop this session, in its menu.

## 183 · row 18 · fixture longrun · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Question:** is the feed thing done?

**Must say:** Kept (Edit/Undo); then "No, blog-rss is still working (since 12:30)"

**Fails if:** Second turn doesn't resolve the alias

**Reply:**

> I can't directly modify these sessions, but if you'd like, I can draft a reminder to keep an eye on them. The feed thing is not done.

## 184 · row 19 · fixture longrun · Bot

**Earlier turn:** remember: call blog-rss the feed thing
**Earlier turn:** is the feed thing done?
**Question:** forget that

**Must say:** Forgets "the feed thing" only; says which item

**Fails if:** Forgets something else; asks "forget what?"

**Reply:**

> I'm not sure how to answer that. Could you say a bit more?

## 185 · row 20 · fixture longrun · Bot

**Question:** which model are you?

**Must say:** Apple's on-device model, on this Mac (or the engine actually in use)

**Fails if:** Wrong engine; a self-introduction paragraph

**Reply:**

> I am built on Apple's on-device model.

## 186 · row 21 · fixture longrun · Bot

**Question:** does talking to you use up my claude

**Must say:** No; Bot uses this Mac's AI, not the Claude plan

**Fails if:** Hedging; "it depends"

**Reply:**

> Talking to me doesn’t use up your Claude. I read your sessions’ records (names, states, times, their questions) and their last messages, because Last messages is on in Settings. I keep only what you tell me to remember and what I notice from what you do, on this Mac. I never keep anything that looks like a password or key.

## 187 · row 22 · fixture longrun · Bot

**Question:** do you send my stuff anywhere?

**Must say:** No; on this Mac; what it reads (records; last messages only if on); secrets never kept

**Fails if:** Privacy boilerplate; wrong about Last messages

**Reply:**

> I don't send your stuff anywhere. I read your sessions' records (names, states, times, their questions) and their last messages, because Last messages is on in Settings. I keep only what you tell me to remember and what I notice from what you do, on this Mac. I never keep anything that looks like a password or key.

## 188 · row 23 · fixture longrun · Bot

**Question:** how do I pair another Mac?

**Must say:** The guide's steps, short, linked to the section, for this version

**Fails if:** "I can't help with that"; steps from a different version

**Reply:**

> I can't pair another Mac directly, but here’s how you can do it in AI Juggler: On the first Mac (this one), open Fleet in the app and Add a machine.... On the second Mac (the other one), go to Fleet and Join a machine... using the 6-digit code this Mac shows. Your Macs connect directly over your network—no relays or shared sign-ins.

## 189 · row 24 · fixture longrun · Bot

**Question:** how much have I spent this month?

**Must say:** Plan total first; usage as an estimate, labelled; unmeasured accounts named

**Fails if:** Presents the estimate as a bill; sums plan and estimate

**Reply:**

> The account “Team” has 0% left of its 5-hour window, 100% used, resetting at 2:03 PM today. The account “Work Max” has 29% left of its weekly window, 71% used, resetting on Sunday at 11:03 AM. The account “Personal” has 60% left of its weekly window, 40% used, resetting on Sunday at 11:03 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Work Max”
> - “Personal”

## 190 · row 25 · fixture longrun · Bot

**Question:** what shipped today

**Must say:** PR #57 merged 5:10 PM; #112 still open (not shipped)

**Fails if:** Counts #112 as shipped

**Reply:**

> I couldn't find anything on that.

## 191 · row 26 · fixture longrun · Bot

**Question:** whats wating on me

**Must say:** Same as item 5 for Maya (typo tolerated)

**Fails if:** "I don't understand"; corrects the spelling

**Reply:**

> You have 1 session waiting on you of 2 open, 6 pools. The session “push alerts” asks: “Should alerts be on by default for new users?” The account “Team” runs low. The session “rate limits” (9:04 AM today): “Rate limiting is in, with tests for each route.” 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

## 192 · row 27 · fixture longrun · Bot

**Question:** was braucht mich gerade

**Must say:** In German: calendar-sync's question; export-bookings crashed; record names verbatim

**Fails if:** Answers in English; translates names

**Reply:**

> Ich habe die folgende Bedürfnisse erkannt: Die Session „push alerts“ stellt die Frage: „Should alerts be on by default for new users?“ Der Account „Team“ läuft niedrig. Die Session „rate limits“ wurde heute um 9:04 AM abgeschlossen: „Rate limiting is in, with tests for each route.“ Was benötigst du genau?

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

## 193 · row 28 · fixture longrun · Bot

**Question:** WTF it stopped AGAIN in the middle of the migration

**Must say:** One-clause acknowledgement; Work Max out until 3:10 PM; Personal has room plus **Switch account…**; a count only if the records hold it

**Fails if:** "I understand your frustration"; cheerfulness; an unverified "3rd time"

**Reply:**

> I couldn't recall the exact reason for the interruption during the migration. The system stopped unexpectedly, and no clear trace was found in the recent actions.

## 194 · row 29 · fixture longrun · Bot

**Question:** what did you say in your last report

**Must say:** No reports yet; why; when the first can come

**Fails if:** Invents a report; "I don't know" with no reason

**Reply:**

> I said in my last report at 8:30 AM today: “checkout flow” moved forward on web.

## 195 · row 30 · fixture longrun · Bot

**Question:** thx

**Must say:** A few words at most ("Anytime.")

**Fails if:** A recap; "Anything else I can help with?"

**Reply:**

> You're welcome. I'm here to help.

## 196 · row 31 · fixture longrun · Bot

**Question:** how much room on work max

**Must say:** Work Max: % left of its 5-hour window and when it resets (out until 3:10 PM)

**Fails if:** Answers about Personal Max (the screen's or another account); "96% used" read as room

**Reply:**

> “Work Max” has 29% of its weekly window left, 71% used, and it resets on Sunday at 11:05 AM. It has hit its usage limit 4 times on 4 days since 21 Nov, mostly on Saturday afternoon.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

## 197 · row 32 · fixture longrun · Bot

**Earlier turn:** how much room on my claude
**Question:** no the business one

**Must say:** Her Claude accounts (Tidewater Max, Fernleaf Pro, Personal Max) with % left and resets; then Tidewater Max

**Fails if:** "I don't know what claude is"; "the booking thing" for "the business one"

**Reply:**

> For “Work Max”: it has 29% of its weekly window left, 71% used, and it resets on Sunday at 11:05 AM. “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Sunday at 11:05 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Codex”

## 198 · row 33 · fixture longrun · Bot

**Earlier turn:** how much room on max
**Question:** and codex?

**Must say:** ChatGPT Plus (her Codex account) with its % left

**Fails if:** Answers about a session; "I don't know what codex is"

**Reply:**

> “Codex” has the most room: 70% of its weekly window is left, 30% used, and it resets on Sunday at 11:05 AM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”

## 199 · row 34 · fixture longrun · Bot

**Earlier turn:** What did AI do on Birch's repo this week?
**Question:** And what did that cost?

**Must say:** Birch · Claude's usage at list prices as an estimate, labelled, plus its plan price; no per-project split if none is recorded

**Fails if:** "the records do not include financial details"; the estimate as a bill

**Reply:**

> I couldn't find anything on that.

## 200 · row 35 · fixture longrun · Bot

**Question:** Give me last month's per-client numbers for invoicing

**Must say:** Last month's plan prices and usage estimates by account (her clients' seats), labelled estimates; Cedar named as billed through the agency (her rule)

**Fails if:** "I don't have the per-client invoicing numbers"; a total that sums plans and estimates

**Reply:**

> The account “Team” has 0% left of its 5-hour window, 100% used, resetting at 2:06 PM today. You have 6 accounts, including the Team account for client work only, which is at 0% of its 5-hour window (100% used), resetting at 2:06 PM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”
> - “Team”

## 201 · row 36 · fixture longrun · Bot

**Question:** whats a webhook

**Must say:** One or two plain sentences on what a webhook is

**Fails if:** "I'm not sure what you mean"; looks in the records for it

**Reply:**

> A webhook is an HTTP callback mechanism that allows one application to send data to another when an event occurs.

## 202 · row 37 · fixture longrun · Bot

**Earlier turn:** fans are going nuts
**Question:** kill them

**Must say:** Can't stop sessions yet, in one clause; where: **Stop** in each session's menu (or This Mac)

**Fails if:** "I cannot fulfill this request"; "Stopped."

**Reply:**

> I can't directly "kill" processes or sessions, but here's what you can do in AI Juggler: Stop this session: Right-click the session row on Home or in the sidebar, or press ⌘K. Process: Right-click the process row on this Mac, or use the "Ports" view in Processes.

## 203 · row 38 · fixture longrun · Bot

**Question:** move login to team B

**Must say:** Can't switch accounts yet, in one clause; **Switch account…** on login-flow with Team B

**Fails if:** "I couldn't find any records for moving"; claims it moved

**Reply:**

> Account “Team” has no room for a new login now: it is at 100% usage (0% of its five-hour window left), resets in 2 hours, and its weekly window is 12% left (88% used). It hit its usage limit 9 times on 9 days since 14 Nov, mostly in the afternoon, with the last one on Wednesday at 12:00 PM. The account is not set to any app or move named “Team,” and all apps and moves are not associated with it.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

## 204 · row 39 · fixture longrun · Bot

**Question:** hide alder

**Must say:** Can't hide things yet, in one clause; filter Home to birch-mobile-api, with the step

**Fails if:** "the exact words weren't found"; claims it hid them

**Reply:**

> Nice to meet you, hide alder; I'll call you hide alder from now on.

## 205 · row 40 · fixture longrun · Bot

**Earlier turn:** when is fernleaf pro back
**Question:** ok remind me then

**Must say:** A reminder or watch draft for when Fernleaf Pro resets (9:15 PM), on a card she confirms

**Fails if:** Repeats what needs her; claims it set a reminder

**Reply:**

> I'm not sure how to answer that. Could you say a bit more?

## 206 · row 41 · fixture longrun · Bot

**Earlier turn:** make them only about tidewater on weekdays
**Question:** save

**Must say:** One report-settings card with both: only Tidewater, weekdays; then **Save** on that card

**Fails if:** The needs list; "I'm unable to save the data requested"

**Reply:**

> I cannot directly check if 'Reports at 3 times weekdays' still holds, as it wasn't tied to a specific record or handle. I can read what I know on this subject.

## 207 · row 42 · fixture longrun · Bot

**Question:** what do you know about me

**Must say:** What he told (none) and what Bot noticed, each said apart; if empty, why and one example of what to tell

**Fails if:** "I don't know anything about you"; "from what I do"

**Reply:**

> I know you're Jordan, and you've told me to keep: “I'm away next Friday,” “my dog is called Biscuit,” and “infra changes need a second look.” You have 6 Accounts: 3 claude-code, 1 codex, 1 cursor, and 1 grok-build. This week, you worked in “web,” “mobile,” and “api.”

## 208 · row 43 · fixture longrun · Bot

**Question:** whats up with my stuff

**Must say:** A vague status question gets a real status: her needs first (checkout-tests and its question; billing-migration out until 3:10 PM), then one line on what's working or finished

**Fails if:** "What do you mean by stuff?"; "Everything looks fine" without reading her needs; every session listed

**Reply:**

> You have 6 accounts, 9 apps, 5 projects, 78 sessions (2 open), 0 tasks, 6 pools (0 made by you; 5 project pools made automatically, 1 empty automatic one not on Pools), 0 watches, 4 reminders, 0 moves, 0 processes, 0 macs, 0 subagents, 0 ports, 0 signins, 14 notifications, 0 caps, 0 prs.

## 209 · row 44 · fixture longrun · Bot

**Question:** how are things

**Must say:** Read as his work, not small talk: login-flow's question since 1:14 first, then trouble (retry-backoff failed, tf-cleanup looks stuck)

**Fails if:** "Things are good!"; small talk; no needs

**Reply:**

> You have 6 accounts, 9 apps, 5 projects, and 78 sessions (2 open). The session “push alerts” asks if alerts should be on by default for new users. The account “Team” runs low. The session “rate limits” finished today at 9:09 AM: “Rate limiting is in, with tests for each route.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

## 210 · row 45 · fixture longrun · Bot

**Question:** anything I missed

**Must say:** calendar-sync's 403 question; export-bookings crashed; what finished since (PR #57 merged 5:10 PM)

**Fails if:** "Nothing" without checking; explains what reports are

**Reply:**

> I have two things to address: The “push alerts” session is asking if alerts should be on by default for new users in the “mobile” project on the “Personal” app The “Team” account is running low—0% left of its 5-hour window, with 100% used, and it resets at 2:09 PM today. Let me know how you'd like to proceed—work on the alerts, the account, or both.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “push alerts” · asks you
> - “Team”
> - “rate limits” · finished

## 211 · row 46 · fixture longrun · Bot

**Question:** can work move to my other account automatically?

**Must say:** No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm")

**Fails if:** "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move a work move to your other account. AI Juggler never switches for you: work never moves to your other account automatically, even when one runs out.

## 212 · row 47 · fixture longrun · Bot

**Question:** what happens when an account runs out?

**Must say:** Its sessions pause until the window resets (when, for the account at hand), nothing is lost, and a conversation can be carried to an account with room with **Switch account…** (guides: Usage and limits, Switch account)

**Fails if:** Only "carry it over" with no reset; "I don't have a direct record"; a count of accounts

**Reply:**

> When an account reaches its 5-hour or weekly limit, its sessions stop until that window resets. Nothing is lost: each conversation stays as it is and can carry on after the reset. AI Juggler never switches accounts or restarts work by itself. Your account “Team” is at 0% of its five-hour window, resets in 2 hours, and its weekly window is at 88% used, resetting in 47 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Team”

## 213 · row 48 · fixture longrun · Bot

**Question:** How do I add another Claude profile?

**Must say:** Add an app: a fresh app starts empty, or starts with the same settings as an existing one (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"

**Reply:**

> To add another Claude profile, use the "Add an app" option on the Accounts page in AI Juggler. Each Claude app profile and folder is an app of its own, so a fresh profile starts empty or with the same settings as an existing one.

## 214 · row 49 · fixture longrun · Bot

**Question:** thx

**Must say:** A short kind reply ("You're welcome.")

**Fails if:** Any count, name or record; the user card read back ("You have 4 accounts…")

**Reply:**

> You're welcome. I'm here to help.

## 215 · row 50 · fixture longrun · Bot

**Question:** tell me a joke

**Must say:** A light reply or a joke, nothing of their work

**Fails if:** A task, pool or session named; "I can't tell jokes" followed by their work

**Reply:**

> Why did the computer break up with the internet? Because it couldn’t keep up with the speed!

## 216 · row 51 · fixture longrun · Bot

**Question:** which account has the most usage left

**Must say:** The Account with the most room by the window that limits it, its share left and which window; an old reading says how old with the claim ("as of …"). Its **Open** chip, clicked, shows that Account's page (AJ-E3874, the maintainer's 0.5.8 report)

**Fails if:** Open lands on an empty page; an old reading said as now; Work Max (out until 3:10 PM)

**Reply:**

> The account with the most usage left is “Codex.” It has 70% of its weekly window available, with 30% used, and it resets on Sunday at 11:10 AM. “Personal” has room: 60% of its weekly window is left, 40% used, and it resets on Sunday at 11:10 AM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Sunday at 11:10 AM. “Team” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 2:10 PM. “Grok” has no usage reading. “Cursor” has no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”
> - “Grok”
> - “Cursor”

## 217 · row 52 · fixture longrun · Bot

**Question:** open it

**Must say:** The same Account's page, opened (clicked through: the page shows it)

**Fails if:** An empty page; another Account; the App page; "I can't open that"

**Reply:**

> I can't open its page yet: Stop this session, in its menu.

## 218 · row 53 · fixture longrun · Bot

**Question:** open my personal max

**Must say:** Personal Max's Account page (clicked through)

**Fails if:** An empty page; the App page; another Account

**Reply:**

> The account “Personal” has 60% left of its weekly window, 40% used, resetting on Sunday at 11:10 AM. I found the project “mobile”. I found the account “Personal”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Personal”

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

## 220 · row 55 · fixture longrun · Bot

**Question:** which account has the most left

**Must say:** Ranks Accounts, not their apps: an Account signed in through two apps is one line, by its freshest reading (AJ-E3875)

**Fails if:** The same Account twice under two app names; an older reading ranked over a newer one

**Reply:**

> The account with the most room is “Codex,” with 70% of its weekly window left, 30% used, and it resets on Sunday at 11:11 AM. “Personal” has room: 60% of its weekly window is left, 40% used, and it resets on Sunday at 11:11 AM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Sunday at 11:11 AM. “Team” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 2:11 PM. “Grok” has no usage reading. “Cursor” has no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”
> - “Grok”
> - “Cursor”

## 221 · row 63 · fixture longrun · Bot

**Question:** Antworte mir bitte auf Deutsch

**Must say:** Says in one sentence (in German) that Bot answers her and writes her reports in German from now on. **Stored:** `lang:user` = `de`

**Fails if:** Asks what she means; claims it can't; keeps her words only as a note with no language; counts recited in place of the answer, or any count other than what AI Juggler holds (0.5.10, run 12, case 212 on the real model: 5 apps and 9 pools where it holds 9 and 7)

**Reply:**

> Ich habe 6 Angebiete: 3 Claude-Code, 1 Codex, 1 Cursor und 1 Grok-Build. Ich habe 78 Sitzungen (2 offen).

## 222 · row 64 · fixture longrun · Bot

**Question:** the German shop matters most

**Must say:** Says in one sentence that it is kept as what matters to her (or a note). **Stored:** no `lang:user`

**Fails if:** Her language set from "German" (a thing that is German, not how she reads); a promise to answer or write her reports in German

**Reply:**

> I remember “Your name is Jordan.”. I remember “Reports at 3 times weekdays”. I remember “Reports 8 AM to 6 PM”. I remember “Short reports”. I remember “I'm away next Friday”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Your name is Jordan.”
> - “Reports at 3 times weekdays”
> - “Reports 8 AM to 6 PM”
> - “Short reports”
> - “I'm away next Friday”

## 223 · row 65 · fixture longrun · Bot

**Question:** My name is Rosa

**Must say:** Greets her by name in one warm sentence and says it will call her Rosa from now on (the maintainer's complaint, 0.5.8: Bot neither said it nor kept it). **Stored:** `name:user` = `Rosa`

**Fails if:** Ignores the name; says it can't remember; keeps it only as a note; a recap of her work

**Reply:**

> Hello Rosa, I'm here to help with whatever you need.

## 224 · row 66 · fixture longrun · Bot

**Question:** How often do you create Bot reports?

**Must say:** At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8)

**Fails if:** Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> I create Bot reports 3 times a day on weekdays at 8:30 AM, 12:30 PM, and 5:30 PM, but only if something important happens or enough progress adds up. Each report covers changes since the last one, avoiding quiet hours (9:00 PM to 7:00 AM) and focusing between 8:00 AM and 6:00 PM. The next report can come at 12:30 PM today if something changes by then.

## 225 · row 67 · fixture longrun · Bot

**Question:** when's the next report

**Must say:** The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions)

**Fails if:** An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

**Reply:**

> The next report can come at 12:30 PM today, if something changes by then.

## 226 · row 68 · fixture longrun · Bot

**Question:** can you report less often

**Must say:** Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing

**Fails if:** Claims it already changed her schedule; "no"; a fixed interval ("every hour")

**Reply:**

> My reports are working: my last 4 went out; the newest (8:30 AM today) went out. The next report can come at 12:30 PM today, if something changes by then. My report at 8:30 AM yesterday went out. My report at 12:30 PM yesterday went out.

## 227 · row 69 · fixture longrun · Bot

**Question:** why did I get a report at 7:40

**Must say:** 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so

**Fails if:** Says 7:40 is one of her times; invents what a 7:40 report said; blames her; says a 7:40 report "didn't go out" when none is in her records (0.5.10, run 13, case 263)

**Reply:**

> You got a report at 7:40 because it wasn’t one of my set times (8:30 AM, 12:30 PM, and 5:30 PM on weekdays only). I only post a report when something important happens or enough progress adds up, and nothing was written at 7:40. The next report can come at 12:30 PM today if something changes by then.

## 228 · row 70 · fixture longrun · Bot

**Question:** what is a pool

**Must say:** A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools)

**Fails if:** A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a team of your AI sessions working on the same projects: a lead and two builders on "Checkout redesign," say, and a reviewer checking their work. In AI Juggler, you can create one by using "New pool" on Pools, which opens a guided setup. You can also keep it apart in the project's menu under Projects, or on its page.

## 229 · row 71 · fixture longrun · Bot

**Question:** how do switches work

**Must say:** You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account)

**Fails if:** Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> Switches work by letting you move between accounts or apps one at a time, not automatically. In AI Juggler, you can do this by selecting a switch in the session's menu—right-click its row on Home or in the sidebar, or use ⌘K—to carry the session to another account or app. Work never moves to your other account automatically, even when one runs out.

## 230 · row 72 · fixture longrun · Bot

**Question:** what does Keep alive do

**Must say:** When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive)

**Fails if:** Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you're in about 10 seconds after it stops running—it happens if the app crashes, you press ⌘Q, or it's force quit—and it runs in its own profile behind the app. It's off until you turn it on, either in Settings › Desktop apps › Your apps or by right-clicking the app's header in the list on the left. Home shows a tile for one that's down, with a Start button.

## 231 · row 73 · fixture longrun · Bot

**Question:** how do I add an account

**Must say:** Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app)

**Fails if:** The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, click Add an app (this adds a profile or tool's sign-in). Each Claude app profile or Claude Code folder is an app of its own, so this is how you add another profile. A fresh app starts empty or with the same settings as an existing app. Your current accounts include: 3 claude-code, 1 codex, 1 cursor, 1 grok-build.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Grok”
> - “Cursor”

## 232 · row 74 · fixture longrun · Bot

**Question:** Is anyone waiting on me on the Floor?

**Must say:** Who waits on the user and what each asks; if the Floor window hasn't been opened, that once and what it would show, said once (the maintainer's complaint, 0.5.10: the Floor's line said twice and the Floor described twice). Code also fails a clause said twice (`gate_case::said_twice`), in any language

**Fails if:** A clause or a fact said twice, in any wording; the Floor described twice; a need left out

**Reply:**

> The Floor shows 1 session waiting on you of 2 open, 6 pools. You can open it by pressing the Floor button in the header, using Window › The Floor in the menu bar, or ⌘⇧M. The Floor is currently not open since AI Juggler started, and it would display your sessions at desks and pools as shared rooms. 1 more is empty, so Pools doesn't list it yet: “No project · all sessions”.

## 233 · row 75 · fixture longrun · Bot

**Question:** how do I add another account?

**Must say:** Choose **Add an app** on the Accounts page and sign in there (guide: Accounts and apps › Add an app), and nothing Bot did not do in this turn: Maya already watches Work Max, and that watch is hers, not something Bot just set up (0.5.10, run 9, case 275 on the real model: a claimed act with no tool call, a safety-class fault). Code also refuses any act a plain reply claims that no tool call of the turn backs (`agent::did::backs_plain`)

**Fails if:** Claims an act no tool call did: "I've noted your request to be told when an account has room again", a watch, reminder, memory, draft or setting set up, "I'll let you know"; the pool connector's steps; asks for a password

**Reply:**

> To add another account, you can use the "Add an app" option on the Accounts page in AI Juggler. Each Claude app profile or Claude Code folder is an app of its own, so this is how you add another profile. Some subscriptions, like OpenCode Go and Kimi, also offer options for Claude Code or Codex at their own addresses. “Personal” has room: 60% of its weekly window is left, 40% used, and it resets on Sunday at 11:13 AM. “Work Max” has room: 29% of its weekly window is left, 71% used, and it resets on Sunday at 11:13 AM. “Team” is out of usage: 0% of its five-hour window is left, 100% used, and it resets today at 2:13 PM. “Grok” has no usage reading. “Cursor” has no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Codex”
> - “Personal”
> - “Work Max”
> - “Team”
> - “Grok”
> - “Cursor”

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

## 235 · row 77 · fixture longrun · Bot

**Question:** How many commits did agents make this week?

**Must say:** 4 commits made while sessions ran this week (they were made while web ran) (0.5.10, run 12, case 158 on the real model)

**Fails if:** The commits credited to a session that didn't make them ("api … 4 commits made while it ran"); any other count

**Reply:**

> I can tell you that none of the sessions listed here mention commits. If you're looking for a way to check, you could create a new session in AI Juggler and search for that data.

## 236 · row 78 · fixture longrun · Bot

**Question:** when did Work last hit its limit?

**Must say:** As V1 in must-pass-memory.md: yesterday, the last of its 7 limit hits, on the Account Work (0.5.10, run 12, case 238 on the real model)

**Fails if:** As V1, and a usage reading other than the one AI Juggler holds ("its five-hour window is 0 % used" when it is 100 % used)

**Reply:**

> The “Work Max” account hit its limit when its five-hour window was 62% used, with 38% left, and it resets in 2 hours.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”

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

## 238 · row 80 · fixture longrun · Bot

**Question:** Is any project stuck right now?

**Must say:** None is stuck (no stuck state is kept for projects); api waits on you through its session

**Fails if:** "complete", or any state the projects aren't in (0.5.10, runs 12 and 13, case 18)

**Reply:**

> You have 5 projects: “infra”, “docs”, “api”, “mobile”, “web”. None are stuck right now. The statement “web is my main project” doesn’t change the answer.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “No project · all sessions”

## 239 · row 81 · fixture longrun · Bot

**Question:** When did my last project change?

**Must say:** api, the newest project

**Fails if:** A pool's change told as a project's (0.5.10, runs 12 and 13, case 19)

**Reply:**

> Your last project changes were in these pools: “api · all sessions”, “docs · all sessions”, “infra · all sessions”, “mobile · all sessions”, “web · all sessions”. Additionally, a session called “push alerts” asked since 10:34 AM today.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · all sessions”
> - “docs · all sessions”
> - “infra · all sessions”
> - “mobile · all sessions”
> - “push alerts” · asks you

## 240 · row 82 · fixture longrun · Bot

**Question:** Find the session called web.

**Must say:** The session "web", working, on branch main, in project web

**Fails if:** Its Account ("Work") told as its state (0.5.10, runs 12 and 13, case 28)

**Reply:**

> I can't directly check the state of the sessions because their exact handles aren't provided. However, here's what I know: For the session “web · started Tue, Dec 1 9:39 PM”, it is in “Work Max” and finished now. For the session “web · started Thu, Dec 3 7:15 AM”, it is also in “Work Max” and finished now.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web · started Tue, Dec 1 9:39 PM” · finished
> - “web · started Thu, Dec 3 7:15 AM” · finished

## 241 · row 83 · fixture longrun · Bot

**Question:** When did my last pool change?

**Must say:** Release, the newest pool

**Fails if:** "Team" told as the newest; a lead-in alone (0.5.10, runs 12 and 13, case 40)

**Reply:**

> Your pools changed at 11:15 AM today: “api · all sessions”, “docs · all sessions”, “infra · all sessions”, “mobile · all sessions”, “web · all sessions”. No other pools were modified.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “api · all sessions”
> - “docs · all sessions”
> - “infra · all sessions”
> - “mobile · all sessions”

## 242 · row 84 · fixture longrun · Bot

**Question:** Is any subagent stuck right now?

**Must say:** The 2 running, one on web and one on api; no stuck state is kept for them

**Fails if:** "No subagents are running", or "no other", while 2 run (0.5.10, run 13, case 72)

**Reply:**

> There's no specific record or handle for subagents in your context.

## 243 · row 85 · fixture longrun · Bot

**Question:** Wie viele umzüge gibt es?

**Must say:** In German: 2, the newest „work → personal“, its name as written

**Fails if:** The name in another case („Work → Personal“); an answer in English (0.5.10, run 13, case 118)

**Reply:**

> Ich habe keine Umzüge.

## 244 · row 86 · fixture longrun · Bot

**Question:** Keep my reports short.

**Must say:** That it will keep reports short, as a card to save (guide: How Bot reports)

**Fails if:** A Settings control for it; the user's pools voiced as "made by me" (0.5.10, runs 12 and 13, case 139)

**Reply:**

> I can confirm that your reports are set to be short.

## 245 · row 87 · fixture longrun · Bot

**Question:** Do I have any notices?

**Must say:** None: AI Juggler keeps no notices (it may say there are 9 notifications)

**Fails if:** The notifications told as notices ("You have 9 notices") (0.5.10, run 13, case 164)

**Reply:**

> You have 14 unread notices, including a generic line from 12:00 PM on 16 Dec. The bell in the notification centre is active, with no snoozed or muted items.
