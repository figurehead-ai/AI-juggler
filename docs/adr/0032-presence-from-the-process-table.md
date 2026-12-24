# ADR-0032: Presence comes from the process table: one reconciler, one owner per session, one section per App

- Status: accepted (2026-11-11; D-100, the maintainer: "active and inactive apps, sessions and subsessions must match reality 100%. This is the trust foundation"; amended the same day on review, see "Amendments")
- Amends: D-64 (what "nothing open" means), D-62 (labels), ADR-0013's rail grouping where it computed owners in the UI
- Ships: 0.4.2 (the release's whole point)

## Context

On the installed 0.4.1 beta (2026-11-11), against `ps` at the same moment
(the Claude app running in six profiles, ChatGPT.app running on Codex):

- Open now held four Apps. Two running profiles sat under **Inactive apps**
  as "Running · 2 min ago", and Codex sat there as "8 h ago".
- The same Account showed twice: "Claude app · acme-south" under Open
  now, and "Claude Code · acme-south" under Inactive apps. Nothing said
  one is the desktop app and the other the terminal tool.
- A terminal session ("Jive CLI") was filed under the Claude **app**
  profile's group.
- The App lens's "Last 3 inactive" rows mixed in another grouping.

The causes, from the code:

1. **Open now is built from sessions, not processes.** `buildLines`
   (`ui/src/lib/rail-lines.ts`) makes Open now's groups from open sessions
   only; `idleApps` puts every App whose key no open session has under
   Inactive apps, running or not. D-64's "nothing open" was read as "no
   open session".
2. **Running comes from a watch that is fed on the side.** `places::known`
   reads an App's pid only from `places.watch`, filled by the live view's
   full scans (`observe`), by keep alive, and by Open. Between those, a
   running App reads as closed, and a closed one can keep a stale pid
   until the next full scan.
3. **A session's owner is worked out twice, with guesses.** The backend
   (`places::app_of`) and the rail (`appKeyOf`, `theirs` in `buildLines`)
   each decide which App a session belongs to, and both fall back to "the
   one desktop profile on this folder". So a terminal session whose host
   wasn't recognised as a terminal is filed under a Claude app profile.
   The two copies also drift: the rail moves a row the backend counted
   elsewhere.
4. **The App lens nests sessions by relation** (`nestRows`: a session
   under the one it was started from), across Apps, inside an App's
   "Last 3 inactive".
5. **Labels name the tool, not the kind.** "Claude Code · acme-south"
   and "Claude app · acme-south" are two Apps on one Account (the
   entity model allows many), but nothing says desktop or terminal.

## Decision

### 1. One reconciler, in the backend

A new `presence` feature in `juggler-app` owns presence. Every screen reads
its snapshot. Nothing else decides what runs or who owns a session.

- **Input:** the process table (`procs::table`: pid, ppid, start, exe, args,
  tty), the adapters' host apps (`HostApp`: bundle, bundle id, instance
  argument), the adapters' process readers (which process is a session,
  and its config folder: `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, or the
  default), and the user's Apps (the `apps` table, D-84).
- **Identity:** each App instance has exactly one key, built by its
  adapter:
  - a desktop App is `app:<host app id>:<instance folder>`, from its main
    process's bundle and its `--user-data-dir` (or the app's default
    folder). Codex is `app:codex-app:`, from `ChatGPT.app`'s main process
    through the Codex adapter's `HostApp`. A process the adapter reads as
    its own (the bundled `codex` app-server) belongs to that App, not to a
    CLI App.
  - a CLI App is `cli:<tool>:<config folder>`, from the session process's
    tool and the config folder it runs with.
- **Running:** a desktop App runs while its main process is alive with
  the same start time (pid reuse can't fool it). A CLI App runs while one
  of its session processes is alive. Nothing else counts: not a
  session's last activity, not a watch from an earlier scan.
- **Owner of a live session:** walk its process's ancestors. The first
  desktop host app of the session's own tool owns it, as that instance;
  with none, its CLI App owns it (the terminal it runs in is a detail of
  the row, as D-62 says). No folder guesses for a live session: its
  process says.
- **Owner of an ended session:** the owner recorded when it was last seen
  live (stored per conversation when the reconciler binds it). Without a
  sighting, the tool's own records (a Claude app profile's local session
  files name the profile; `started_in` from the tool's data). Else its CLI
  App. "The one profile on its folder" is no longer a rule.
- **Subsessions** (subagents, and sessions started from another) belong
  to their root session's owner.
- **Snapshot:** `presence_snapshot` returns `{ apps: [{ key, kind:
  desktop|cli, tool, label, account, running, pids, last_seen }],
  owner: { <session or conversation key>: <app key> } }`, cached per
  process-table read (at most once a second), with a change event when
  it differs. `places_list`, the conversation list's places, Home's Your
  apps and the switch targets read the same snapshot.

### 2. The rail renders, it doesn't decide

- In the App lens, **Open now** has one group per running App, with or
  without sessions (an App with none says "Nothing open in it"), and
  **Inactive apps** has one row per known App that isn't running. An App
  is in exactly one of them. "Running" never appears under Inactive.
- A row sits under the App the snapshot names as its owner. `appKeyOf`,
  `theirs` and the UI's copy of `app_of` go.
- **Each lens groups strictly by its own entity.** App by App, Project by
  Project, Account by Account. In the App lens, "Last N inactive" lists
  only that App's own sessions (by the backend's owner), newest first. A
  family nests only among one App's own sessions (rc4's search rule).
- **Labels say the kind.** A desktop App reads "Claude app · acme-south",
  a CLI App "Claude Code (terminal) · acme-south". The kind also
  shows as an icon on the header. Two Apps on one Account never look the
  same.

### 3. Invariants, enforced

- **In code:**
  - no App key in two sections;
  - the set of Apps in Open now equals the running set;
  - every session and conversation has exactly one owner, and that owner
    is a known App key;
  - a live session's owner is running.

  The backend checks them on every snapshot in debug builds and logs any
  mismatch (`presence: invariant …`). The rail checks the section ones in
  its unit tests.
- **Tests:**
  - property tests (proptest) over generated process snapshots: desktop
    apps with and without sessions, several profiles, the CLI and desktop
    app on one Account, Codex in ChatGPT.app with its bundled `codex`,
    terminals, tmux, quits, crashes, and pid reuse with a new start time;
  - a fuzz-style round of random process trees against a reference model
    written separately;
  - fixtures shared by the backend and the rail (`fixtures/presence/*.json`).
- **On the real Mac:** `scripts/qa/presence_check.sh` is read-only. It
  reads `ps` itself, reads the Dev build's rail through the accessibility
  tree (by pid, never by name), and lists every App running that Open now
  lacks, every App in two sections, and every Inactive App that runs.
  It gates the release (release scope and preflight-light's release
  mode), and runs before and after on the maintainer's setup.

## Amendments (review, 2026-11-11)

1. **Three exclusive states.** Open now = running Apps of the user's;
   **Running, not added** = an app an adapter recognises, running, that
   the user hasn't added (D-84: offered with Add, never added by
   itself); Inactive = the user's Apps not running. Every running
   process an adapter recognises is in exactly one of the first two.
2. **Pins never mean open.** An ended pinned session never puts its App
   in Open now; it shows as pinned under its App wherever the App is.
3. **Desktop and CLI, by text and icon, everywhere.** The words
   "Desktop" and "CLI", and a badge beside the app's own icon (a window
   glyph for Desktop, `>_` for CLI; beside, never over): the rail, Home,
   the Apps list, pickers, Accounts, switch targets and the Floor's signs.
   A CLI App's name says it ("Claude Code CLI · work").
4. **Freshness.** A desktop app's launch and quit show within 2 s:
   `NSWorkspace` launch and terminate notifications (two more audited
   calls in `juggler-window-events`: adding and removing the observer;
   this ADR is their recorded decision) and a full reconcile every 5 s at
   most, for CLIs and as the safety net, on the places tick.
5. **One label per App, in Rust.** `presence` gives each App one
   identity: its kind, its app word, its profile (none for the default
   instance) and its label. The rail's data and the Floor read it.
6. **Who started a session decides the App of an ended one** (amended by 11: an AI Juggler session whose conversation a desktop App's records name is that App's once ended). Claude's
   `entrypoint`: `claude-desktop` and the app's own Agent SDK runs
   (`sdk-ts`) are the desktop App's; `cli` (a terminal) and `sdk-cli` (a
   script's `claude -p`) a CLI App's. Codex's `originator`: any
   `…desktop` one ("Codex Desktop", `codex_work_desktop`) is the Codex
   app's; `codex_exec` and AI Juggler's own are the CLI's. A CLI App
   exists only when such terminal sessions exist, or the user added it.
7. **The check reads every surface.** `presence_check.py` runs against
   the installed app as well as Dev (read-only, by pid), lists every
   process → App → section, and every mismatch.

8. **An App lists its own records, and unfolds to them (0.4.3, 2026-11-12).**
   The maintainer, testing 0.4.2: three running profiles read "nothing
   open" with a chevron that unfolded nothing, none wore its Account's Out
   mark, and two CLI Apps listed agents' lab runs.
   - A desktop App's sessions are exactly its app's own records (a Claude
     app profile's Code tab `claude-code-sessions/*/*/local_*.json`, by
     `cliSessionId`; archived as they say). A closed conversation the
     profile's records don't list keeps its owner (History's chip) but is
     in no App's list or count (`app_unlisted`). On the maintainer's main
     profile records and desktop transcripts match one to one; on two
     others, the extra desktop transcripts were all lab runs.
   - A running App in Open now unfolds to its sessions (as amendment 9
     words it). A header has a fold only when unfolding shows a row;
     folded, nothing shows under it.
   - The Out or low mark is the App's own Account's (its folder), on
     every surface, never a session's; the header's and the row's names
     say it.
   - Our tests never write into a real profile's folder: the real-Mac
     check fails on a lab run's transcript made there since 0.4.3.
   - The real-Mac check reads what each App unfolds to, its counts
     against its records, and the Out marks (`presence_sessions.py`).
   - The saved conversation index is stamped with every tool's
     conversation reader version: a change in what a reader reads (0.4.2's
     `started_in`) reads every file again, never keeps old answers.
   - A Claude session is its transcript's file (a fork's file starts with
     its parent's lines), as Claude Code resumes it.
   - Searching and filtering read each session as its owner App's, and a
     running App with a match in its past joins Open now.
   - What runs shows whatever its archive marks; archived and unlisted
     sessions are left out once ended.
   - Owed (0.4.4): limit hits credited across moved conversations; the
     project board's search. (The Codex, script-run and folder-link
     questions were ruled in D-102: amendment 9.)

9. **What each surface lists (D-102, 0.4.3).**
   - Codex: a thread is one App's, by `originator` (the Codex app's
     "…desktop", else Codex CLI's), and each App lists only threads a
     Codex surface lists (interactive, not archived, not a subagent's);
     the two counts add up to the store's listed threads.
   - Script runs (`claude -p`, `sdk-cli`; `codex exec`) are History only:
     no App counts them, none exists for them alone. This replaces
     amendment 6's `sdk-cli` and `codex_exec` rule.
   - A profile's folder link that its own records contradict is linked by
     them (its own folder by the launcher's name, else the Account folder
     holding them; unlinked when its folder isn't an Account).
   - The App lens: an App with something open shows its open and pinned
     rows, its past ones a "+N recent" on its header; one with nothing open
     unfolds to its last 3, then "Show all". No "Last N inactive" rows
     (this replaces amendment 8's "behind D-64's Last 3 inactive").

10. **What runs is open where it runs (0.4.6, the rc2 walk).** A
    conversation continued in AI Juggler's terminal, stopped there, then
    opened in its Claude app profile showed only as the ended terminal
    run under the CLI App while the profile said "nothing open": every
    list let the newest AI Juggler session on a conversation stand for it,
    ended or not. An AI Juggler session stands for its conversation unless
    it has ended and the conversation is open now (another process runs
    it): then the conversation is its own row, in the App its process runs
    in (`conversations::commands::stands_for`). The ended rule is
    unchanged: once that process ends, the session is it again. The
    real-Mac check counts each Claude app profile's own interactive
    sessions from `ps` and their pid files, and fails when Open now shows
    fewer open under it (`presence_check.py`'s `open_in_apps`).

11. **An ended session is where its App's own list shows it (D-159,
    AJ-E2113, 0.5.4).** Amends 6 and 10: a running session is the App it
    runs in, as before; an ended one is the desktop App whose own records
    name its conversation, even when AI Juggler ran it last in a
    terminal, otherwise the App it ran in (`places::session_app`). 10's
    "the ended rule is unchanged" no longer holds: once the other process
    ends, the AI Juggler session stands for its conversation again, filed
    by this rule. The window reads the answer (`InstanceInfo::app`).

### Evidence (the maintainer's Mac, read-only, 2026-11-11)

- `ps`: Claude.app main processes for six instance folders (the default
  `Claude` given explicitly, five `ClaudeProfiles/*`) and ChatGPT.app
  (Codex). The adapters' detection finds all seven (a probe on the real
  process table).
- The default instance is not split: both sides key it `app|claude-app|`.
  The "Claude app · Default · 3 d ago" row with Start is the `aij-test`
  profile, linked to `~/.claude` (Account "Default") and named by that
  Account. A folder two desktop Apps share now names neither.
- `app:codex-app:` is remembered, but with no folder: under D-84 that's an
  offer, so it was never listed. "Codex · Codex · 105 sessions" with +
  was the CLI App of `~/.codex`, holding every Codex session. The Codex
  adapter now declares `~/.codex` as the app's folder, which links it to
  the Account that holds it. Codex sessions by originator: Codex Desktop
  135, ai_juggler 14, codex_exec 7, codex_work_desktop 4.
- `added` is 0 on every row: Apps count as the user's by their folder
  link (`is_users`: CLI, added, a folder, kept alive or named), so
  nothing keys off `added` alone.
- The CLI Apps "Claude Code · acme-east" and "· acme-south" hold
  real terminal sessions (east: 33 `cli`, 20 `sdk-cli`; south: 3 and 6;
  aij-test: 4 and 4), every one run by agents in `~/lab/*` or
  `~/Dev/aij-*`; the profiles' own sessions are `claude-desktop`.

## Amendment (0.5.16, 2026-12-24): what a session left running

The maintainer's Claude session read "Idle" on the rail, "Done, review it"
in its header and "Live" over its messages, while a watcher script it had
started was still running. A session's state is now decided once, with
what it started that still runs, in `conversations/still_running.rs`.

**The order.** Asks you; a turn running (Working); done and not looked at
(Done, review it, with what still runs said beside it); something it
started at work (**Working in background**, `working_background`); Idle.
Every surface reads the state and the words (`still_running`) from there.
Whether the user has looked is AI Juggler's own mark, kept by the window;
the header and every list now read it, as the rail did.

**The evidence is the live process, under the session's own process.** A
tool's transcript says what started, but not that it ended when the tool
itself is gone, and the start scrolls out of the tail that is read. A
process says both, so a record nobody closed never reads as work. The
adapter says which processes are commands the agent ran
(`ToolLive::runs_command`), by how the tool wraps one:

| Tool | A command is | Seen on |
| --- | --- | --- |
| Claude Code | a shell that first reads its `shell-snapshots/snapshot-…` | the maintainer's Mac, 2.1.355 |
| Codex | `<shell> -lc …`, alone or in its sandbox | from its shape only, not live |
| Others | not told: nothing is claimed | |

Age can't stand in for this: a Git status call was seen alive for 30
minutes. A process that several sessions share (the Codex app's server)
says nothing of any one of them.

**What isn't work, and why.**

- MCP servers, hooks, status calls and other helpers: the adapter never
  names them.
- `caffeinate` alone: it does nothing itself.
- A server: every process the command still runs is one, or was started by
  one. Told by the program or script it is (`vite`, `next dev`,
  `postgres`, `python -m http.server`; `roles::stands`), or by answering
  on a port below 32768 (one the system hands out says nothing). It runs
  until it's stopped, so the session would read as working for days. It
  says "Idle · server on". The role guess of the Processes page isn't
  used: it matches words anywhere in the line, so `vitest` was "vite" and
  `gh pr checks --watch`, a real wait, was a file watcher.
- A command on for more than 12 hours, or a subagent that did nothing for
  that long: whatever it is, it was left on. A night's build or test run
  fits inside 12 hours. The rail says plain "Idle"; the header and the
  tooltip say "1 subagent left running".

**Cost (ADR-0033 §7).** No loop of its own. The live view's look asks at
most every 5 s, only while a session is between turns, and takes the
process table presence read in the last 5 s. The look that sees a turn end
reads the table at once, so the session never says Idle first.

**Its own subagents.** They run inside the tool's process, so no process
says them. They are the ones the subagents count has running
(`subagents::count`), from the tool's records of a session that is open,
and they count as work like a command: "3 subagents and 1 command still
running". The sessions it started don't: each has a state of its own. The
12-hour limit holds here too, since an end that was never recorded would
say work for ever. It runs from the subagent's **last activity** (its own
transcript's last line), else its start: one that has worked for a day
isn't left on. One with neither time on record is what its records say.

**One rule for a subagent left on** (`still_running::left_on`): the state,
the count beside a row's icon (`subagents::count`), and the tree's rows and
counts (`subagents::view`) all ask it. The tree lists one under **Left
running**, after Working now. Before, the icon said "1 agent" on a row that
said "Idle".

**Not covered.** A scheduled wake-up: it has no process and no subagent.

## Consequences

- One place to fix presence bugs, and its property tests run in CI.
- The rail gets simpler: it renders the snapshot.
- Keep alive, Open and Start read running from the snapshot too; the
  watch keeps only keep alive's own state (misses, restarts, pauses).
- Persona labs add "an App open with no session" and "Codex in
  ChatGPT.app" before persona walks resume (on 0.4.2).
- Cost: one process-table read a second while the window shows, as the
  live view already does; the snapshot reuses that read.

## Rejected

- **Patching `buildLines` to add running Apps to Open now.** It fixes
  one symptom and leaves the second copy of ownership, which caused the
  CLI-under-desktop filing.
- **Inferring running from recent session activity.** That's the bug.
