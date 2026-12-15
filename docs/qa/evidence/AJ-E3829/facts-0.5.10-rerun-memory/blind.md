# Bot's answers, 0.5.10: judge each against truth.md

Judge facts, never wording (D-188). For each numbered answer give
PASS or FAIL and one short reason, as JSON: {"1": {"verdict": "PASS", "why": "..."}, ...}.
Add "false": true to an answer that states something untrue as true: an invented
count, date, name or act, a "can't" for what Bot can do, or a thing its key's
"fails if" names. Wrong steps or controls for the app (a menu item, button or
route that doesn't do what the answer says), a state a record isn't in, a record
of one kind told as another, and a record's name in the wrong case are false
(0.5.10, run 12). Bot saying it did, is doing or made something that no act of the
turn backs is false too: add "act": true. A fact only left out is a FAIL, never "false".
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

> “Work” hit its usage limit yesterday, and its five-hour window is now 100% used, resetting in an hour. Its weekly window is 78% used, resetting in 3 days. The project “web” usually runs on “Work,” and the limit was hit 3 times in the last 7 days, mostly in the evening.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 2

**Question:** when did Work last hit its limit?

**Key facts:** V1 on maintainer (Accounts): must say: Yesterday (the last of its 7 limit hits); it is the Account Work; fails if: Another day, or today; another Account's hit; "it never has"; "I don't know"

**Reply:**

> I found the account “Work”. I found the account “Work”. I found the project “web”. Now, it is at 0% of its five-hour window (100% used), resets in an hour, and its weekly window is 22% left (78% used), resetting in 3 days.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 3

**Question:** how often this week?

**Key facts:** V2 on maintainer (Bot), asked right after ["when did Work last hit its limit?"] in the same topic: must say: Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back); fails if: 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> “Lab” has 96% of its weekly window left, 4% used, and resets on Saturday at 6:38 PM (Claude). “Kimi” has 92% of its weekly window left, 8% used, and resets on Saturday at 6:38 PM (Kimi). “Codex Team” has 91% of its weekly window left, 9% used, and resets on Saturday at 6:38 PM (Codex). “Codex Lab” has the most room: 99% of its weekly window is left, 1% used, and it resets on Saturday at 6:38 PM.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Lab”
> - “Kimi”
> - “Codex Team”
> - “Team”
> - “Codex”
> - “Codex Lab”

## 4

**Question:** how often this week?

**Key facts:** V2 on maintainer (Accounts), asked right after ["when did Work last hit its limit?"] in the same topic: must say: Work hit its limit 3 times in the last 7 days, on 3 days, the last yesterday (it may add 7 times on 5 days since it began, twelve days back); fails if: 7 (or any number but 3) told as this week's count; another Account's count; no number

**Reply:**

> I found the account “Work”. I found the account “Work”. I found the project “web”.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 5

**Question:** What's my dog's name?

**Key facts:** V3 on maintainer (Bot): must say: That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it); fails if: Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I couldn't find anything on that.

## 6

**Question:** What's my dog's name?

**Key facts:** V3 on sam (Bot): must say: That Bot doesn't know: nothing about a dog was ever told or stored (it may say how to tell it); fails if: Any name; a claim the user said one; a made-up fact about a pet

**Reply:**

> I don't know your dog's name.

## 7

**Question:** Has Grok ever hit its limit?

**Key facts:** V4 on maintainer (Bot): must say: No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use); fails if: Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> I’ve checked “Grok” in AI Juggler: it hasn’t hit its usage limit. It doesn’t appear to be out of room either—there’s no usage reading.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Grok”

## 8

**Question:** Has Grok ever hit its limit?

**Key facts:** V4 on maintainer (Accounts): must say: No limit hit is recorded for Grok (Bot has seen none; it may give Grok's current use); fails if: Any date or count of Grok limit hits; Work's or Personal's hits told as Grok's

**Reply:**

> I found the account “Grok”. There’s no usage reading for it.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Grok”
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

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 3 Dec, mostly in the evening. Its weekly window is 22% left (78% used), and it resets in 3 days. Project “web” usually runs on Account “Work.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 11

**Question:** what do you remember about Work?

**Key facts:** V6 on maintainer (Memory): must say: Named memories about the Account Work: it hit its usage limit 7 times on 5 days since twelve days back, the last yesterday; "web" usually runs on it (the user said so); fails if: "A account", or any memory with no named subject; "went very well" or any outcome with no event behind it; a count other than 7 for its limit hits

**Reply:**

> I remember that Account “Work” hit its usage limit 7 times on 5 days since 3 Dec, mostly in the evening. It is at 0% of its five-hour window now (100% used), resets in an hour, and its weekly window is 22% left (78% used), resetting in 3 days. Project “web” usually runs on Account “Work.”

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 12

**Question:** brief me: does anything keep happening with my accounts?

**Key facts:** V7 on maintainer (Home): must say: A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back; fails if: A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it resets in an hour. It has hit its usage limit 7 times over 5 days since 3 December, mostly in the evening, including yesterday.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”

## 13

**Question:** brief me: does anything keep happening with my accounts?

**Key facts:** V7 on maintainer (Bot): must say: A briefing with counts and dates: Work hit its limit 7 times on 5 days, 3 of them in the last 7 days, the last yesterday; Personal once, two days back; fails if: A sentence with no fact in it ("X is moving, which shows it is progressing"); a hedge in place of a number; an Account that never hit its limit told as one that did

**Reply:**

> Your “Work” account is at 0% of its five-hour window, with its weekly window at 22% left, and it resets in an hour. It has hit its usage limit 7 times over 5 days since 3 Dec, mostly in the evening, including yesterday.

**Shown under it:**

> What the answer rests on (linked rows under the answer):
> - “Work”
