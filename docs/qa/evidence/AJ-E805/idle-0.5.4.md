# AJ-E805 R3: the subagent count's thread, 0.5.4

2026-11-30, reviewer claude-opus (the 0.5.4 AJ-E805 builder). Follows
[`idle-0.5.3.md`](idle-0.5.3.md) R3b: on the real Mac the rail's subagent
count (`features::subagents::count`, the `subagents` thread) read 4.73 %
of a core, 3 to 4 times the whole budget, and the lab never saw it because
its stand-ins ran no subagents (R3a). The usage store's ~1.1 % is in
[`store-pass-proposal.md`](store-pass-proposal.md) (a proposal only:
storage is discussed with the maintainer first).

## What it did

Every 2 s the count refreshed every live session's subagent reader. The
Claude Code reader listed the session's `subagents` folder (a `stat` of
every agent's meta), then built every subagent again to count the running
ones (`ClaudeSubagents::running` → `listed`), whatever changed. Every 10 s
the details pass read on every agent's own transcript (a `stat` each),
listed every subagent with its details, fingerprinted every subagent's
words (`clean::Cleaned::all`), and every 15 s took the reader's whole
checkpoint and printed it byte by byte to find an unchanged one.

## What changed (commits)

| Commit | Change |
|---|---|
| bfeb7d493 | `SubagentReader::revision` (juggler-adapter): a number that moves whenever what a reader answers may have changed. `file_stamp`: a record's size, time and identity say whether it changed since it was read; a time within 2 s of its read isn't trusted (a coarse clock's tick). Claude Code: the folder is listed again only when its stamp moved or a minute after the last listing; in between only the open agents' metas (whose `stoppedByUser` can still change how they stand) and untimed transcripts are looked at; how many run is counted once whenever a start, a name, an end, a file or a meta changed. Codex, Kimi Code, Grok Build and OpenCode say their revision too, and read Kimi's `state.json`, each Grok meta and OpenCode's store again only when their stamps moved. `TranscriptTail::taken` tells a tail's change without comparing logs. |
| 04639c591 | The count is taken again, and the details pass lists, redacts and keeps the commands again, only when the reader's revision moved; a checkpoint is taken only when it moved since the last one. |
| db21b1d53 | The replica's working Claude stand-ins run subagents as Claude Code does (`replica.py live --work --subagents N`, below). |
| e60e911ae | The details read passes over an ended agent once its transcript was read to its end after it ended, until the folder is next listed (at least every minute). |
| 753243030 | The details pass saves a live session's index at most once a minute (the tab's own reads still every 15 s), and a reader that says its revision moved isn't printed. |
| fb7e72f28 | The `--work` stand-ins' responses and subagents carry ids of their own (they shared them: found by the store's probe). |

Behaviour kept: the counts and the rows. Tests: every existing subagent
test passes (adapters 28 of the `subagents`/`file_stamp` filter, the whole
adapters library, the app's 40, `subagents_count`, `subagents_open`);
new ones prove a still session is not read again (the folder isn't listed,
the revision stands, nothing is counted, listed or saved again over five
passes) and that what changed is picked up at once (an end in the session's
transcript, a new agent's files, a grown agent transcript, a meta rewritten
in place for an open agent; an ended agent's late line at the next
listing). What can now be up to a minute late: an *ended* agent's meta
rewritten in place, or a line appended to an ended agent's transcript, in
the Subagents tab; neither changes a count.

## The reader alone (`subagents_cost`, release, synthetic files)

`cargo run --release -p juggler-adapters --example subagents_cost -- N KiB`,
one session, its folder's time a minute old, 10 % of its subagents running:

| Subagents | Count pass at rest, before | After |
|---|---|---|
| 275 (200 KB each) | 555 µs (refresh 451, running 104) | 60 µs |
| 1,000 (50 KB each) | 2.74 ms (refresh 2.20, running 0.54) | 133 µs |
| 400 (40 KB each) | | 74 µs; details read at rest 0.29 ms (the 40 running agents' transcripts) |

The details pass's listing (0.66 ms for 400) and checkpoint (3.9 ms,
4.7 MB) now run only when the revision moved, the checkpoint at most once
a minute while only the rail follows the session.

## The lab

**Stand-ins with subagents.** R3a measured the stand-ins against a real
session without subagents; real Claude Code keeps each subagent beside the
session (`<id>/subagents/agent-<id>.meta.json` and `.jsonl`), starts it
with an `Agent` call answered `async_launched` with its `agentId`, and
ends a background one with a `<task-notification>`.
`fake-harness write --work --subagents N` writes exactly that: N finished
subagents from before the run (start, answer, a 40 KB transcript of tool
steps), then a background one started every fifth turn (every 20 s), which
writes a tool step into its own transcript every turn and ends after 15
turns: two or three run at once. Placeholder words only. The real Mac's
subagent records were not read (its readings are by pid, and not this
task's to take): N is a stand-in for "a long-lived session with hundreds
of finished subagents", not a measured count.

**Method.** One lab, `/tmp/aij-lab-e805b`: `lab_scenario.sh setup PD3
--import` (the replica: 7 Claude and 2 Codex Accounts, 340 conversations),
snapshotted (`cp -c`) and restored before every launch, so every build
starts from the same files and data folder. Stand-ins: `replica.py live
--claude 7 --codex 3 --no-desktop --work --subagents 400` (six working
Claude stand-ins, one resumed and idle, three Codex): 2,406 subagent
records at the start, 2,598 at the end. Builds: the Dev edition's release
build (`scripts/build_dev_app.sh`) of each commit from a detached worktree
outside the shared tree, copied, signed ad hoc and verified (`codesign
--verify --strict --deep`). Launch as `idle_bar.sh` launches (the binary,
`lab_env.sh`'s clean environment, the lab's `HOME`), by pid only; 150 s to
settle, then one 480 s window; the app's threads every second
(`idle_threads.py`), its three processes (`idle_cpu.py`), the 1-minute
load every 10 s. The window was left as it opened. The driver was a
scratch cut-down of `idle_bar.sh` (launch, settle, one window, `top`;
not kept); the raw files (thread and process samples, loads, logs) are
in `~/Dev/AIJuggler-e805-054-out`, outside the repository.

**The Mac was not quiet**: other sessions' builds, a `verify-static`, and
Spotlight at 290 % for a while; the 1-minute load averaged 13 to 17 (to
23). A thread's CPU time is its own, so the `subagents` thread compares
across launches under that load; the processes' totals are given with the
load and are not bar readings.

| Build | `subagents` thread | its 10 s steps (count passes / with a details pass) | all threads | all three processes | load (mean, max) |
|---|---|---|---|---|---|
| before, 71ff80209 | **0.316 %** | 0.20-0.25 / 0.32-0.39 | 2.76 % | 3.47 % | 17.2, 22.5 |
| after, db21b1d53 | **0.196 %** | 0.08-0.10 / 0.25-0.31 | 2.75 % | 3.34 % | 13.0, 23.4 |
| after2, 753243030 (+ the store probe, below) | **0.121 %** | 0.05-0.07 / 0.12-0.26 | 2.74 % | 3.42 % | 6.9, 8.3 |

- **The `subagents` thread: 0.316 % → 0.121 % of a core (−62 %)** with
  2,400 to 2,600 subagents on six working sessions. The count's own 2 s
  passes went from 0.20-0.25 % to 0.05-0.07 % (they look at a few files
  now); what is left is the 10 s details pass of sessions whose subagents
  are at work (a working stand-in starts one every 20 s and two or three
  run at once, so its revision moves at every pass, and its 400 subagents
  are listed and their words fingerprinted again: 0.66 ms for 400 in
  `subagents_cost`), plus the checkpoint once a minute.
- **after2 was the store probe's build** (753243030 with timers in the
  usage store, `store-pass-proposal.md`): the timers are in the usage
  pipeline's thread, not this one. Its run had the quietest Mac of the
  three (load 6.9): the `subagents` thread's CPU time is its own either
  way.
- **The stand-ins in these three runs shared their responses' ids** (a
  stand-in bug found by the store probe, fixed in fb7e72f28): it loads
  the usage pipeline's thread (`-`, 1.7 to 1.8 % here), not the
  subagent reader, which reads each session's own folder. The three
  runs are alike in it.

**A fourth launch, for the store's probe** (`store-pass-proposal.md`):
the same after2 build on the lab grown as 0.5.3's (each Claude transcript
copied 15 times, 4,800 in all) with the stand-ins' ids fixed (fb7e72f28),
load 4.6 (5.7): the `subagents` thread read 0.168 %, the usage
pipeline's thread 0.27 % (1.82 % with the colliding ids), all threads
1.83 %, the three processes 2.60 %. The `subagents` thread is higher than
after2's 0.121 % on the small lab because each pass looks up every live
session's conversation among all 4,800 (`conversation_of` walks the
index); not measured apart.

## What this says about the real Mac

Not measured here, and not this task's to take: the real Mac's readings are
by pid on the maintainer's own build. What the lab says about them:

- The cost that scaled with every subagent of every live session on every
  2 s pass is gone: a session whose records stand still now costs a
  `stat` of its transcript and its folder and one per open agent, whatever
  its history (1,000 subagents: 2.74 ms → 0.13 ms a pass). That was the
  shape R3b pointed at (`ClaudeSubagents::running` → `listed` and the
  folder's listing).
- What remains scales with the subagents of the sessions *at work*, every
  10 s (the details pass's listing and redaction), and once a minute (the
  checkpoint). A real Mac with many long sessions mostly at rest gains the
  most; one with several working sessions of thousands of subagents each
  keeps a share of the details pass.
- **Open (maintainer step):** the real Mac's `subagents` thread on a build
  with these commits, read by pid as R3b was (`idle_threads.py watch`).
- **Open (possible next step, not needed for the lab's numbers):** a
  reader that says *which* subagents changed would make the details pass
  proportional to what changed rather than to how many there are.
- **Open (QA tool):** the stand-ins' default turn (without `--work`)
  still names its responses `msg_<turn>`, the same in every stand-in; the
  bar runs `--work`, which fb7e72f28 fixed.
