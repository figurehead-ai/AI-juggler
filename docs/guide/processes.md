# Processes

<!-- asks: What are those leftover dev servers on my Mac? | How do I stop a process a session left running? | Which program is holding a port? | Can it clean up left-behind processes automatically? | What does "Keep (not a leftover)" do? | Who stopped this process? -->

AI sessions start other programs: dev servers, watchers, test runners,
MCP servers. Some keep running after the session ends. Processes shows
what each of your sessions runs, and each app's, what it started, and
what it left behind. You can stop a process there, after a check.

Open it from More › Processes, from the "things to clean up" button in the
top bar, from This Mac › Left behind › **Clean up**, or with ⌘⇧C. A
session's page has the same list for that session alone, under
**Processes**.

## What it shows

The page opens on **To look at**: processes left behind, a stop that
didn't take, a process working your Mac hard and one long waiting for its
parent. Its number counts those processes; it isn't the Needs you count,
which counts what waits on you across AI Juggler. The other views are:

- **Everything running**: every session's processes, grouped by app and
  then by session. A session with nothing wrong is one line, for example
  "web-app · 6 processes · 1.2 GB · 4 %"; open it to see its processes.
- **Ended**: processes that ended in the last 7 days, how long each ran
  and the most memory it used.
- **Ports**: every port open on this Mac, what holds it, and whether a
  session left it running.
- **Cleanup history**: each process that was stopped, by whom (you, or an
  automatic rule), and how it ended. **Export the history** saves it.

The figures at the top count what there is to clean up, what didn't stop
when asked, what is waiting for its parent, and what is running. The
"things to clean up" button in the top bar and This Mac's **Left behind**
show the same count.

Each process shows:

- its name, and what it probably is ("probably a dev server") and what
  started it, when the tool said so ("Started by Bash: npm run dev");
- its state, in the words below;
- its CPU now, with a line of the last minute (100% is one core busy, as
  Activity Monitor counts it);
- its memory now (point at it for the most it has used), the ports it
  listens on, and how long it has run;
- whose it is: the session and the App it runs in ("In a CLI app
  session", "In a session in ChatGPT").

AI Juggler's own helpers, such as the hook that tells it what a session is
doing, are hidden. **Filters › Show AI Juggler's own** shows them.

One kind of process isn't shown under its session: a server an agent
starts in the background from a one-line command (`nohup npm run dev &`).
The command's shell ends at once and the server is handed to macOS, so
nothing left says which session started it. A tool's own background tasks
(Claude Code's "run in background") are shown.

## The states

| State | What it means |
|---|---|
| Working | It is running and busy. |
| Idle | It is running and doing nothing right now. |
| Left behind | Its session ended, and it is still running. |
| Left behind while closed | Its session ended while AI Juggler was closed. |
| Picked up after restart | AI Juggler was closed while it ran, and took it back when it opened again. |
| Waiting for its parent | It has finished, but its parent hasn't collected it yet. It uses no memory or CPU, and only its parent can clear it: by collecting it, or by ending. Some tools call this a "zombie". |
| Didn't stop | You asked it to stop, and it is still running. |
| Won't be touched | AI Juggler can't be sure it is the process the session started, so it offers no way to stop it. |
| Ended | It has ended. |

## Why a process outlives its session

A program a session starts, such as a dev server or a watcher, runs as a
process of its own. When the session ends, its tool doesn't always stop
what it started, so the program keeps running after it. AI Juggler stops
nothing by itself unless you turn on [Automatic
cleanup](#automatic-cleanup): it shows the process as **Left behind**,
counts it in **To look at**, and its session's line says why what it left
still runs, for example "Left behind: Orphaned":

- **Stopped by you:** you stopped the session, and they weren't stopped
  with it.
- **Crashed:** the session crashed or ended on an error.
- **Orphaned:** their parent is gone, and nothing will use them.
- **Ended:** the session finished, and they weren't stopped.
- **Paused, out of usage:** the session stopped at its usage limit and
  can go on after the reset. Keep them if you'll continue it; they aren't
  counted as something to clean up.

Point at the line for the reason in a sentence. **Clean up (N)…** says
it too, and suggests keeping them or cleaning them up where the reason
points one way.

## Find something

Type in the search box on the Processes page to find a process by its
name, what it probably is, its session or its app. To see which ports are
in use, open the **Ports** view; `port:5173` finds what listens on port
5173, and `pid:4242` finds one process.

**Filters** narrows the list by state, **Runs in** (the program it runs
in, such as Terminal), **App** (such as Claude Code · Work Max) or
**Project**, or to processes listening on a port or using a lot. All
filters are off until you turn one on.

**Include other apps** adds the rest of this Mac to Everything running:
each program by name, with how many of it run and their memory. Nothing
else is read about them, and nothing offers to stop them; **Show in
Activity Monitor** opens Activity Monitor.

## Stop a process

Choose **Stop…** on a process. AI Juggler checks it again: that it is
the same program, started at the same time, as the one it recorded. The
sheet says so in one line, with what stopping it will free, such as a
port; **Details** shows its command, program and folder. A process that
may hold unsaved work (an MCP server, a shell, a database) is named as
such. Nothing happens until you confirm. Stopping asks the process
politely first, and forces it after 5 seconds only if it ignored that.

For one of AI Juggler's own processes you can stop more at once: **This
process and its helpers** (the ones AI Juggler can verify; any other
process in its group keeps running) or **Whole session tree**. Each process is
checked the same way just before it is stopped, and one that isn't the
process AI Juggler recorded is left alone; the report says so. Every stop
is saved in **Cleanup history**, which the report links to.

A session that left something behind offers **Clean up (N)…**: each of
its leftovers is checked, then stopped on its own, with the outcome beside
it.

A session's own process, while the session runs, offers **Go to session**
instead: you stop a session from its page, with its own **Stop**.

From a process's **⋯** menu you can also:

- **Keep (not a leftover)**: it stays, and stops counting as something to
  clean up.
- **Remind me in 1 h**: it leaves To look at for an hour.
- **Go to session**, **Reveal folder** and **Copy PID**.

### Another app's leftovers

A session the Codex app (ChatGPT) or a terminal runs can leave processes
behind too, and AI Juggler stops one of those only after that session has
ended. Before it does, it checks that the process is the one it saw in
that session (same process number, start time and program, since this Mac
last started). It stops only that process: never the app, never the
session itself, and never anything else of it. It stops one when you ask,
or by itself when **Tidy left-behind dev servers** is on for that
session's app under [Automatic cleanup](#automatic-cleanup): then only a
dev server or a watcher, only when the session closed between turns, and
no sooner than a minute after it ended. Processes first shows a notice,
and the process stops 30 seconds later unless you choose **Undo: keep it
running**. Each stop is in Cleanup history: "You (a leftover)" when you
asked, "Automatic: tidy left-behind dev servers" when the rule did.

## Automatic cleanup

Under the list, **Automatic cleanup** shows each app's setting. It is
off until you turn it on, for each app:

- **Tidy left-behind dev servers** stops dev servers and watchers AI
  Juggler can verify, after their session ended.
- **Tidy after a session crashes** does the same for what a session left
  when its tool crashed (its own process ended with an error or was
  killed): five minutes later you get one notice, and they stop 30 seconds
  after it unless you choose **Undo** or **Keep**. It is the only
  rule that tidies what Claude Code leaves: Claude Code stops its own
  background tasks when a session ends normally, and starts each command
  in a process group of its own, which only this rule accepts, and only
  when that group was started by the same session. A session that ended
  while AI Juggler was closed is never tidied: how it ended isn't known.

**Preview** shows what a setting would stop right now, and what it would
leave alone, before you turn it on. **Pause all** stops every automatic
rule until you resume it. Automatic rules only ever stop what AI Juggler
can verify.

To be told when a session leaves something running, turn on **A session
leaves something running** in Settings › Notifications.

## Export snapshot

**Export snapshot** saves what is running now: each app, session and
process by name, with its state and figures, and a hash of each command
line in place of the line itself. It holds no titles, folders, command
lines or environments.

## What AI Juggler keeps

For a session in a desktop app or another terminal, AI Juggler keeps each
process's program name,
start time, the session it was in, when it was seen, and a hash of its
command line, on your Mac only, for 7 days. Never its environment, and
never the command line itself. See [What AI Juggler touches](trust.md).
