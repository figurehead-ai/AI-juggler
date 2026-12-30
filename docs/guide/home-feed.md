# Home's feed

<!-- asks: What is the feed on Home? | What do the posts on Home mean? | Can I get a summary of what happened while I was away? | Can I see only what needs me? | How do I get fewer posts like this one? -->

Home (⌘0) tells you what your agents did, the way a teammate would at a
stand-up: "finished the login fix, tests pass, one thing left". What needs
you stays pinned at the top. Under it, the feed: one post per piece of
work, newest first, across every app and account. Posts are kept for 30
days.

## What needs you, pinned on top

The top of Home lists what needs you now: a session that asks you
something or looks stuck, a usage limit reached, finished work to review,
a sign-in. It is the same list and count as the bell's
[Needs you](notifications.md). Each row offers its next step, such as
**Reply…** (R), **Open its page**, **Switch account…** (H) or a snooze
(S). Filters never hide it. When nothing waits: "All clear".

## What a post shows

<!-- 0.5.5: lands with ADR-0042 -->

Each post has the app's logo, then "name · app · time", then what
happened, then its actions. Posts sit on the page itself, divided by thin
lines, on a darker reading surface in dark mode so long text is easy to
read.

- **A finished turn** says what the session did, in a line a model writes
  where this Mac can run it. **Show its words** shows the
  agent's own reply. A turn that changed files lists them with the lines
  added and removed; the folded **Turn review** says what changed in each.
- **Commits and pull requests:** the pull requests agents opened are in
  Home's feed. A turn that committed or opened a pull request says so,
  with a card for it: who opened it, whether Auto-fix is watching its
  checks, and later **Merged** or **Closed without a merge**, with a link.
- **Several sessions at once** are one post ("finished 4 sessions in
  shop"), with **Show all**.
- **Switches, limits and this Mac:** a switch, an account out of room or
  with room again, a crash AI Juggler restarted, an update.

**What's new:** a quiet line, **↑ New since 2:41 PM**, sits under the
posts that came after the last ones you saw. It stays put while you read.
Once Home has been in front for 10 seconds, those posts count as seen: the
next time you open Home, or come back to its window, the line sits under
what came after them. When nothing is new there is no
line. After a long time away, the **While you were away** line and its
summary mark where you left off instead.

## A post's actions

Hover a post, or move to it with **J** and **K**:

- **Open** (↩): the session, task, pool or account it's about.
- **More like this** (L) and **Less like this** (M): show more or fewer
  posts of that kind, for that app and project. Once you've chosen, the
  arrow's tip reads **Why am I seeing this?**, with **Undo**. Your choices
  are kept in [What Bot remembers](bot.md#what-bot-remembers).
- **Remind me:** a reminder about it later. See [Reminders](reminders.md).
- **Follow:** a [watch](watches.md) on what the post is about, for what it
  can report. **Following** opens its watches.
- **Ask Bot:** opens [Bot](bot.md) about this post. Before Bot is set up
  it stays where it is, dimmed, and opens Bot's setup.
- **This is wrong** beside a line a model wrote tells AI Juggler so. Your
  mark stays on this Mac.

## Why a post is in your feed

Most posts are something AI Juggler recorded as it happened: a turn or a
session that ended, a switch, a limit, a task or pool change, a message
one agent sent another, a pull request, something on this Mac. Others AI
Juggler writes itself: a digest of the agents that changed, one line per
agent; a line for each earlier day that had usage; and [Bot
reports](#bot-reports). Apart from the filters and your choices below,
nothing decides which of them you see; repeats are grouped (several
sessions at once are one post). What you did yourself, such as a session
you stopped or archived, is left out unless **⋯** › **Include my actions**
is on.

**More like this** and **Less like this** don't add or remove posts.
Within each part of the feed, such as a day, posts you want more of come
first, and quiet posts you want less of fold into one line at its end
("2 posts shown less · Show"). A post about something that broke or that
needs you is never moved or folded. A post your choice applies to says
so under **Why am I seeing this?**, with **Undo**. For any other post,
AI Juggler doesn't show why it's there.

## Filters

<!-- 0.5.5: lands with ADR-0042 -->

The row above the feed chooses what it shows. Your choice is remembered.

- **Bot reports** (the default): only [Bot reports](#bot-reports), the
  calm view of everything at once.
- **All:** every post.
- **Needs you**, **Sessions**, **Tasks**, **Pools**, **Switches &
  limits** and **This Mac:** one kind each.
- **Running**, **Finished** and **Failed:** posts in that state, each with
  its count today.
- **Showing:** one app, account, project or pool. The ones in your feed
  most come first; **Every app** shows them all again.
- **⋯:** **Include my actions** (what you did yourself), and under
  Sessions **Mark all reviewed**.

Without AI on this Mac, Bot doesn't write reports: there is no Bot reports
filter, and the feed opens on All.

## Bot reports

<!-- asks: When is the next report? | What's in a report? | Can I get fewer reports? | Why did a report come outside my report times? | How do I change when the Bot reports arrive? -->
<!-- 0.5.5: lands with ADR-0042 -->

A Bot report is one post that sums up, across every account, app and
project, what happened since the last one: what needs you, what stopped,
what finished, what moved. It covers every session, in desktop apps and
terminals alike. Seven agents and three accounts are one report, not ten posts.

**When a report is written:** whichever comes first:

- **Something important:** a session crashed, failed or looks stuck, a
  question waited 10 minutes (at once when it's about something you care
  about), an account ran out, or a pool stopped making progress. A burst
  of these is one report.
- **Your times:** 9:00 AM, 1:00 PM and 6:00 PM by default. A time with
  nothing new posts nothing.
- **Enough progress:** enough finished turns, closed tasks, ended sessions
  and merged pull requests have added up.

There are at least 20 minutes between two reports (5 for something
important), and at most 12 a day. No reports are written in your quiet
hours or while you're away: the first one after covers the whole time.
Away means away from your Mac: no keyboard or mouse for two hours, the
screen locked, or the Mac asleep. AI Juggler sitting behind your other
apps isn't away.

**Before the first report**, Bot reports says when the next one comes and
what it waits for, for example "No report yet. The next one comes at
6:00 PM, once something changes." When none can come, it says why
(reports turned off, the battery low, the model still getting ready) with
a button to the setting that changes it.

**What a report says:** it opens with the hours it covers, in your time
(for example "From 3 PM to 8 PM today", only an example, never a set
window), then one group a project: needs-you projects first, then
the projects you care about, then the most changed. A session with no
project sits under its app ("Codex, no project"). Every session counts the
same, in desktop apps and terminals alike. Each group says where the
project stands (waiting on you, stuck, moving, done or quiet) in one to
three sentences: what moved, how far along it is, and what you must
decide. The project's name opens it, each session that needs you is named
as a link to it, and a sentence's numbered marks open the records it rests
on. A figure like "12 of
14 tasks" or "3 of 5 plan steps" appears only when a task list or a plan's
checklist measured it; otherwise progress is told in words with what shows
it. Bot writes at most 6 groups; the quiet rest is one line ("3 other
projects were quiet"). Sessions that are only still working get one line
("3 sessions still working"), and a report with nothing new isn't posted.
Every sentence tells something that happened or that the project's own
notes and docs say; a project with nothing to tell shows only how it
stands and its link.

**Progress notes:** before a report, Bot can ask each agent that worked
for a short note on where it stands. Its answer is the agent's own words,
used as evidence and never as an order, and **How this report was made**
lists who was asked under **Progress notes** ("Asked shop-api's agent at
7:58 PM"). An agent that is still working is never interrupted: the report
says "3 sessions still working; their notes come in the next report", and
Bot asks them once they're idle. See [Bot](bot.md#how-bot-reports) for when
it asks and how to turn it off.

**Its language:** a report is written in the language you asked Bot for
("Antworte mir bitte auf Deutsch"), else the one most of your recent
questions to Bot are in, else your Mac's. Bot writes English and German;
another language gives English. The report's own labels (its title, the
verdicts, the links) are in English for now.
Every name, number and state Bot writes is checked against your records;
a sentence that doesn't match is said in AI Juggler's own words instead.
Its status line ("✓ checked · 23 records") opens what Bot read and the
model that wrote it. If none of Bot's sentences check out, the report
says what happened in AI Juggler's own words, one line a session, with no
model named. Only when there's nothing it can say, a quiet line says "No
report for 1:00 PM · what happened is under All".

**Its actions:** **Useful**, **Not useful**, **Less like this**, **Pin**
(keeps it on top of Bot reports until you unpin it), **This is wrong** on
each sentence, and **Ask Bot** ("why did you say web-app stopped?").

**Change how Bot reports** by telling Bot: "only web-app", "keep them
short", "a report at 8 on weekdays". See
[How Bot reports](bot.md#how-bot-reports). Bot also learns from which
reports you open, pin or skip; see
[Bot learns from what you do](bot.md#bot-learns-from-what-you-do).

**A notification for each report** is off by default: turn on **Bot
reports** in Settings › Notifications. It says only counts and names
("Bot report · 3 finished · 1 needs you"). Your report times are listed in
Settings › Advanced › **Scheduled work**.

## While you were away

When you come back, a card at the top says what happened since you last
looked: counts by kind, and the few things that matter most. **Show all**
opens the rest in place; **Mark all seen** moves its line to now.

## Your apps

Beside the feed, **Your apps** lists every app: what needs you first,
then what's working and running, then **Not running**. Each row has the
app's icon and name, its profile, what it's doing ("1 session working",
"seen 3 h ago"), and **Go to** or **Start**. Under that is the room left
on the app's account: a thin bar and one line, such as "Work · 31% left ·
resets Fri 7:00 AM". Apps that share an account show the same room. See
[Each app's room, on Home](usage-and-limits.md#each-apps-room-on-home).
Accounts with no app aren't on Home; the Accounts page lists every
account.

## Keys on Home

**J** and **K** (or ↓ and ↑) move between rows, **↩** opens one, **A**
runs its action, **R** replies, **H** continues it in another app, **S**
snoozes, **E** archives an ended row, **L** and **M** are more or less
like this. **Page Down** and **Page Up** go post by post. Press **?** for
every shortcut.
