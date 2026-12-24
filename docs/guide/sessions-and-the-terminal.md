# Sessions and the terminal

<!-- asks: How do I start a new session? | Can I reply to a session from here? | Why can't I send a message to this session? | How do I search what was said in my sessions? | How do I make the terminal text bigger? | A session is asking me a question, where do I answer? -->

## Your sessions

The list on the left shows the sessions open right now, in every app,
grouped by the app each runs in, such as "Claude Code · Work Max". A
terminal session sits under its tool and folder, with its terminal as a
detail ("in Terminal"). What needs you is on
top, and ended or inactive sessions are one click away under the "Also:"
line. To see your projects with their sessions instead, choose **View** ›
**Group by** › **Project**. [What's open, and getting to it](whats-open.md)
explains the list, **Go to it** and **View**.

History holds every session that has ended, and you can search it.

### Searching what was said

History finds a session by what it was about, its project, app, tool,
model, branch or date, and by the words said in it, in every session.
**Search the words of every session** in Settings › Privacy controls that:

- **On by default.** It builds an index of every session's words on your
  Mac; the setting shows how much room the index takes, and, once turned
  off, how much it would take before you turn it back on.
- **Built in the background**, newest first, from the tools' own files,
  which AI Juggler only reads. The setting shows how far it has got.
- **The index holds the words to search, not the conversations.** A match
  is shown by reading the words around it from the tool's own file. A
  session the tool deletes leaves the index too.
- **Turning it off deletes the index.**

## Start a session

Choose **New session** (⌘N). Pick the project folder, then
the app under **Which app?**. A project can have its own app (**Set its
app…** in the project's menu). Otherwise new sessions use your default
app, then the one you used last in that folder.

**Ranked for you** lists the apps by the room their accounts have left,
read as Home's **Your apps** reads it, and marks **Suggested** the
one with the most. The pick says why it's the pick ("your default", "used
last here", "Suggested: the most room"). When it isn't the Suggested one,
the sheet offers that one beside it ("Use Personal"). A pick of yours
that's out of room gives way to the Suggested one, and the sheet says until
when; **Use … anyway** keeps it. Picking a row of the ranking makes it the
pick. "Used most here" is said only of the app that ran most sessions
in that folder.

A session in a desktop app or another terminal can be picked up with
**Continue as CLI**. To carry one to another app or tool, see
[Switch account](switching.md).

## The terminal

When a session's terminal runs inside AI Juggler, its page shows it (how
else a session can run is [below](#how-a-session-runs)). The strip
above it says whether it's **Live**, **Reconnecting** (while it catches up
after the window reopens) or **Ended**, and holds its tools. Each tool's key
is in its tooltip, and the **?** sheet lists them all.

- **Find** (⌘F): Enter for the next match, Shift+Enter for the one before.
  Esc closes it and gives the keys back to the terminal.
- **Links:** web addresses and file paths that the terminal prints are
  underlined when you point at them. ⌘-click opens them:
  - a web address in your browser;
  - a file in the editor you chose for projects;
  - a folder in Finder.

  A plain click still selects text. Nothing the terminal printed is ever
  run.
- **Copy:** the selection, or what's on screen.
- **Text size:** A− and A+, or ⌘− and ⌘+, with ⌘0 to go back. The size is
  saved in Settings › Sessions › **Terminal**, so every terminal follows it.
- **Jump to the bottom** when you've scrolled up.
- **Maximize** (⌘↩): the terminal fills the window. ⌘↩ or **Restore** puts
  it back.
- **Own window:** the terminal moves into a window of its own, for example
  on another display. The session's page then says "This terminal is in its
  own window", with **Show its window** and **Bring it back here**. The
  session keeps running either way.

Keeping sessions going when they crash or the Mac would sleep is in
[Keep work going](keep-work-going.md).

## How a session runs

A CLI app's session runs one of two ways, and its page says which:

- **In a terminal**, the tool's own screen, as when you run it yourself.
  This is how Claude Code and the other tools run.
- **Through the tool's own app-server**, with no terminal. This is how a
  Codex session runs by default. The page shows the conversation as it goes
  (what you sent, marked **You**, then what the agent did; a message another
  session sent says who it's from), the session's state, and its usage
  limits as Codex reports them. A box at the bottom sends a message, or adds
  to what it's doing while a turn runs.

Either way it's your own installed tool, unmodified, signed in as you signed
it in. AI Juggler doesn't talk to OpenAI or Anthropic itself.

**Open in terminal** (on a Codex session's page) waits for the turn to end,
then continues the same conversation in Codex's own terminal. A Codex
session that can't run through its app-server, for example with a Codex
version AI Juggler doesn't know yet, starts in a terminal instead, and its
page says why.

**When AI Juggler quits or crashes**, a session it runs through the tool's
app-server ends with it, and comes back when AI Juggler opens again: the
same session, on the same conversation, with nothing sent for you. The
quit sheet says so. If the session was in the middle of a turn, its page
says "Its turn was cut off when AI Juggler stopped" and waits for you:
**Resume** continues the conversation and sends nothing, and **End it**
ends it. AI Juggler keeps only which conversation each session is on, so
it can find it again, never what was said.

**A folder Codex hasn't been told to trust.** Codex's own terminal would
ask "Trust this folder?" and save your answer to its `config.toml`.
AI Juggler asks the same question itself, once per folder, the first time
you start a Codex session there or open one in its terminal: **Trust and
continue** or **Open restricted** (Codex asks before it edits or runs
things). AI Juggler keeps your answer and passes it to each Codex session
in that folder, so Codex's `config.toml` is never changed. A folder you
already decided in Codex itself is left to Codex. **Cancel** starts
nothing.

To choose for each app's launch settings, go to Settings › Sessions ›
**How sessions run**: they can always start in a terminal. **New
session** has **How it runs** for just that session.

A Claude Code session in a terminal still tells AI Juggler exactly what it's
doing (working, waiting for you, asking a question) through Claude Code's
own hooks. They're added to that launch only, in AI Juggler's folder, and
never written into the app's own folder.

**In a pool**, a session has the pool's tools through its app's
connector, one route for each kind of app: a Claude app profile's, or a
Claude Code CLI app's settings folder. Every session of that app, opened
here or in a terminal of your own, takes part the same way. A tool that
can't take the connector yet gets the tools when it starts with **Open**,
**New session** or **Continue**. See
[Apps in a pool](pools.md#apps-in-a-pool).

## Answering a session's questions

When a session asks something, it's on top under **Needs you**, on Home and
on its page:

- **The tool's own choices**, in its words: for example **Allow once**,
  **Always allow `npm test`** or **Deny**. "Always allow" is the tool's own
  rule, which the tool keeps. Take it back in the tool.
- **A question** shows its choices, and a box for your own answer.
- **Keys:** 1 to 9 answer with that choice, and Enter with the first.
- Several open questions are listed together, each with its session.

Nothing is answered until you click. AI Juggler never answers by itself, on
a timer or by default. The answer goes to the tool, and the app's log
records it. A Claude Code session in a terminal is answered in its terminal:
**Go to it**.

## Replying to a session

Under a session's conversation is where you answer it. When AI Juggler can
send to it (a session it runs without a terminal, one in its own terminal,
or one that ended and can go on here), that's a message box: several lines,
pictures, `/` for the tool's commands and `@` for a file. **⌘↩** sends;
Return makes a new line. Nothing is sent until you press Send.

On Home, a session waiting on you under **Needs you** has **Reply…** (or
press R on it): the same box opens over the page you're on, so you can
answer without opening the session. A notification about it opens the same box. A question with
choices or a permission is answered on its own card, as above.

### When AI Juggler can't send to it

Some sessions can't take a message from AI Juggler. Where the box would be,
one line says why, with the way to answer:

- **A desktop app holds it** (the Claude app, the Codex app). The app takes
  replies only in its own window, and AI Juggler never clicks or types in
  another app for you. **Go to it** brings the app forward on that
  session; anything you had typed is copied first, so you paste it there
  with ⌘V.
- **It runs in another terminal app** (Terminal, iTerm, an editor). **Go to
  it** brings that window forward.
- **It ended, and nothing here can go on with it.**

While its question shows above, that card has **Go to it**, so nothing more
is said below it.

To go on in another App instead, use **Switch account…** on the same page.
Pick a CLI App there and the message box works. [Switching](switching.md)
says what moves with the session.

### Claude Code without a terminal (Beta)

Settings › Sessions › **Run without a terminal (Beta)** lets you start a
Claude Code session with no terminal, its questions and approvals answered
here. It's off by default. Once it's on, pick **Run without a terminal:
answer from AI Juggler (Beta)** under **How it runs** when you start a
session. The terminal stays the default.

It runs your own Claude Code with your own sign-in, which Anthropic's terms
allow, but Anthropic may count it as Agent SDK use rather than ordinary
Claude Code use. **Open in terminal** hands the conversation back to Claude
Code's terminal when a turn ends.

It stays a Beta until all four of these hold:

1. Anthropic's published terms, rechecked at each release, still allow it.
2. Claude Code still signs in with your subscription when it runs this way.
   Anthropic says a future version may stop reading it by default.
3. A month of use on the developers' own lab accounts changed nothing in
   how they're billed.
4. The conversation view passes a walk by hand.
