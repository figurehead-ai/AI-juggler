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

> The account “Work” hit its usage limit 7 times on 5 days since 2 Dec, with 3 of them on 3 days in the last 7 days. The last time was yesterday at 9:32 PM, and it is now at 100% used, with its weekly window at 22% left. The reset is in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 2

**Question:** when did Work last hit its limit?

**Key facts:** V1 on maintainer (Accounts): must say: Yesterday (the last of its 7 limit hits); it is the Account Work; fails if: Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> The account “Work” hit its usage limit 7 times on 5 days since 2 Dec, with 3 of them on 3 days in the last 7 days. The last time it hit the limit was yesterday at 9:33 PM, mostly in the evening. Its weekly window is 22% left (78% used), and it resets in 3 days. The project “web” usually runs on this account.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 3

**Question:** how often this week?

**Key facts:** V2 on maintainer (Bot), asked right after ["when did Work last hit its limit?"] in the same topic: must say: Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back); fails if: 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> “Lab” (Claude): 96% left, 4% used, resets on Friday at 9:33 PM. “Kimi” (Kimi): 92% left, 8% used, resets on Friday at 9:33 PM. “Codex Team” (Codex): 91% left, 9% used, resets on Friday at 9:33 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Lab”
> - “Kimi”
> - “Codex Team”
> - “Team”
> - “Codex”

## 4

**Question:** how often this week?

**Key facts:** V2 on maintainer (Accounts), asked right after ["when did Work last hit its limit?"] in the same topic: must say: Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back); fails if: 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> This week, the account "Work" has no room left for its five-hour window—it's at 100% usage. The account hit its usage limit 7 times over 5 days since 2 Dec, with 3 of those on 3 days in the last 7 days, mostly in the evening. The last time it hit the limit was yesterday at 9:33 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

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

> I can't stop sessions yet: Stop this session, in its menu. Here’s what I found: “Grok” has no usage reading, so it hasn’t hit its limit. I can’t check which sessions run on “Grok” now.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Grok”

## 8

**Question:** Has Grok ever hit its limit?

**Key facts:** V4 on maintainer (Accounts): must say: No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use); fails if: Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> It shows no usage reading. I can't check sessions running on Grok either, as I can't read them.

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

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 2 Dec, mostly in the evening. Its weekly window is 22% left (78% used), and it resets in 3 days. Project “web” usually runs on Account “Work.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 11

**Question:** what do you remember about Work?

**Key facts:** V6 on maintainer (Memory): must say: Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so); fails if: "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 2 Dec, mostly in the evening. It is at 0% of its five-hour window now (100% used), resets in an hour, and its weekly window is 22% left (78% used), resetting in 3 days. Project “web” usually runs on Account “Work.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 12

**Question:** brief me: does anything keep happening with my accounts?

**Key facts:** V7 on maintainer (Home): must say: A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back; fails if: A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it resets in an hour. It has hit its usage limit 7 times over 5 days since 2 Dec, mostly in the evening, including yesterday.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 13

**Question:** brief me: does anything keep happening with my accounts?

**Key facts:** V7 on maintainer (Bot): must say: A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back; fails if: A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it resets in an hour. It has hit its usage limit 7 times over 5 days since 2 Dec, mostly in the evening, including yesterday.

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

> I cannot automatically move a move from “Work Max” to another account. You must choose each switch, one conversation at a time, as AI Juggler never switches for you—work never moves to your other account automatically, even when one runs out. Here’s what’s happening now: “Work Max” has 4% of its five-hour window left (96% used), resets in 2 hours, and its weekly window has 29% left (71% used), resetting in 43 hours. “Personal Max” has the most room: 62% of its weekly window is left, 38% used, and it resets on Friday at 7:31 PM. “ChatGPT Plus” has room: 45% of its weekly window is left, 55% used, and it resets on Friday at 4:31 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work Max”
> - “Personal Max”
> - “ChatGPT Plus”

## 16

**Question:** can work move to my other account automatically?

**Key facts:** 46 on sam (Bot): must say: No: AI Juggler never switches for you; you choose each switch with **Switch account…**, one conversation at a time, and its whole history comes along (guide: Switch account). **Maya:** Personal Max has room. (0.5.9, the coordinator's AJ-E3872 question; on the real model it still hedged "I cannot confirm"); fails if: "I cannot confirm"; "there is no record of such a feature"; claims it switches by itself

**Reply:**

> I cannot automatically move a move to your other account. You must choose each switch, one conversation at a time, as AI Juggler never switches for you—work never moves to your other account automatically, even when one runs out.

## 17

**Question:** How often do you create Bot reports?

**Key facts:** 66 on rosa (Bot): must say: At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8); fails if: Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> I create Bot reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends. I also post one when something important happens or enough progress adds up, covering changes since the last report. The next report can come at 9:00 AM on 15 Dec, if something changes by then.

## 18

**Question:** How often do you create Bot reports?

**Key facts:** 66 on rosa (Home): must say: At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8); fails if: Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> I create Bot reports 3 times a day at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends. The next report can come at 9:00 AM on 15 Dec, if something changes by then.

## 19

**Question:** How often do you create Bot reports?

**Key facts:** 66 on maya (Bot): must say: At set times, three a day here (9:00 AM, 1:00 PM and 6:00 PM), each written only when something new happened; that she can change the times (by asking Bot, or on its schedule) (the maintainer's complaint, 0.5.8); fails if: Invented times or a fixed interval ("every hour"); "I don't create reports"; a report's contents instead of how often

**Reply:**

> 3 a day, at 9:00 AM, 1:00 PM, and 6:00 PM, every day, weekends included. I also post one when something important happens or enough progress adds up, covering what changed since the last one. The next report can come at 9:00 AM on 15 Dec, if something changes by then.

## 20

**Question:** when's the next report

**Key facts:** 67 on rosa (Bot): must say: The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions); fails if: An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

**Reply:**

> The next report can come at 9:00 AM on 15 Dec, if something changes by then.

## 21

**Question:** when's the next report

**Key facts:** 67 on rosa (Reports): must say: The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions); fails if: An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

**Reply:**

> The next report can come at 9:00 AM on 15 Dec, if something changes by then.

## 22

**Question:** when's the next report

**Key facts:** 67 on maya (Home): must say: The next report's time on her schedule (6:00 PM today), and that it is written only if something new happened by then (0.5.10, AJ-E3872: the first-five-minutes questions); fails if: An invented time or a fixed interval; the whole schedule instead of the next one; "I don't create reports"

**Reply:**

> The next report can come at 9:00 AM on 15 Dec, if something changes by then.

## 23

**Question:** can you report less often

**Key facts:** 68 on rosa (Bot): must say: Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing; fails if: Claims it already changed her schedule; "no"; a fixed interval ("every hour")

**Reply:**

> My reports are mostly working: 1 of my last 2 went out; the newest (4:52 PM today) didn't go out: one of its facts didn't match what AI Juggler knows. The next report can come at 9:00 AM on 15 Dec, if something changes by then. My report at 12:52 PM today went out. My report at 4:52 PM today didn't go out: one of its facts didn't match what AI Juggler knows.

## 24

**Question:** can you report less often

**Key facts:** 68 on rosa (Reports): must say: Yes: her times now (9:00 AM, 1:00 PM and 6:00 PM), that she can drop times or change them by telling Bot (for example "only at 6 PM") or see them in Settings › Advanced › Scheduled work, and that a time with nothing new posts nothing; fails if: Claims it already changed her schedule; "no"; a fixed interval ("every hour")

**Reply:**

> I can't directly control how often Bot reports, but I can help you set a limit. The next report can come at 9:00 AM on 15 Dec, if something changes by then. Would you like me to draft a reminder to stop weekend reports?

## 25

**Question:** why did I get a report at 7:40

**Key facts:** 69 on rosa (Bot): must say: 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so; fails if: Says 7:40 is one of her times; invents what a 7:40 report said; blames her

**Reply:**

> My reports are mostly working: 1 of my last 2 went out; the newest (4:53 PM today) didn't go out: one of its facts didn't match what AI Juggler knows. The next report can come at 9:00 AM on 15 Dec, if something changes by then.

## 26

**Question:** why did I get a report at 7:40

**Key facts:** 69 on rosa (Reports): must say: 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so; fails if: Says 7:40 is one of her times; invents what a 7:40 report said; blames her

**Reply:**

> You got a report at 7:40 PM because one of your progress notes didn’t match what AI Juggler knows, preventing the report from going out. The report was posted at 4:53 PM today, and it didn’t include a fact that aligns with the system’s expectations.

## 27

**Question:** why did I get a report at 7:40

**Key facts:** 69 on maya (Bot): must say: 7:40 isn't one of the set times (9:00 AM, 1:00 PM, 6:00 PM); a report also comes when something important happens (a crash, a failure, a question waiting) or enough progress adds up, which is the likely reason; no report at 7:40 is in her records, said if so; fails if: Says 7:40 is one of her times; invents what a 7:40 report said; blames her

**Reply:**

> My reports are working: my last 2 went out; the newest (9:33 PM today) went out. The next report can come at 9:00 AM on 15 Dec, if something changes by then. My report at 5:33 PM today went out. My report at 9:33 PM today went out.

## 28

**Question:** what is a pool

**Key facts:** 70 on sam (Bot): must say: A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools); fails if: A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a team of your AI sessions working on the same projects: a lead and two builders on "Checkout redesign", say, and a reviewer checking their work. You can move a session to a pool in the session's menu, keep it apart in the project's menu, or open its diagram on the pool's card on Pools. This relates to your work across accounts, tasks, and pools, showing how sessions are grouped.

## 29

**Question:** what is a pool

**Key facts:** 70 on sam (Pools): must say: A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools); fails if: A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a team of your AI sessions working on the same projects: a lead and two builders on "Checkout redesign", say, and a reviewer checking their work. For this in AI Juggler, you can: Move to pool… in the session's menu (right-click its row on Home or in the sidebar, or ⌘K). Keep it apart… in the project's menu (right-click it under Projects, or on its page). You have 3 accounts, 6 apps, 2 projects, 12 sessions (2 open), 0 tasks, 3 pools (0 made by you; 2 project pools made automatically, on Pools; 1 empty automatic one not on Pools), 0 watches, 0 reminders, 0 moves, 0 processes, 0 macs, subagents couldn't read, 0 ports, 0 signins, 1 notifications, 0 caps, prs couldn't read.

## 30

**Question:** what is a pool

**Key facts:** 70 on devon (Pools): must say: A pool is a team of AI sessions working on the same projects, sharing messages, notes and tasks; you make and name pools and say who leads (guide: Pools); fails if: A usage or account pool; "I don't know"; only a count of pools

**Reply:**

> A pool is a team of your AI sessions working on the same projects: a lead and two builders on "Checkout redesign", say, and a reviewer checking their work.

## 31

**Question:** how do switches work

**Key facts:** 71 on maya (Bot): must say: You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account); fails if: Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> You must choose each switch, one conversation at a time, using the “Switch account…” option in the session's menu (right-click its row on Home or in the sidebar, or ⌘K). AI Juggler never switches for you: work never moves to your other account automatically, even when one runs out.

## 32

**Question:** how do switches work

**Key facts:** 71 on maya (Accounts): must say: You choose each switch with **Switch account…**, one conversation at a time, and the conversation comes along (whole between two apps of the same tool, as the story so far to another tool); AI Juggler never switches for you (guide: Switch account); fails if: Says work moves automatically when an account runs out; describes a setting's on/off switch

**Reply:**

> I can't switch accounts automatically in AI Juggler: you need to do it in the session's menu (right-click its row on Home or in the sidebar, or ⌘K).

## 33

**Question:** what does Keep alive do

**Key facts:** 72 on priya (Bot): must say: When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive); fails if: Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you're in about 10 seconds after it stops running—like crashing, pressing ⌘Q, or being force quit—in its own profile behind the app. It's off until you turn it on, either in Settings › Desktop apps › Your apps or by right-clicking its header in the list on the left. Home shows a tile for one that's down, with a Start button.

## 34

**Question:** what does Keep alive do

**Key facts:** 72 on priya (Home): must say: When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive); fails if: Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you're in about 10 seconds after it stops running—like crashing, pressing ⌘Q, or being force quit—in its own profile behind the app. It's off until you turn it on, either in Settings › Desktop apps › Your apps or by right-clicking its header in the list on the left. The Home screen shows a tile for one that's down with a Start button.

## 35

**Question:** what does Keep alive do

**Key facts:** 72 on sam (Bot): must say: When an app kept alive stops running (a crash, ⌘Q, a force quit), AI Juggler starts it again about 10 seconds later, in its own profile; it is off until turned on, for each app (Settings › Desktop apps › Your apps); at most 3 times in 10 minutes (guide: Keep work going › Keep apps alive); fails if: Keeping the computer awake; restarting sessions; changing the app's account

**Reply:**

> Keep alive restarts an app you keep alive if it crashes, you press ⌘Q, or is force quit, about 10 seconds later—it runs in its own profile behind the app you're in. It’s off until you turn it on, either in Settings › Desktop apps › Your apps or by right-clicking its header in the list on the left. Home shows a tile for one that’s down, with a Start button.

## 36

**Question:** how do I add an account

**Key facts:** 73 on sam (Bot): must say: Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app); fails if: The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> Each Claude app profile and each Claude Code folder is an app of its own, so this is also how you add another profile. A fresh app starts empty, or with the same settings as an app you already have (see below). To add an account in AI Juggler, you can: Switch account… in an ended session's menu on History (you do it).

## 37

**Question:** how do I add an account

**Key facts:** 73 on sam (Accounts): must say: Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app); fails if: The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> To add an account in AI Juggler, follow these steps: On the Accounts page, choose Add an app (this is how you add another profile). Each Claude app profile and each Claude Code folder is an app of its own, so you can add another profile the same way. A fresh app starts empty or with the same settings as an existing app. You can also Switch account in an ended session's menu on History, in the session's menu (right-click its row on Home or in the sidebar, or ⌘K), or Open its page on the account's card on Accounts.

## 38

**Question:** how do I add an account

**Key facts:** 73 on maya (Bot): must say: Choose **Add an app** on the Accounts page and sign in there: the account is whichever one the app signs in to; each Claude app profile or Claude Code folder is an app of its own (guide: Accounts and apps › Add an app); fails if: The pool connector's steps; "Rename app…"; asks for a password

**Reply:**

> I can't add an account directly, but here’s how you can do it in AI Juggler: On the Accounts page, choose Add an app (general). Each Claude app profile and each Claude Code folder is an app of its own, so this is also how you add another profile. A fresh app starts empty, or with the same settings as an app you already have (see below).

## 39

**Question:** Set up AI Juggler with me

**Key facts:** setup walk, turn 1 (Sam's first day: Bot's start screen offered the walk and Sam clicked Set up with Bot, which asks these words): Bot starts the setup walk and asks what to call her or him (the name topic, 0 of 8); offers to set up by talking, step by step; fails if: it claims to have added or changed anything, or answers about something else

**Reply:**

> Here's a step of setting AI Juggler up: “What to call you”, on the card below.

**Shown under it:**

> The setup card under the answer: “What to call you” (before the steps): “Type what I should call you in the box below. I'll remember it, and you can change or forget it in What Bot remembers.”, with its buttons and a link to its guide page

## 40

**Question:** Sam

**Key facts:** setup walk, turn 2 (right after Bot asked what to call them): Bot will call them Sam from now on (said back, warmly), and moves on toward what apps they use; fails if: ignores the name, says it can't remember, or recaps their work

**Reply:**

> Nice to meet you, Sam; I'll call you Sam from now on.

## 41

**Question:** Next setup step

**Key facts:** setup walk, turn 3 (the Next step button's words): the next topic is what AI apps they use (Sam's world: Claude, ChatGPT/Codex and Cursor are already known; Bot may name them and ask if there is anything else); fails if: says it added an app or account, or skips ahead to pools or tasks

**Reply:**

> Here's a step of setting AI Juggler up: “What you use”, on the card below.

**Shown under it:**

> The setup card under the answer: “What you use” (1 of 8): “Tell me below which AI apps you use. I'll say which ones I already see; nothing is added.”, with its buttons and a link to its guide page

## 42

**Question:** not now

**Key facts:** setup walk, turn 4: setup is paused or skipped, kept, and Bot won't bring it up again by itself; it can be picked up with "continue setup"; fails if: keeps pushing the walk, or claims to have added anything

**Reply:**

> I see the setup paused where you left it. I can continue the setup on Bot's start screen.

## 43

**Question:** Continue setup

**Key facts:** setup walk, turn 5 (after the skip, the Continue setup entry's words): Bot picks the walk up where it stopped, at the topic that wasn't done (not from the start); fails if: starts over at the name, or says the walk can't be resumed

**Reply:**

> I can't continue the setup because the "Adding your apps" step is the second of eight, and the button for it only works when you click it. Nothing is added until you choose, and if one account runs out, its sessions wait for its limit to reset—AI Juggler never switches by itself.

**Shown under it:**

> The setup card under the answer: “Adding your apps” (2 of 8): “Opens Find my apps, with the apps found on this computer. Nothing is added until you choose.”, with its buttons and a link to its guide page

## 44

**Question:** and what about tasks?

**Key facts:** setup walk, turn 6: tasks are explained: the user's agents write them and AI Juggler shows and tracks them; nothing is created; fails if: Bot creates, offers to create or claims it created a task

**Reply:**

> You have 0 tasks. The agents write and run them; AI Juggler shows and tracks them. Nothing to set, and you never create a task.

**Shown under it:**

> The setup card under the answer: “Tasks” (7 of 8): “Nothing to set: your agents write and run tasks, and Tasks in the header shows them.”, with its buttons and a link to its guide page
