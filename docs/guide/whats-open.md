# What's open, and getting to it

<!-- asks: How do I see what's open right now? | Where do I find a session that needs me? | How do I pin a session to the top? | Can I group the list by project or account? | Why are some sessions hidden from the list? | How do I jump to the window of a session? -->

The list on the left shows what is really open on your Mac right now, in
every app, and gets you to any of it in one step.

## Apps

The list groups sessions by **app**: one app in one of its profiles, for
example **Claude app · Work Max** or **Claude Code · Work Max**. See
[Accounts and apps](accounts.md).

A Claude app profile is named by the Claude Code folder its sessions use,
as you name it there (**Claude app · team-max**). Until one of its
sessions has run, it's named by its own folder (**Claude app · b-team**).

The Claude app keeps each of your profiles in a folder of its own, side by
side. The first time you open the page of an app in one of them, AI
Juggler asks **Find
this app's other profiles**: with your yes, it reads the names of the
folders beside it (never anything inside them), so the profiles you
haven't opened today are apps too, each with **Start**. Settings ›
Desktop apps › **Find profiles that aren't running** turns it off, and
forgets the profiles it found that way.

A Claude Code or Codex session sits under its tool and folder, such as
**Claude Code · Work Max**. The terminal it runs in is a detail on its row
("in Terminal"), not a group of its own, so every session of a tool on
the same folder is one app.

Each session shows once, under its app, even for a
tool that doesn't report to AI Juggler (OpenCode, Grok Build, Kimi Code):
AI Juggler tells which conversation the session started from the tool's
own records, or from the process it runs in. When more than one
conversation could be the session's (two started in the same folder at
once), it doesn't guess: the conversation shows as a row of its own too.
The same holds for an OpenCode or Grok Build app you use where it is
(shared with your own terminal): their records don't say which program
wrote a conversation, so one you started yourself in that folder can't be
told from AI Juggler's, and both rows stay.

A conversation shows open where it's open. One you continued in AI
Juggler and stopped there, then opened again in its Claude app profile
(**Open in Claude app**), is open under that profile while the app runs
it; the run you stopped stays under its CLI app, ended. Once the app's
session ends, the conversation is that run's again.

The list has three parts:

- **Needs you:** sessions that ask you something, and anything else waiting
  for you. It's a shortcut: each of them also stays under its app in Open
  now, its state in amber.
- **Open now:** every session that is running, grouped by app. An app's
  header has **↗** (**Bring it forward**), which brings that app's window
  forward, or opens its first session. Click an
  app's chevron to fold it; it stays folded until you open it again.
- **One line under them,** such as "Also: 3 ended today · 2 inactive · 1
  background · History ›". Each part shows those sessions, and the list
  scrolls to them. Nothing is removed; they're just not shown until you
  ask.

Click **Needs you** or **Open now** to fold that part, and again to open
it.

## Keeping the order

Open now stays put. A session keeps its place in the list while it works,
waits or asks you something; only its dot and word change. A new session
joins the end of its app, and one that ends leaves a gap the rows under
it close. An app with more than 8 sessions shows the first 8, then
"+n more".

- **Pin** a session to keep it at the top of its app: point at it and
  click its pin, or use **Pin to top** in its menu. This works for every
  session, the ones in the Claude app, the Codex app and your terminals
  too. AI Juggler keeps the pin; it never changes the app.
- **Drag** a session by its handle (it shows when you point at the row) to
  move it within its app, or drag an app's header by its handle to move
  the app. ⌘1 to ⌘9 follow the new order of apps.
- **From the keyboard**, select a session or an app's header and press ⌥⌘↑ or ⌥⌘↓
  (Ctrl+Alt+↑ or ↓ on Windows and Linux).

The menu on Open now's header (**Your order ▾**) picks the order:

| Order | What it does |
| --- | --- |
| **Your order** | Stays put. New ones join at the end. Drag or pin to arrange. |
| **Latest activity** | Most recently active first. Rows stay still while your pointer is over the list. A quiet app folds, and an app shows its working sessions and the last 3. |
| **Name** | A to Z. |

**Reset my order** puts sessions back in the order they opened and apps
in their usual order; pins stay. Settings › General has the same choice.
AI Juggler keeps all of this with its settings, so a restart or a backup
keeps it.

## What a row says

Each session shows:

- its app's icon and badge;
- its title;
- where it is: project · app · window or tab, for example "shop · Claude
  Code · Work Max · in Terminal";
- its state, as a dot and a word: **Asks you**, **Working**, **Working in
  background**, **Idle** or **Done (review it)**. Ended sessions are folded
  under the "Also:" line.

When a state is worked out rather than read from the app, it says
"probably".

### In background

A session can finish its reply and leave something running: a script that
watches a release, a long build, a test run, or its own subagents. It isn't
idle then, so it says **In background**, with what still runs beside it on
its page. Point at it to see what still runs, such as "3 subagents and
1 command still running". The session's page and
every list say the same word.

- **Done (review it)** stays until you've looked, with what still runs said
  beside it.
- When the last command or subagent ends, the session goes to **Idle**
  within a few seconds.
- Only its own subagents count. A session it started has a state of its own.
- A server it left on, such as a dev server or a database, runs until
  someone stops it, so it doesn't count as work: the session says **Idle**,
  with "server running" beside it.
- A command that has run for more than 12 hours, or a subagent that has done
  nothing for that long, was left on. It doesn't count as work either: the
  list says **Idle**, and the session's page says "1 subagent left running".
  A subagent that is still busy after a day still counts.
- The tool's own helpers, such as MCP servers and Git status checks, are
  never counted.

AI Juggler knows this for Claude Code and for Codex in a terminal. The
Codex app runs the commands of all its sessions in one process, so with
several open it can't tell whose they are, and says nothing.

## Everything opens here

Everything in the list opens in AI Juggler, so you can check on a session
without leaving it:

| Click | Opens |
| --- | --- |
| A session, or Enter on it | Its page: its state, its last messages, and where it runs. |
| The project's name on a session | The project's page. |
| An app's name, such as **Claude Code · Work Max** | Its page: its account, and the sessions open in it. |
| A project's name, when the list is grouped by project | The project's page. |
| **Also: 2 inactive** (or ended today) | Those sessions, under the line. |
| **History ›** | History. |

The menu on a right-click or ⋯ repeats these. You never need it.

## Go to it

To answer a session in its own app, use its **↗** (**Go to it**), or press
⌘Enter on it. Sessions that need you always show it; other sessions show it
when you point at them or select them. AI Juggler brings that session's app
to the front, and then says what it did, for example "Brought Claude app ·
Work forward; pick the session in its sidebar". An app header's **↗**
brings it forward too.

A session whose terminal runs inside AI Juggler has no ↗: its page is
where it runs.
Ended sessions have none either. An ended session's page has **Open in
{app}** instead, for the app it was last open in: AI Juggler starts that
app if it isn't running, in its own profile (the Codex app
opens at the thread itself; in the Claude app, pick the session in its
sidebar).

It brings the exact window or terminal tab forward only if you turned that
on in Settings › Desktop apps. Going to a session never asks for a macOS
permission by itself.

## View

**View** (⇧V) changes what the list shows. Its button has a dot when
anything differs from the defaults.

- **Group by:** App (the default), Project, Account or Pool. **Account**
  puts the apps signed in to one subscription together, under its name.
- **Show:** inactive, quiet, ended, background runs, sub-agents, your other
  Macs, archived.
- **Only:** one app, account, project or Mac.
- **Back to the defaults.**

Search takes the same words: `is:ended`, `is:inactive`, `app:`,
`account:`, `project:` and `mac:`, then any other words.

- `app:` takes a word of the app's name (`app:claude`, `app:work`) or
  where its window is (`app:terminal`).
- `account:` means the subscription, by the name the Accounts page shows.
- `profile:` still works: it matches the part of an app's name after the
  "·", such as `profile:work`.

⌘1 to ⌘9 bring the apps in the list forward, in the list's order (Home is
⌘0).

Every name opens its own page: a session's app, its account, its project.
To go back to where you were, press ⌘[ or click ‹ at the left of the top
bar; ⌘] or › goes forward again, as in a browser.

## Last messages

A session's page shows its last two or three turns, so you can read what
it's asking before you go to it. They're read from the session's
transcript on this Mac, with secrets hidden: for the page while it's open,
and in the background for Home's feed, Bot and Bot reports, which read
every session's recent turns. Nothing is sent. Bot's runs that read them
are kept on this Mac, and the local cache keeps subagent lists and the
conversation's pictures. Claude app chats show their title only, because
those conversations aren't kept on your Mac.

## Subagents

The **Subagents** tab on a session's page shows who works for it: the
subagents it handed work to, the sessions it opened to do part of the job,
and whoever works for those in turn. The tab is there for any session,
whichever app runs it, once something works for it.

It is one tree. **This session**, the main agent, is at the top, and each
row hangs from the one that gave it its work. When the records don't say
which subagent that was, its row says so. The line above the tree counts
what is in it, such as "3 working now · 374 subagents · 2 sessions". Its
subagents and sessions add up to the counts of the headings under it; the
tree shows who started which.

- **Working now**: every subagent and every such session at work,
  together.
- **Left running**: subagents that have done nothing for more than 12 hours
  and that the records don't say ended. No count of what works has them.
- **Waiting for you**: the sessions in the tree that need you, each with
  the word its row in the list has, such as **Limit reached**.
- **Paused**: the ones that stopped partway because their account ran out
  of usage. They are not counted as needing you.
- **Finished**, by day. The newest day is open; click another to open it.

The newest come first, and a subagent that another subagent started sits
under it.

Each row says whether it is a subagent or a session, what it was asked to
do, where it stands (**Working**, **Left running**, **Done**, **Failed**,
**Stopped** or **Unknown** for a subagent), how long it took, and the tokens
and model it used. A session's tokens are its own: they are never added to those of the
session it works for.

Click a subagent to read its own conversation, in the same view as the
session's; **‹ Subagents** (or Esc) brings you back. Click a session's row
to open that session's page. You can also search, pick a type, change the
order, or show only what needs attention.

The **Overview** and the project's page show the same rows, and the page's
header the same counts. With **View › Show › sub-agents** on, a session's
"+2 agents" in the list counts everything in its **Working now**, and opens
this tab. The number on a group's heading is its sessions' numbers added up;
a session listed under the one it works for is already in that one's number.

AI Juggler reads all this from the tool's own records on your Mac, only
reads them, and keeps nothing. "Working" means the records don't say it
ended, it did something in the last 12 hours, and the session is still open. Once the session has ended, such a
subagent shows **Unknown**: AI Juggler never guesses.

| Tool | Subagents | Their conversations |
| --- | --- | --- |
| Claude Code, and the Claude app's Code tab | Yes | Yes |
| Codex, and Codex in ChatGPT | Yes | Yes |
| Kimi Code, and Kimi Code Desktop | Yes | Not yet |
| Grok Build | Yes | Not yet |
| OpenCode, and OpenCode Desktop | Yes | Not yet |

Where the conversation isn't shown yet, the tab says so. Turning last
messages off in Settings › Desktop apps turns subagents' conversations off
too.

## Settings › Desktop apps

- **Show sessions from:** one switch for each app (Claude app, Terminal,
  Codex app, Cursor), each saying what it found. Off hides that app's
  sessions from the rail, Home, App pages and Needs you. AI Juggler finds
  them by reading the tools' own files and never types into them.
- **Going to a session:**
  - **Bring the exact window to the front** needs the Accessibility
    permission. **Set up…** walks you through it.
  - **Select the right terminal tab** needs the Automation permission. Off
    until you turn it on.
  - **Jump to a session from any app:** a keyboard shortcut you choose.
    There's none until you pick one. ⌥Space isn't accepted, because ChatGPT
    uses it.
- **Your apps:** every app AI Juggler has seen running. **Start** opens
  one that isn't running, in its own profile; **Open** brings a running
  one forward. **Keep alive** starts it again
  whenever it stops ([Keep work going](keep-work-going.md#keep-apps-alive)
  says when it doesn't). **Forget** removes one you no longer use. A
  profile found beside another has no Forget: remove its folder, or turn
  off **Find profiles that aren't running** below the list.
- **Last messages:** on by default. Turn it off and nothing reads
  transcripts: not session pages, Home's feed, Bot or Bot reports. Bot's
  runs that read them are deleted.

AI Juggler never reads a running app's environment, key files or saved
sign-ins to find out what's open. [What AI Juggler touches](trust.md) has
the full list.
