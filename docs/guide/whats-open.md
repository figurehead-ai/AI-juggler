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
- its state, as a dot and a word: **Asks you**, **Working**, **Idle** or
  **Done, review it**. Ended sessions are folded under the "Also:" line.

When a state is worked out rather than read from the app, it says
"probably".

## What each state means

- **Asks you:** the session waits on you, with a question or a
  permission. It changes once the tool records that the session went on,
  for example after you answer it in its app.
- **Working:** a turn is running.
- **Idle:** it's open and waiting for your next message.
- **Done, review it:** its app says the last turn finished with something
  to look at. It turns to **Idle** once you've looked: you opened it or
  went to it from AI Juggler, or had it in front in its app after it
  finished.
- **Ended:** it isn't open any more. When AI Juggler knows how it ended,
  the word says so instead: **Finished**, **Error**, **Stopped by you**,
  **Crashed**, **Stopped by the switch** or **Ended with AI Juggler**.
  [History](history.md) keeps every ended session.

A session that needs you for another reason says why in place of its
state: **Limit reached**, **Room again** (its limit has reset since it
stopped), **Stopped with an error** or **Cut off: Resume it**. One that
stopped at a usage limit, with nothing since, says **Paused: out of
usage**, followed by when its limit resets if that's known.

"Probably" shows in two words:

- **Probably asks you:** the tool didn't say so, but the end of the
  session's transcript does: an open question, or a tool call that has
  waited a minute with nothing new written. It's worked out again each
  time the transcript changes.
- **Probably stuck:** a turn is still under way, but nothing new has been
  written for as long as **Stuck after** in Settings › Sessions (5
  minutes at first), and the session uses little CPU where that can be
  measured. AI Juggler works this out for open sessions in Desktop and
  CLI apps alike, from when their transcript or output last changed. With
  **A session looks stuck** on in Settings › Notifications, it sends a
  notification. It clears once the session writes again or its turn
  ends.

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
anything under Show or Only differs from the defaults.

- **Show:** Inactive, Quiet ones, Ended today, Background runs, Other
  Macs, Archived.
- **Only:** one app, account, project, pool or Mac, where you have more
  than one.
- **Reset**, at the top of the menu once something differs, puts Show
  and Only back to the defaults, with **Undo**. The grouping stays.

The grouping isn't in View: it's the switch under the list's search box,
with **App** (the default), **Project**, **Account**, and **Pool** once a
pool of yours has sessions in it. **Account** puts the apps signed in to
one subscription together, under its name.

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

To see a session's subagents (helpers it hands part of the work to),
open the **Subagents** tab on its page. The tab shows for any session,
whichever app runs it, once the session has started one. Each row says:

- the subagent's type and what it was asked to do (point at it for the
  whole task);
- where it stands: **Running**, **Done**, **Failed**, **Stopped** or
  **Unknown**;
- when it started, how long it took, and whether it ran in the background.

The newest come first, and a subagent that another subagent started sits
under it. Click one to read its own conversation, in the same view as the
session's; **‹ Subagents** (or Esc) brings you back. With **View › Show ›
sub-agents** on, a session's "+2 agents" in the list (any session open
now, whichever app runs it, for every tool in the table below) opens this
tab, and
on any session's page, the line "6 subagents · 2
running › Subagents" does too.

AI Juggler reads all this from the tool's own records on your Mac, only
reads them, and keeps nothing. "Running" means the records don't say it
ended and the session is still open. Once the session has ended, such a
subagent shows **Unknown**: AI Juggler never guesses.

| Tool | Subagents | Their conversations |
| --- | --- | --- |
| Claude Code, and the Claude app's Code tab | Yes | Yes |
| Codex, and the Codex app (ChatGPT) | Yes | Yes |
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
