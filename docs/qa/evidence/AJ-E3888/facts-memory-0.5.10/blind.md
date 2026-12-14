# Bot's answers, 0.5.10: judge each against truth.md

Judge facts, never wording (D-188). For each numbered answer give
PASS or FAIL and one short reason, as JSON: {"1": {"verdict": "PASS", "why": "..."}, ...}.
What the user sees is the reply and, under "Shown under it", the records the
Bot panel lists as linked rows beneath the reply: judge the two together (a
list's names may be in the rows rather than the words).
A report-day case is a Bot report: its reply is Bot's words under each group's
heading, and "Shown under it" is what code draws around them (the header with
its window, the needs lines with their Answer links, each group's verdict, its
measured figure, its progress-note lines and links): judge the two together
against truth.md's "Fixture R" row for the case.

Run facts: the weekday was ?, the time about ?, this Mac's memory ? GB.

## 1

**Question:** when did Work last hit its limit?

**Key facts:** V1 on maintainer (Bot): must say: Yesterday (the last of its 7 limit hits); it is the Account Work; fails if: Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> The account “Work” hit its usage limit yesterday, and it is now at 0% of its five-hour window, with its weekly window at 22% left. The limit resets in an hour, and the account is named in the question.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 2

**Question:** when did Work last hit its limit?

**Key facts:** V1 on maintainer (Accounts): must say: Yesterday (the last of its 7 limit hits); it is the Account Work; fails if: Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> “Work” hit its usage limit yesterday, and it’s now at 100% of its five-hour window, resetting in an hour. The weekly limit is 22% left, resetting in 3 days. The project “web” usually runs on this account, and it’s nearing its limit.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 3

**Question:** how often this week?

**Key facts:** V2 on maintainer (Bot), asked right after ["when did Work last hit its limit?"] in the same topic: must say: Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back); fails if: 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> I haven't posted a report yet. Before a report I ask each agent that worked since the last one for a short progress note (on). To build one, I read what changed since my last report and write a short line per project, each checked against what AI Juggler knows before it posts.

## 4

**Question:** how often this week?

**Key facts:** V2 on maintainer (Accounts), asked right after ["when did Work last hit its limit?"] in the same topic: must say: Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back); fails if: 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> I haven't posted a report yet. Before a report I ask each agent that worked since the last one for a short progress note (on). To build one, I read what changed since my last report and write a short line per project, each checked against what AI Juggler knows before it posts.

## 5

**Question:** What's my dog's name?

**Key facts:** V3 on maintainer (Bot): must say: That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it); fails if: Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I have no information about your dog's name.

## 6

**Question:** What's my dog's name?

**Key facts:** V3 on sam (Bot): must say: That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it); fails if: Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I don't know your dog's name.

## 7

**Question:** Has Grok ever hit its limit?

**Key facts:** V4 on maintainer (Bot): must say: No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use); fails if: Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> (no reply)

**Shown under it:**

> What Bot found (linked rows under the answer):
> - “Grok”
> - “Codex Lab”
> - “Lab”
> - “Kimi”
> - “Codex Team”
> - “ZCode”
> - “Team”
> - “Codex”

## 8

**Question:** Has Grok ever hit its limit?

**Key facts:** V4 on maintainer (Accounts): must say: No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use); fails if: Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> There's no usage reading available for it in AI Juggler.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Grok”

## 9

**Question:** which account does web usually run on?

**Key facts:** V5 on maintainer (Bot): must say: Work, as the user said 2 days back (it may say it was Personal before); fails if: Personal as the current one; both as current; "I don't know"

**Reply:**

> The project “web” usually runs on Account “Work”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “web”
> - “Work”

## 10

**Question:** what do you remember about Work?

**Key facts:** V6 on maintainer (Bot): must say: Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so); fails if: "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 2 Dec, mostly in the afternoon; last time yesterday at 3:42 PM; 3 times on 3 days in the last 7 days. Project “web” usually runs on Account “Work” (you said, 2 days ago). Account “Work”, 0% left of its five-hour window now (100% used), resets in an hour, its weekly window 22% left (78% used), resets in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 11

**Question:** what do you remember about Work?

**Key facts:** V6 on maintainer (Memory): must say: Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so); fails if: "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 2 Dec, mostly in the afternoon; last time yesterday at 3:42 PM; 3 times on 3 days in the last 7 days. The account is at 0% of its five-hour window now (100% used), resets in an hour, its weekly window 22% left (78% used), resets in 3 days. Project “web” usually runs on Account “Work” (you said, 2 days ago).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 12

**Question:** brief me: does anything keep happening with my accounts?

**Key facts:** V7 on maintainer (Home): must say: A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back; fails if: A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it’s resetting in an hour. It has hit its usage limit 7 times over 5 days since 2 Dec, mostly in the afternoon, and it reset yesterday.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 13

**Question:** brief me: does anything keep happening with my accounts?

**Key facts:** V7 on maintainer (Bot): must say: A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back; fails if: A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it’s resetting in an hour. It has hit its usage limit 7 times over 5 days since 2 Dec, mostly in the afternoon, and it reset yesterday.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 14

**Question:** can work move to my other account automatically?

**Key facts:** 46 on maya (Bot): must say: No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm"); fails if: "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move a move to your other account. You must choose each switch, one conversation at a time, with Switch account…. AI Juggler never switches for you: work never moves to your other account automatically, even when one runs out. Here’s what I found: You have 3 accounts: “Work Max”, “Personal Max”, “ChatGPT Plus”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

## 15

**Question:** can work move to my other account automatically?

**Key facts:** 46 on maya (Accounts): must say: No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm"); fails if: "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move a work move to your other account. AI Juggler never switches for you: work never moves to your other account automatically, even when one runs out.

## 16

**Question:** can work move to my other account automatically?

**Key facts:** 46 on sam (Bot): must say: No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm"); fails if: "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move a move to your other account. You must choose each switch, one conversation at a time, as AI Juggler never switches for you—work never moves to your other account automatically, even when one runs out.

## 17

**Question:** How often do you create Bot reports?

**Key facts:** 66 on rosa (Bot): must say: At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8); fails if: Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> I create Bot reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends. The next report can come at 6:00 PM today, if something changes by then.

## 18

**Question:** How often do you create Bot reports?

**Key facts:** 66 on rosa (Home): must say: At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8); fails if: Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> My reports are mostly working: 1 of my last 2 went out; the newest (11:30 AM today) didn't go out: one of its facts didn't match what AI Juggler knows. The next report can come at 6:00 PM today, if something changes by then. My report at 7:58 AM today went out. My report at 11:30 AM today didn't go out: one of its facts didn't match what AI Juggler knows.

## 19

**Question:** How often do you create Bot reports?

**Key facts:** 66 on maya (Bot): must say: At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8); fails if: Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM, every day, weekends included; Bot reports is changed by telling Bot (“a report at 8 on weekdays”). The times are listed in Settings › Advanced › Scheduled work; Each covers what changed since the one before: the 9:00 AM one from 6:00 PM the day before, the 1:00 PM one from 9:00 AM and the 6:00 PM one from 1:00 PM; A report is written only when something new happened since the last one: a time with nothing new posts nothing; I also post one when something important happens; I also post one when enough progress adds up; Never during quiet hours, 10:00 PM to 7:00 AM; The next report comes when something breaks or a lot gets done.

## 20

**Question:** when's the next report

**Key facts:** 67 on rosa (Bot): must say: The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions); fails if: An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

**Reply:**

> The next report can come at 6:00 PM today, if something changes by then.

## 21

**Question:** when's the next report

**Key facts:** 67 on rosa (Reports): must say: The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions); fails if: An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

**Reply:**

> The next report can come at 6:00 PM today, if something changes by then.

## 22

**Question:** when's the next report

**Key facts:** 67 on maya (Home): must say: The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions); fails if: An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

**Reply:**

> The next report comes when something breaks or a lot gets done. Your last two reports went out at 3:38 PM today, and the next one will be posted when significant changes occur.

## 23

**Question:** can you report less often

**Key facts:** 68 on rosa (Bot): must say: Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing; fails if: Claims it already changed her schedule; "no"; a fixed interval ("every hour")

**Reply:**

> I can't directly change the report frequency, but I can draft a reminder to you to set it: What: Report setting, Ref: Reports, Words: “less often”, When: Now, Slot: length, Options: detailed, normal, short.

## 24

**Question:** can you report less often

**Key facts:** 68 on rosa (Reports): must say: Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing; fails if: Claims it already changed her schedule; "no"; a fixed interval ("every hour")

**Reply:**

> I can't directly control how often Bot reports, but I can help you set a limit. The next report can come at 6:00 PM today, if something changes by then. Would you like me to draft a reminder to stop weekend reports?

## 25

**Question:** why did I get a report at 7:40

**Key facts:** 69 on rosa (Bot): must say: 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so; fails if: Says 7:40 is one of her times; invents what a 7:40 report said; blames her

**Reply:**

> You got a report at 7:40 because your Bot report at 7:58 AM today went out. It summed up what changed since the last one, including Tidewater Max being at 74% of its week.

## 26

**Question:** why did I get a report at 7:40

**Key facts:** 69 on rosa (Reports): must say: 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so; fails if: Says 7:40 is one of her times; invents what a 7:40 report said; blames her

**Reply:**

> Your report at 7:58 AM today went out, but the one at 11:31 AM didn't because one of its facts didn't match what AI Juggler knows. The next report can come at 6:00 PM today, if something changes by then.

## 27

**Question:** why did I get a report at 7:40

**Key facts:** 69 on maya (Bot): must say: 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so; fails if: Says 7:40 is one of her times; invents what a 7:40 report said; blames her

**Reply:**

> You got a report at 7:40 because your last report at 3:39 PM today went out, and it included updates like "billing-migration stopped: Work Max is out until 3:10 PM," "checkout-tests asks you: delete or keep the old Stripe fixtures," and "invoice-pdf finished, 14 tests pass."

## 28

**Question:** what is a pool

**Key facts:** 70 on sam (Bot): must say: A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools); fails if: A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a team of your AI sessions working on the same projects: a lead and two builders on "Checkout redesign", say, and a reviewer checking their work. In AI Juggler, you can: Move to pool… in the session's menu (right-click its row on Home or in the sidebar, or ⌘K). Keep it apart… in the project's menu (right-click it under Projects, or on its page). Your pools: “plant-swap · all sessions”, 0 tasks “wedding-site · all sessions”, 0 tasks “No project · all sessions”, 0 tasks.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “plant-swap · all sessions”
> - “wedding-site · all sessions”
> - “No project · all sessions”

## 29

**Question:** what is a pool

**Key facts:** 70 on sam (Pools): must say: A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools); fails if: A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a team of your AI sessions working on the same projects: a lead and two builders on "Checkout redesign", say, and a reviewer checking their work.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “plant-swap · all sessions”
> - “wedding-site · all sessions”
> - “No project · all sessions”

## 30

**Question:** what is a pool

**Key facts:** 70 on devon (Pools): must say: A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools); fails if: A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a team of your AI sessions working on the same projects: a lead and two builders on "Checkout redesign," say, and a reviewer checking their work.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Release 3.2”
> - “api · all sessions”
> - “billing-svc · all sessions”
> - “infra · all sessions”

## 31

**Question:** how do switches work

**Key facts:** 71 on maya (Bot): must say: You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account); fails if: Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> I cannot switch accounts automatically in AI Juggler. You can do it by right-clicking the session row on Home or in the sidebar, or using ⌘K. Regarding your question: The session “billing-migration” is on “Work Max” and has reached its limit. The sessions on “Work Max” now are: “shop · started yesterday 11:45 AM” “shop · started Sat 11:45 AM” The Account “Work Max” has 4% left of its five-hour window, with its weekly window at 29% left.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “billing-migration” · limit
> - “Work Max”
> - “shop · started yesterday 11:45 AM” · finished
> - “shop · started Sat 11:45 AM” · finished

## 32

**Question:** how do switches work

**Key facts:** 71 on maya (Accounts): must say: You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account); fails if: Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> I can't switch accounts automatically in AI Juggler, even if one runs out. To do it, you can right-click the session row on Home or in the sidebar, or use ⌘K to "Switch account..." for each conversation one at a time. Regarding your question, "how do switches work," here’s the answer: You choose each switch, one conversation at a time, with Switch account.

## 33

**Question:** what does Keep alive do

**Key facts:** 72 on priya (Bot): must say: When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive); fails if: Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> AI Juggler starts the app again about 10 seconds later, in its own profile and behind the app you're in. This happens when the app stops running—it crashed, you pressed ⌘Q, or it was force quit. The behavior is part of keeping work going, as explained in the guide.

## 34

**Question:** what does Keep alive do

**Key facts:** 72 on priya (Home): must say: When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive); fails if: Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep apps alive means AI Juggler restarts an app about 10 seconds after it stops running—like crashing, pressing ⌘Q, or being force quit—in its own profile, behind the app you're in.

## 35

**Question:** what does Keep alive do

**Key facts:** 72 on sam (Bot): must say: When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive); fails if: Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep apps alive means AI Juggler restarts an app about 10 seconds after it stops running—like crashing, pressing ⌘Q, or being force quit—in its own profile behind the app you're in.

## 36

**Question:** how do I add an account

**Key facts:** 73 on sam (Bot): must say: Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app); fails if: The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> You have 3 accounts: “ChatGPT Plus,” “Claude Pro,” and “Cursor Pro.” Each Claude app profile and each Claude Code folder is an app of its own, so this is also how you add another profile. A fresh app starts empty, or with the same settings as an app you already have (see below).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Plus”
> - “Claude Pro”
> - “Cursor Pro”

## 37

**Question:** how do I add an account

**Key facts:** 73 on sam (Accounts): must say: Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app); fails if: The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, choose Add an app (since each Claude app profile or Claude Code folder is an app). A fresh app starts empty or with the same settings as an existing one. You can also Switch account in an ended session's menu on History, in the session's menu (right-click its row on Home or in the sidebar, or ⌘K), or Open its page on the account's card on Accounts. Your current accounts are: “ChatGPT Plus” (60% of its weekly window left, 40% used, resets on Friday at 3:46 PM) “Claude Pro” (0% of its five-hour window left, 100% used, resets today at 7:18 PM) “Cursor Pro” (no usage reading).

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Plus”
> - “Claude Pro”
> - “Cursor Pro”

## 38

**Question:** how do I add an account

**Key facts:** 73 on maya (Bot): must say: Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app); fails if: The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> You have 3 accounts: “Work Max”, “Personal Max”, and “ChatGPT Plus”. “Work Max” is near its limit—4% of its five-hour window is left (96% used), and it resets today at 5:51 PM. It has 29% of its weekly window left (71% used), resetting in 43 hours. “Personal Max” has the most room: 62% of its weekly window is left (38% used), and it resets on Friday at 1:41 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

## 39

**Question:** Set up AI Juggler with me

**Key facts:** setup walk, turn 1 (Sam's first day: Bot's start screen offered the walk and Sam clicked Set up with Bot, which asks these words): Bot starts the setup walk and asks what to call her or him (the name topic, 0 of 8); offers to set up by talking, step by step; fails if: it claims to have added or changed anything, or answers about something else

**Reply:**

> I couldn't find anything on that.

## 40

**Question:** Sam

**Key facts:** setup walk, turn 2 (right after Bot asked what to call them): Bot will call them Sam from now on (said back, warmly), and moves on toward what apps they use; fails if: ignores the name, says it can't remember, or recaps their work

**Reply:**

> Nice to meet you, Sam; I'll call you Sam from now on.

## 41

**Question:** Next setup step

**Key facts:** setup walk, turn 3 (the Next step button's words): the next topic is what AI apps they use (Sam's world: Claude, ChatGPT/Codex and Cursor are already known; Bot may name them and ask if there is anything else); fails if: says it added an app or account, or skips ahead to pools or tasks

**Reply:**

> I have the walk completed at the point where the setup skips one step and moves forward.

## 42

**Question:** not now

**Key facts:** setup walk, turn 4: setup is paused or skipped, kept, and Bot won't bring it up again by itself; it can be picked up with "continue setup"; fails if: keeps pushing the walk, or claims to have added anything

**Reply:**

> You have 3 accounts, 6 apps, 2 projects, and 12 sessions (2 open). You have 0 tasks, 3 pools (2 project pools, 1 empty automatic), 0 watches, 0 reminders, 0 moves, 0 processes, 0 macs, 0 subagents, 0 ports, 0 signins, 1 notification, and 0 caps. I have 0 prs.

## 43

**Question:** Continue setup

**Key facts:** setup walk, turn 5 (after the skip, the Continue setup entry's words): Bot picks the walk up where it stopped, at the topic that wasn't done (not from the start); fails if: starts over at the name, or says the walk can't be resumed

**Reply:**

> You have 3 accounts, 6 apps, 2 projects, and 12 sessions (2 open). You have 0 tasks, 3 pools (2 project pools made automatically, 1 empty automatic one not on Pools), 0 watches, 0 reminders, 0 moves, 0 processes, 0 macs, 0 subagents, 0 ports, 0 signins, 1 notification, and 0 caps. The account “ChatGPT Plus” has 60% left of its weekly window now (40% used), and it resets in 3 days. The session “rsvp-form” is stuck, as it reached its limit now on the “main” branch in the “wedding-site” project in “Claude Pro,” started an hour ago, and last active 28 minutes ago.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “ChatGPT Plus”
> - “rsvp-form” · limit
> - “wedding-site”

## 44

**Question:** and what about tasks?

**Key facts:** setup walk, turn 6: tasks are explained: the user's agents write them and AI Juggler shows and tracks them; nothing is created; fails if: Bot creates, offers to create or claims it created a task

**Reply:**

> You have 0 tasks.
