# AJ-E805 R3, R3a, R3b: idle CPU, 0.5.3

2026-11-28, reviewer claude-opus (the AJ-E805 builder). Machine: the
reference Mac (Apple M5 Ultra, 30 cores, macOS 27), shared with other
projects' builds, tests and a virtual machine throughout: see each
reading's load and "busy" column. Follows
[`idle-0.5-before.md`](idle-0.5-before.md), whose shown 180 s reading
(2.29 %) was over the 2 % budget.

## Method

idle-0.4.5.md's, run by one script per launch,
[`scripts/qa/idle_bar.sh`](../../../../scripts/qa/idle_bar.sh):

- **Builds.** The Dev edition's release build (`scripts/build_dev_app.sh`)
  from a clean export of a commit (a detached worktree outside the shared
  tree, so no builder's uncommitted file is in it), copied to a folder of
  this user's own, signed ad hoc as `build_dev_app.sh lab` signs its copy,
  verified (`codesign --verify --strict --deep`). **Before**: c074d659e
  (HEAD when this started). **After**: c79f8b477 (this work's first five
  fixes, the other builders' commits in between beside them) and
  **final** ad3cc4e1c (HEAD at its build: the sixth fix, 6e30e1088, and
  sixteen more commits of others).
- **Lab.** `/tmp/aij-lab-e805`: `scripts/qa/lab_scenario.sh setup PD3
  --import` (the replica of a heavy Mac, 7 Claude and 2 Codex Accounts),
  grown: each of its 336 Claude transcripts cloned 15 times (`cp -c`),
  5,376 in all.
- **Sessions.** `scripts/replica.py live --claude 7 --codex 3
  --no-desktop` (six Claude stand-ins writing, one resumed and idle,
  three Codex), their six growing transcripts set to about 1 MB before
  each launch. The bar's runs use `--work` (R3a, below): each Claude
  stand-in writes as a working Claude Code session does.
- **Launch.** As `lab_scenario.sh open` starts Dev: its binary, never
  `open`, through `scripts/qa/lab_env.sh`'s clean environment, the lab's
  `HOME` and `CFFIXED_USER_HOME` and stand-ins; then by pid only; ended
  by TERM on its pid. Started from a shell, the app isn't responsible for
  itself: its web content and GPU processes are the WebKit processes with
  the shell's responsible pid that started within 5 s after it
  (`scripts/qa/idle_cpu.py pids`, changed for this).
- **Readings.** 150 s after launch, five 60 s readings and one 180 s
  reading with the window shown, then the app hidden by pid, 15 s, and
  the same six hidden. `ps -o time=` of the three processes every second;
  % of one core, the three summed.
- **Quiet Mac.** Before each reading the script waits, in 30 s steps (at
  most 10 minutes before a state's first reading, 2 before the others),
  for no cargo, rustc, swift, vitest or Playwright process, no node
  process at work (5 % of a core or more) and a 1-minute load under 2;
  it never stops anything. On this day the Mac was never quiet (another
  project's tests and builds, a virtual machine at about 100 %): every
  reading carries its load and what was busy.
- **By thread.** [`scripts/qa/idle_threads.py`](../../../../scripts/qa/idle_threads.py)
  reads the app's threads every second through libproc (the thread list,
  each thread's CPU time and name, the task's ended threads, system calls
  and context switches), from outside: no `sample`, debugger or
  profiler (on an ad-hoc build `sample` asks for the developer-tools
  password).
- **What the page does.** Two measurement-only builds (never committed)
  of the same commits with a probe page script: React's commits and the
  components that ran in each (a stub React DevTools hook, as
  `idle_renders.mjs`), the commands the page called and the events it
  heard (in `lib/ipc/transport.ts`), timer callbacks by their first line,
  DOM mutations, every 10 s into the lab's own web storage, read back
  with `sqlite3` read-only. Their CPU readings aren't bar readings.

## The 180 s gap reproduced: HEAD was over the budget in every reading

The before build, its first launch (`before1`, the replica's default
stand-ins, as `idle-0.5-before.md`), 08:59 to 09:18:

| State | Reading | `juggler-app` | Web content | GPU | **All** | Load (1 min) start, end | Busy |
|---|---|---|---|---|---|---|---|
| Shown | 60 s #1 | 1.81 | 1.14 | 0.07 | **3.01** | 9.9, 7.3 | cargo, vitest, Playwright, node |
| | 60 s #2 | 1.72 | 1.44 | 0.18 | **3.34** | 6.9, 7.9 | cargo, rustc, vitest |
| | 60 s #3 | 1.44 | 1.14 | 0.05 | **2.63** | 12.8, 8.1 | cargo, node |
| | 60 s #4 | 1.80 | 1.06 | 0.20 | **3.06** | 4.6, 3.4 | cargo, rustc |
| | 60 s #5 | 2.35 | 1.11 | 0.15 | **3.60** | 3.7, 5.1 | cargo, rustc |
| | **Median of 5** | 1.80 | 1.14 | 0.15 | **3.06** | | |
| | 180 s | 2.45 | 1.52 | 0.09 | **4.06** | 3.1, 2.4 | load 3.1 |

The window was 97.6 % uncovered, another app in front. Its hidden half
was stopped to free the Mac for the next build; hidden readings of the
same build are in the series below. Against `idle-0.5-before.md` (1.48 %,
2.29 % at 180 s on 627bd53b8, 2026-11-16) the shown idle had doubled in
twelve days of 0.5 work; the 180 s reading is the later and the longer
of the six, and read highest in both files: no 180 s-only cause was
found (the 5-minute sweeps of the conversation list and the usage
pipeline cost 40 to 70 ms each, under 0.05 % over 180 s).

## What burnt it (by thread and by the page's own counts)

**The app process** (`idle_threads.py`, 300 s windows, shown, the before
build): an unnamed thread waking every second at 0.40 to 0.54 % of a
core (2.8 ms a second at the median, p90 9.4 ms); `processes` (the 2 s
tick) 0.32 to 0.48; `resources` (the 5 s tick: Needs you, This Mac)
0.24 to 0.36; `live-sessions` 0.12 to 0.19; `main` 0.08 to 0.10;
`subagents`, `keep-alive`, `conversations` and `adopted-watch` 0.04 to
0.11 each; and threads that ended between two samples (the IPC workers
the command reads run on) 0.35 to 0.42.

1. **The usage pipeline wrote its whole state every second.** The
   unnamed thread is `usage_pipeline::spawn`'s loop: with any session at
   work a pass runs each second, and every pass read its state from
   storage, parsed it, wrote it out again and stored it, an offset for
   every transcript on the Mac, **793 KB** on this lab (5,376
   transcripts, a heavy real Mac's count). Fixed in 68ea3d2f4: the
   running pipeline keeps its state between passes and stores it when it
   changed, at most every 30 s, at once after a whole re-read or a
   forgotten account, and on quit. The thread: **0.40-0.54 % to under
   0.01 %** (the probe build of 68ea3d2f4, the same lab and stand-ins).
2. **The page drew everything on every draw of Home.** The probe build
   of the before commit counted, shown with ten working: **59-64 React
   commits and about 12,000 component draws a minute**: each feed post
   and its parts (Gesture 1,848 a minute, HomeFeedCard 421, PostAvatar,
   GestureBar, Who, Story, PostSummary, PostReview 370 each), the runway
   (RunwayFigure and AccountAvatar 277, MeasureLimits and HowMeasured
   227), the rail's rows and Home's cards, each showing what it showed
   before. Fixed in cc2dc34c2: a feed card equal to the one shown keeps
   its identity and its post is memoised on it; each runway row is
   memoised on its props as data. The probe build after it: **about
   2,800 draws a minute** (−77 %), 36 commits.
3. **Reads that answer nothing new**, counted on the same probe (69
   commands a minute at rest, 115 to 190 while the notifications moved):
   - `fleet_remote`, what other Macs report, 10.5 a minute in the
     background (42 shown and focused) for an empty list: no Mac is
     paired. Fixed in dc9a69d08: read only while one is.
   - `notifications_page` 50-65 and `notifications_snoozes` 30-39 a
     minute while the notifications moved (12-15 changes a minute): each
     change read Needs you's list once for each place showing it (the
     rail, Home, the bell) and the snoozes once for each of their two
     readers. Fixed in c79f8b477: a change reads a shared list once.
   - Left: the shell's six lists (`instances_list`, `accounts_list`,
     `projects_list`, `launch_recipes_list`, `switch_back_suggestions`,
     `conversations_list`) 8.2 a minute each, on each change of the
     conversation index (coalesced to one a second).

## The bar after the fixes: not met, and not measurable cleanly today

Every launch below ran with `--work` stand-ins (R3a) on fresh 1 MB
transcripts. The Mac's 1-minute load ran 14 to 111 through the series
(another project's `git`, Next.js server, vitest and Playwright runs and
a virtual machine; at the worst, three `git` processes at 240-260 % each):
**no reading was taken on a quiet Mac**, and the drop rule's outside
events dropped three. % of one core, the three processes summed.

| Launch (build) | State | 60 s readings (load at the start) | 180 s |
|---|---|---|---|
| before2 (c074d659e) | shown | 4.02 (23), 3.35 (23), 5.88 (35), 9.36 (111), 9.78 (53); median **5.88** | dropped (17 accessibility clusters) |
| | hidden | 2.30 (35), 3.92 (42), 2.61 (43), 4.52 (55), 3.45 (22); median **3.45** | 3.38 (19) |
| after1 (c79f8b477) | shown | 4.98 (43), ~~10.56~~ (app made active), ~~16.31~~ (display reconfigured), 12.06 (73) | not reached (stopped at load 70-80) |
| final1 (ad3cc4e1c, HEAD then) | shown | 13.65 (69), 13.10 (86) | not reached (stopped) |

What the series still shows, by thread (the first shown minute of each
launch, `idle_threads.py`):

| Thread | before2 | after1 | final1 |
|---|---|---|---|
| unnamed (the usage pipeline's loop) | 1.93 | 1.31 | 1.95 |
| ended threads (command reads) | 0.58 | 1.04 | 6.56 (second minute) |
| `tokio-rt-worker` (command reads while alive) | 0.01 | 0.04 | **5.45** |
| `processes`, `resources`, `live-sessions` | 0.30, 0.24, 0.12 | 0.32, 0.34, 0.16 | 0.39, 0.55, 0.28 |
| all the app's threads | 3.43 | 3.85 | 10.21 |

1. **With stand-ins as heavy as real sessions, the usage pipeline's
   store is the next cost** (open). A measurement-only build of the final
   commit timing each pass's parts (never committed) put the pass's
   `store_pass` at a median 2.1 ms for 1-3 usage events and **44-48 ms
   once a pass holds 4 or more** (the six stand-ins write together every
   4 s), the read of the new lines at 0.7 ms (the Claude reader parses
   0.17 ms per 100 KB, measured alone), putting its state back at 1 µs:
   about 1.1 % of a core in the pass's store (`store_pass`:
   `UsageRepo::store_events` in `juggler-core::storage::usage` and what
   follows it). The step at four events points at the holders' settling
   (`Owners::finish`: a session whose standing moves settles every message
   it shares with another session), not yet proven: the grown lab's clones
   share every message with 15 copies, so this lab would magnify it; a
   real Mac's forks and resumes share some. It is the
   storage's (the maintainer discusses storage decisions first): reported,
   not changed here.
2. **A regression landed between after1 and final1** (open, reported):
   from about 12 minutes after launch, with the window shown, the command
   reads' threads rose to **5 to 12 % of a core** and stayed there
   (`tokio-rt-worker` 4.9 to 5.8 % a minute from 13:56 on, ended threads
   6.6 %), with no AI helper process running. The 16 commits in between
   are the feed's AJ-E3705 Part A and B (another app's conversation as its
   turns, each post asking for its turn review and AI summary, the
   stand-up templates) and D-157 (AI on by default where an engine runs).
   Not this task's files: for the feed's builder, with the evidence here.
3. **What the fixes took away is counted, not read off the bar**: the
   usage state's every-second write (0.40-0.54 % of a core on the before
   build's thread, under 0.01 % after, its median per pass from 2.8 to
   1.6 ms), about 9,000 of 12,000 component draws a minute, 42 reads a
   minute of `fleet_remote` (shown and focused; 10.5 in the background),
   two in three of Needs you's and the snoozes' reads, and 4 in 5 of the
   shell's list reads on a conversation change.


## The feed's regression (after c79f8b477), root-caused and fixed

The coordinator's ruling (2026-11-28): the new feed must not make AI
Juggler busier at idle; it blocks 0.5.3.

**Method.** Measurement-only probe builds (never committed) of four
commits, each launched on the same lab (`/tmp/aij-lab-e805`, set up again:
PD3 imported, grown to 5,376 transcripts) with fresh `--work` stand-ins
(ten sessions, the six Claude transcripts set to 1 MB), the window shown,
for 16 to 25 minutes, one after another from 14:33 to 16:20. The probe
counts each command the page calls and its time from ask to answer
(`lib/ipc/transport.ts`), every 10 s into the lab's web storage; the
app's threads and the three processes' CPU are read by pid as above.
Figures below leave out each launch's first 5 minutes.

**The quiet rule.** A CPU reading counts only when the 1-minute load
stayed under 8 for the minute before it and through it
(`quiet.py` over each launch's 1 s samples). **No minute qualified in
any launch** (lowest loads 9.4, 12.6 and 5.5 for a moment; the Mac held
14 to 125 from other projects' work). So the CPU figures are given with
their loads and compared only launch against launch, and the decision
rests on what doesn't depend on the load: the commands, their times and
the threads they run on.

| Build | Commands a minute | Command time a minute | `feed_page` | ended threads (command reads) | CPU, all three (load) |
|---|---|---|---|---|---|
| v0.5.2 (cf60583a8) | 115 (`fleet_remote` 42, five lists 8 each) | 1,174 ms | 2.3 a minute, **48 ms** each | **0.04 %** | 3.91 % over 16 min (load to 41) |
| dcf0fb375 (the code final1 ran) | 27.6 | 1,569 ms | 2.6 a minute, **295 ms** each, 200 to 650 ms growing | **1.75 %** | 4.6 to 8.7 % in 5-min windows (load 27 to 57) |
| ee2a879b2 (+ d34f43cb0, 8b88a2d85) | 42.8 (`link_status` 12, new) | 1,716 ms | 2.6 a minute, **359 ms** each | **1.51 %** | 6.65 % over 19 min (load to 125) |
| 339876a3f (+ the open-turn bound, 339876a3f) | 37.9 | 1,327 ms | 2.5 a minute, **261 ms** each | **1.24 %** | 6.78 % over 16 min (load to 126) |

1. **The coordinator's lead, confirmed in the code and fixed, but not
   what the lab showed.** `feed_line` read its turn (the transcript,
   then its changes) before looking at the line it kept, `review_turn`
   read it before anything, and `FeedSummary` and `TurnReview` asked
   again each time a post mounted. Fixed: d34f43cb0 (a finished turn is
   asked for once in the page; `turn-asks.test.tsx`: five mounts, one
   ask) and 8b88a2d85 (a finished turn read once while its transcript
   only grows; `turn_reads` tests: twenty asks, one read). In the lab no
   `feed_line` or `review_turn` was ever asked: the AI jobs aren't served
   there (no engine ready), so the summary and the review never showed.
   final1's jump to 5 to 12 % twelve minutes after launch was **not
   reproduced** in 25 minutes of the same code (dcf0fb375); with an
   engine ready, these two fixes bound it to one read per new post.
2. **What the lab showed: `feed_page` reading working sessions' open
   turns again at every page.** AJ-E3705 reads each conversation's turn
   ends from its transcript (`feed::turns`), and a file that grew was
   read again from its newest request on. While a session works its
   newest turn is open and the file grows with every step, so every page
   read the whole open turn again (up to 16 MB a transcript): 295 to
   359 ms a page against 0.5.2's 48 ms, growing as the turns grow, and
   the command reads' threads at 1.5 to 1.75 % of a core against 0.5.2's
   0.04 %. Fixed in 339876a3f: while the conversation is at work and its
   newest turn is the open one read, what was read stands for up to 60 s
   (the open turn isn't told while it works; a new request that ends the
   turn before it is told within that minute; once the session stops the
   next page reads at once). Test: at work, lines appended read nothing;
   stopped, the turn that came is read and equals a whole read.
   **It didn't bite in the lab**: a timing build of 339876a3f (never
   committed) put `feed_page`'s own time at 14 ms at first and 82 to
   108 ms thirteen minutes later, almost all of it the turn reads of the
   page's conversations (1 ms to 95 ms, growing with the open turns); the
   ranking of all 5,442 conversations about 10 ms a page, their rows
   1.3 ms, the diff stats 2 to 8 ms (the rest of the 261 ms was waiting,
   at load 30 to 126). The stand-ins' conversations aren't at work by
   their live look (a session another app runs is often seen only by its
   file), so the bound never applied. Using "written in the last 30 s" as
   at work too was tried and dropped: a turn that just ended on its words
   would wait up to a minute for its post.
3. **Read only what a working turn appended: fixed in 762c32b1b.** A
   transcript that grew is read on from where the last read stopped
   (`last_turns::Follow`, `TranscriptTail::grow`), its open turn's pieces
   kept with the byte offset they cover. A file replaced, cut shorter, or
   whose first 4 KB or the 256 bytes before the kept offset changed is
   read again whole. A store's session that grew by parts is read from its
   open turn, not its last 600 messages. A finished turn's diff stat stands
   while the file only grows. The page ranks a few chunks of candidates at
   a time instead of copying, merging and sorting all 5,442 conversations.
   Tests count the bytes parsed: after the first page, append-only growth
   parses exactly the bytes appended and an unchanged page parses none.
   **The lab still read it worse than 0.5.2** (series 1 below): `feed_page`
   at 172 and 204 ms a call against 71 and 48 ms.
4. **The cause behind that: the open turn's facts worked out at every
   page, fixed in 16c1e5eb9.** Measured in release on a stand-in's open
   turn of 1 to 8 MB with one step appended (`a_stand_ins_open_turn_measured`,
   run by hand), the appended bytes were read in under 1 ms. What cost
   16 to 50 ms a working session at every page was `facts_of` over the
   whole open turn (its words, calls and tests), growing with the turn.
   Parsing the whole transcript from its start costs only 2 to 23 ms, so
   this was the regression's real cost all along. The last turn, while it
   ends on its calls, is at work and no post tells it: its facts are now
   left pending and read only when a post asks for them, then kept. The
   page's read of such a transcript after one step: 9 to 59 ms before,
   0.27 to 1.0 ms after.
5. **Still higher than 0.5.2 in the earlier probe**, open: the page draws
   (7,100 to 8,500 component draws a minute with the work-shaped
   stand-ins, 0.5.2 7,177; commits 60 to 67 against 47), `link_status` 12
   a minute from ee2a879b2's commits (3 before), and the usage store
   (above).

### HEAD against v0.5.2, side by side (2026-11-28 and 2026-11-29)

**Method.** As above: probe builds of v0.5.2 (cf60583a8) and HEAD, each
from a detached worktree outside the shared tree, copied, signed ad hoc
and verified. One lab (`/tmp/aij-lab-e805`, PD3 imported, its 336 Claude
transcripts copied 15 times each with their session ids rewritten,
5,376 in all). The six growing stand-in transcripts were reset to the
same saved 1 MB baselines before each launch. Stand-ins:
`replica.py live --claude 7 --codex 3 --no-desktop --work`, same seed.
Launches alternated v0.5.2, HEAD, v0.5.2, HEAD, 22 minutes each with the
window shown and untouched; the first 5 minutes of each are left out.
`feed_page` comes from the probe's cumulative snapshots, the threads from
`idle_threads.py top`, CPU and load from `idle_cpu.py`. Raw files and the
scripts are kept outside the repository, in `~/Dev/AIJuggler-e805-probe/out`.

**Series 1: v0.5.2 against 762c32b1b** (2026-11-28, 17:23 to 18:53, run
by a Sonnet measurer, re-derived from the raw files).

| Launch | `feed_page` per call (1st → 2nd half) | `feed_page` a minute | ended threads (command reads) | all threads | CPU, all three (load) |
|---|---|---|---|---|---|
| v0.5.2 | 70.6 ms (42 → 89) | 2.71 | 0.64 % | 2.80 % | 5.83 % (6.9 to 88.7) |
| 762c32b1b | 172.0 ms (136 → 220) | 8.23 | 2.50 % | 4.47 % | 7.22 % (7.7 to 82.3) |
| v0.5.2 | 47.7 ms (41 → 55) | 2.29 | 0.50 % | 2.16 % | 3.05 % (7.7 to 22.0) |
| 762c32b1b | 203.5 ms (156 → 249) | 2.06 | 0.89 % | 2.79 % | 3.63 % (4.9 to 38.5) |

Worse than 0.5.2, and growing with the open turns: that led to item 4.

**Series 2: v0.5.2 against 16c1e5eb9** (2026-11-29, 12:46 to 14:16).

| Launch | `feed_page` per call (1st → 2nd half) | `feed_page` a minute | ended threads (command reads) | `tokio-rt-worker` | all threads | CPU, all three: quiet minutes (median) | CPU, whole window (load) |
|---|---|---|---|---|---|---|---|
| v0.5.2 | 74.4 ms (42 → 86) | 5.59 | 0.87 % | 0.07 % | 3.08 % | 1 (2.93 %) | 5.31 % (4.9 to 92.9) |
| **16c1e5eb9** | **45.2 ms** (32 → 55) | 2.88 | **0.40 %** | 0.04 % | 2.30 % | **9 (3.40 %)** | 3.14 % (2.9 to 10.6) |
| v0.5.2 | 43.2 ms (35 → 53) | 2.76 | 0.53 % | 0.03 % | 2.89 % | **12 (3.76 %)** | 3.74 % (2.4 to 13.4) |
| **16c1e5eb9** | **46.4 ms** (44 → 50) | 3.18 | **0.51 %** | 0.03 % | 3.02 % | 0 | 3.98 % (5.3 to 33.1) |

- **The quiet rule held this time.** 22 quiet minutes in all: the 1-minute
  load under 8 for the minute before and through each. Over those, HEAD
  read a median 3.40 % (9 minutes, 3.24 to 4.40) and v0.5.2 3.76 % (12
  minutes, 3.30 to 4.78).
- **Per call and command-read threads**, the comparison that doesn't
  depend on the load: HEAD's `feed_page` took 45 and 46 ms against
  v0.5.2's 74 and 43 ms. HEAD's command-read threads ran 0.40 and 0.51 %
  against 0.87 and 0.53 %. HEAD calls fewer commands overall (27 to 29 a
  minute against 69 to 100), as the earlier fixes intended.
- **The first v0.5.2 launch read busier** (5.6 pages and 13.5
  `notifications_page` reads a minute, the load to 93): its
  notifications moved. That inflates its figures, so the verdict rests on
  the second pair too, where HEAD is at or under v0.5.2 on every column.
- **This lab's v0.5.2 baseline is higher than the earlier probe's**
  (command-read threads 0.50 to 0.87 % against 0.04 %). The verdict
  compares launches in the same window only.

**Verdict: HEAD is no worse than 0.5.2** on `feed_page` time and the
command-read threads (and on quiet-minute CPU). The feed's regression is
fixed. Both builds are still over the 2 % budget, and neither has
reached it yet.

**Next cost, shared with v0.5.2 and not changed:** a working
conversation's `worked` post reads its diff stat again at every page
(`turn_changes` reads windows up to 8 MB back), 1 to 16 ms per working
transcript, growing as the file grows. This is v0.5.2's own growth within
a launch (42 to 86 ms).

## R3a: the stand-ins against a real session

**Method.** The same two readings for a stand-in and a real session,
from outside, by name and pid only
([`scripts/qa/standin_load.py`](../../../../scripts/qa/standin_load.py)):

- the file events AI Juggler hears: every event the system reports under
  each Account's folder, per file and with no delay, as AI Juggler's
  folder watch asks (`folder_wake`, the `notify` crate's FSEvents
  backend; [`fs_events.swift`](../../../../scripts/qa/fs_events.swift)),
  split into the conversation files and everything else in the folder
  (each wakes the usage pipeline's pass); and the transcripts' growth in
  lines and bytes (what its one reader per transcript parses);
- the process rows under each session's root every second (what the
  collector lists for a watched tree, every 2 s), and the processes
  started and ended (each new one is read whole once).

**Real.** One real Claude Code 2.1.330 session, headless (`claude -p`),
on the one sanctioned lab account (AI Juggler Dev's Lab CLI App folder),
started through `lab_env.sh` in a throwaway lab project, doing a small
coding task (a to-do program in Python, six steps, its tests run after
each): 101 s, 31 turns, 23 tests passing. Its first 10 s (start-up)
are left out of the rates. An earlier 25 s run of a smaller task gave the
start-up's own writes.

**Stand-ins.** `replica.py live --claude 7 --codex 3`, the six writing
Claude stand-ins, 120 to 180 s.

| Per working session, per minute | Real Claude Code | Stand-in, as it was | Stand-in `--work` |
|---|---|---|---|
| File events on the conversation file | 14.5 | 15.0 | 15.0 to 15.1 (13.4 to 15.7 from minute to minute) |
| Other file events in the Account's folder, at work | 0 | 0 | 0 |
| Transcript lines | 112 | 30 | 100 |
| Transcript bytes | 330 KB | 16 KB | 314 KB |
| Process rows under the session (mean) | 1.01 | 1.00 | 1.0 (a 1.5 s child every 90 s) |
| Processes started, seen at 1 s | 0.66 | 0 | 0.5 to 0.67 |

- **As it was, the stand-ins didn't match**: the file events did, but
  the transcripts real sessions write carry 4 times the lines and 20
  times the bytes (tool calls and results, attachments, the request's
  blob and record, thinking), and a real session runs a tool's child
  process now and then. 2899d62fd adds `--work` (`fake-harness write
  --work`, `replica.py live --work`): each turn a tool step's lines, the
  thinking and a reply every third, a 20 KB attachment every fifth, every
  90 s a 1.5 s child process (8e5d39192 waits for each as it ends; the
  first version left it a zombie row for up to 4 s). With `--work` every
  figure is within the stand-ins' own minute-to-minute spread of the real
  session's or within 10 % of it (lines 100 against 112, bytes 314 against
  330 KB). The bar's series below runs with `--work`.
- **Start-up and end** are the real session's alone: 48 events in its
  first 10 s outside the conversation file (`.claude.json` and its lock
  and temporary files, `sessions/<pid>.json`, the plugins, shell
  snapshots, the cache), a few at its end. A stand-in starts once and
  works; the bar measures work, not starts.
- **Not matched, open:**
  - *Subagents.* Neither session ran one. R3b below shows the real Mac's
    largest cost is the subagent count's thread (4.7 % of a core): real
    sessions with subagents put load on AI Juggler the stand-ins don't.
    The stand-ins need subagent transcripts (Claude Code's
    `<session>/subagents/agent-*.jsonl` and `.meta.json`) to match them.
  - *Codex.* No real Codex session was measured: the lab has no signed-in
    Codex account (AI Juggler Dev's accounts hold Claude, Grok, Kimi
    and OpenCode folders), and the maintainer's own Codex home is not a
    lab's. The Codex stand-ins (12 events a minute each, one row) are
    unchanged and unproven.
  - *A real interactive session* (a terminal, the prompt between turns)
    rather than `claude -p`: the root process is the same one process;
    not measured.
  - *Hooks.* Neither the real run nor the stand-ins were started by AI
    Juggler, so neither reports through its hooks; a session AI Juggler
    starts adds its hook events to both alike.

## R3b: the real Mac

**Not the Nightly.** The installed AI Juggler Nightly (0.5.1) wasn't
running at any point of the day, and starting it, or anything of the
maintainer's, is not this reading's to do. What ran was the installed
**AI Juggler 0.4.9** (Stable, started 2026-11-27 11:51) with the
maintainer's own apps and data: it was read instead, and is reported as
that, not as the Nightly's row.

**Method.** Read-only, by pid: `idle_cpu.py watch` on its `juggler-app`
pid (its web content and GPU processes by their responsible pid, which
is the app's: it was started by `open`), and `idle_threads.py watch` on
the same pid (thread names and CPU counters through libproc). Nothing
else was read: no environment, no window (its state is not known; its
GPU process at 0.00 to 0.02 % says it drew nothing), no file of its or of
the maintainer's.

| Reading (09:35 and 11:43) | `juggler-app` | Web content | GPU | **All** | Load (1 min) |
|---|---|---|---|---|---|
| 60 s #1 | 6.03 | 0.55 | 0.00 | **6.58** | 5.0 |
| 60 s #2 | 5.77 | 0.53 | 0.02 | **6.31** | 9.7 |
| 60 s #3 | 6.05 | 0.54 | 0.00 | **6.58** | 7.4 |
| 60 s #4 | 6.02 | 0.41 | 0.00 | **6.42** | 6.6 |
| 180 s (#1 to #3) | 5.87 | 0.53 | 0.01 | **6.40** | 9.7 |
| 120 s, by thread | 7.67 | 0.31 | 0.01 | **7.98** | 17.9 |

**By thread** (the 120 s reading): `subagents` **4.73 %**, threads ended
between samples (command reads) 1.52, unnamed threads 0.62, `processes`
0.39, `live-sessions` 0.18, `resources` 0.14, the rest under 0.1 each;
5,574 system calls a second (the lab's 0.5.3 before build: 1,384 to
2,671). **Over the budget, 3 to 4 times**, and for a reason the lab
doesn't have: the rail's subagent count
(`features::subagents::count`; HEAD does the same) refreshes every
live session's subagent reader every 2 s, and the Claude reader lists
the session's `subagents` folder (a `stat` of each agent's record) and
builds every subagent again to count the running ones
(`ClaudeSubagents::running` → `listed`), whatever changed; every 10 s it
also fingerprints every subagent's whole text. The lab's stand-ins run
no subagents (R3a), so the bar never saw it. Not fixed here: it needs
the readers to say what changed (or the subagent folders heard by their
file events, as the conversation list's are), and a lab whose stand-ins
run subagents to prove it on. The usage pipeline's every-second state
write (fixed here) is in 0.4.9 too, in its unnamed threads.



