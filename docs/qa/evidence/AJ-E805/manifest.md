# Evidence manifest — AJ-E805

Task: `docs/tasks/E8-validation-visual-performance-quality.md` AJ-E805
(performance budgets and load proof at 10 Accounts / 50 Instances).
2026-10-19, reviewer claude-opus.

Machine: Apple M5 Ultra, 30 cores, 96 GB, macOS 27.0.1. UI timings run
in headless Chromium against the production build (`pnpm preview`) with
the mocked bridge; backend timings run in debug test builds (slower than
release, so conservative).

Fixtures: `ui/tests/visual/fixtures.ts` `atScale` (10 Accounts over
three Providers, 50 Instances in every status, 20 Projects; sha256
`7334cefed416…`), `crates/juggler-app/tests/load_budgets.rs` `seed()`
(the same shape in a real store), and the 500-turn pack built from the
handover `pack_v1` fixture in `crates/juggler-handover/tests/pack_load.rs`.

Logs: [`load-gate.txt`](load-gate.txt) (one `just load-gate` run),
[`ui-load.json`](ui-load.json) (the UI table, every run),
[`regression-selftest.txt`](regression-selftest.txt) (the >10 % rule
bites), [`polling-audit.txt`](polling-audit.txt), captures under
[`visual/`](visual/).

This is the first run of the fixture, so it is the baseline
(`ui/tests/visual/load-baseline.json`). Earlier scale figures in the
reviews were estimates, and nothing here is quoted from them.

## Measured budgets

| Budget (Req.1, Req.3) | Target | Measured (median of 5 unless noted) | Verdict |
|---|---|---|---|
| Cold start to interactive | < 2.5 s | Backend share 17 ms (open and migrate the seeded store, read the 50 Instances and 20 Projects) + webview share 64 ms (fresh browser context each run, navigation to painted rail) = **~81 ms**. The release app in WKWebView on the reference Mac is not measured yet (maintainer step below) | PASS (Inferred) |
| Rail render, 50 rows | < 300 ms | **41 ms** (Instances tab click to all 50 rows painted); scroll to the last Instance **16 ms** | PASS |
| Inspector selection to paint | < 200 ms | **34 ms** (row click to the inspector showing that Instance's Project; each run lands on a different Project) | PASS |
| Search over 50 Instances | (rail budget) | **8 ms** (typing to a filtered board) | PASS |
| Cleanup inventory | (rail budget) | **33 ms** (open the Cleanup centre at scale) | PASS |
| Terminal input echo, local | < 50 ms | **0.32 ms** median, 0.33 ms p95 over 20 writes (dock write → bytes back through a real PTY → readable by the terminal snapshot) | PASS |
| Switch pack assembly, 500 turns | < 5 s | **7.4 ms** full pack, **4.4 ms** distilled (1.36 MB of turns, redacted, written to disk; no credential pattern in the output) | PASS |
| Orphan detection | < 10 s after the grace window (D-22) | Surfaced **10.13 s** after the harness exited: the settled 10 s grace (AJ-E410) plus **0.13 s** detection. See the note below | PASS (D-22: < 10 s after the grace window) |
| Idle CPU, 10 live Instances | < 2 % | **0.39 %** (10 quiet PTY Instances under the supervisor plus the app's 2 s per-tree tick for 30 s; every tree asserted sampled) | PASS (backend proxy) |
| Memory excluding children | < 600 MB | **20 MB** resident for that backend process | PASS (backend proxy) |

## Claims

| Claim | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|
| Req.2: a load fixture seeds 10 Accounts, 50 Instances (mixed statuses), 20 Projects and 500-turn transcripts, and an automated test drives rail scroll, inspector switching, search and the cleanup inventory | Req.2 | `ui/tests/visual/load.spec.ts` (10 tests), `load_budgets.rs` (3), `pack_load.rs` (1); all in `just load-gate`. The UI spec also runs in every full Playwright run, holding the SPEC budgets | PASS | 2026-10-19 | claude-opus |
| Req.3: no watcher or poll under 1 s without a named requirement | Req.3 | `scripts/polling_audit.py`, run by `just verify`: 36 timers and sleeps, 11 under 1 s, each with a `poll:` note naming its requirement and bound (stop ladders, retry loops, the pairing exchange while the wizard is open, the AJ-E405 300 ms recovery drain); 0 unexplained | PASS | 2026-10-19 | claude-opus |
| Req.3: idle CPU and memory measured and recorded | Req.3 | Backend proxy above. The release app with 10 live provider Instances is a maintainer step | PARTIAL | 2026-10-19 | claude-opus |
| Req.4: a regression over 10 % fails unless waivered with a task ID and expiry | Req.4 | `regression-selftest.txt`: baseline 20 ms against a real 42 ms → FAIL; with an unexpired AJ-E805 waiver → PASS; same waiver expired → FAIL; baseline restored → PASS. A 5 ms floor keeps sub-10 ms readings from failing on timer jitter. The rule applies only under `just load-gate` (the baseline is this Mac's); other runs hold the SPEC budgets | PASS | 2026-10-19 | claude-opus |
| Req.5: the gate report shows measured values | Req.5 | The table above is measured. `docs/plan/QUALITY.md` lists only the targets and points here | PASS | 2026-10-19 | claude-opus |
| Visual: rail and inspector under the load fixture at 1440x900 and 1024x680, both themes; no layout collapse, skeletons resolve | Visual | `visual/load-{dark,light}-{1440x900,1024x680}.png`; each asserts no horizontal overflow, rows over 150 px and the inspector over 280 px wide, no `aria-busy` left | PASS | 2026-10-19 | claude-opus |

## Defects found and fixed by this proof

1. **A live Instance's process rows blinked empty every other tick**
   (`crates/juggler-supervisor/src/supervisor.rs` `refresh_pids`). The
   2 s targeted refresh listed the root pid twice, once as the root and
   once from its tree's own row. sysinfo drops a process that it is
   asked to refresh twice in one call: the second visit finds its
   "updated" mark already used. Rows per tick were `[1,1,1,0,1,0,1,0,1,1,0,1]`,
   so the Processes tab, CPU/RAM stats and the ledger's helper rows
   flickered for every Instance. The fix lists each pid once. Regression
   test: `live_root_stays_sampled_across_targeted_ticks`. The idle proof
   first read 0.39 % with no tree sampled; it now asserts every tree was
   sampled, and reads 0.39–0.51 %.
2. **The Instances tab's accessible name was "!20"** at the default
   rail width (labels hidden, the needs-you badge text won).
   It is now "Instances, 20 need you", with the badge `aria-hidden`
   (`ui/src/components/WorkflowRail.tsx`).
3. The polling audit's first version missed a sleep spelled with the
   full `std::time::Duration` path. The pattern was widened, and the
   200 ms recovery drain it then found is annotated.

## Notes and maintainer items

- **Orphan budget conflict.** E805 Req.1 says orphan detection < 10 s
  after process exit. AJ-E410 settled a 10 s grace before a leftover
  is listed, and pass2/05 §6.3 proposed 30 s. An orphan cannot be listed
  sooner than its grace, so the literal reading cannot pass with any
  grace of 10 s or more. Measured: 10.13 s after exit, which is 0.13 s
  after the grace ended. Recorded as "< 10 s after the grace window" in
  QUALITY.md; the maintainer confirmed that reading (decision D-22,
  2026-10-19).
- **Maintainer steps (reference Mac, release build):** cold start of
  the signed app to an interactive rail; idle CPU and memory with 10 live
  provider Instances over 10 minutes (Activity Monitor or `ps`). Record
  them here.
- The UI timings are taken in Chromium. The app's WKWebView may differ;
  the margins are 5–10× under every budget.
- Every test row in the fixture shows "A0" as the Account initials,
  because the fixture's labels are all "Account NN". This comes from
  the fixture's names, not a product defect.

## The release app (2026-11-13)

Measured on a release build, not the test harnesses: CI's release candidate of main at b281d3ee6 (AI Juggler Dev 0.4.3, release profile, arm64; `rc-dev-app`), on the backend load test's own seeded data folder (`AIJ_KEEP_LOAD_FIXTURE`, 10 Accounts, 50 Instances, 20 Projects; synthetic), each run in a throwaway home, on the reference Mac (Mac17,15, 30 cores, load about 4 from other work). Nothing real was opened; the installed apps were not touched.

| Budget | Target | Measured | Verdict | Date | Reviewer |
|---|---|---|---|---|---|
| R1 cold start to interactive, release build | < 2.5 s | Open (as a double-click: `open -n`) to the main window's "AI Juggler · …" title, which the UI sets once the shell has rendered: **582 ms** median of 5 (552–625), after one uncounted warm-up; of which the system's launch 437 ms and the app 144 ms. [`release-cold-start.txt`](release-cold-start.txt), `scripts/qa/release_cold_start.sh` | PASS | 2026-11-13 | claude-opus |
| R3 memory, release app, excluding children | < 600 MB | **165 MB** resident, idle on the fixture. [`release-idle.txt`](release-idle.txt) | PASS (no live Instance) | 2026-11-13 | claude-opus |
| R3 idle CPU, release app | < 2 % with 10 live Instances | **5.7 %** of one core mean (3.9–8.5 %) idle on the fixture with **no** live Instance: over budget before any Instance is live. The backend alone measured 0.39 % (above), so the cost is in the app process's other work (the UI's refreshes over IPC, the window). The installed beta seen the same day used about 20 % of a core with real data. Not attributed yet: the release binary has no symbols | FAIL | 2026-11-13 | claude-opus |

The idle CPU is a 0.4.x performance bug (D-104: it comes before 0.5 work), reported to the coordinating session on 2026-11-13. With 10 live provider Instances the maintainer's step 8 still applies once it's fixed.

## 0.5.3: R3, R3a, R3b (2026-11-28)

The record: [`idle-0.5.3.md`](idle-0.5.3.md) (method, every reading with
its load, the causes by thread and by the page's own counts). The Mac
was never quiet that day (load 4 to 111 from other projects' work); every
reading carries its load.

| Claim | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|
| R3 idle CPU, shown, 10 sessions, before (c074d659e) | under 2 % on 60 s medians of 5 and 180 s | default stand-ins: 60 s median **3.06 %** (2.63 to 3.60, load 4 to 13), 180 s **4.06 %**; `--work` stand-ins: median **5.88 %**, load 23 to 111 | FAIL | 2026-11-28 | claude-opus |
| R3 idle CPU, hidden, 10 sessions, before (c074d659e) | under 2 % | `--work` stand-ins: 60 s median **3.45 %** (load 22 to 55), 180 s **3.38 %** (load 19) | FAIL | 2026-11-28 | claude-opus |
| R3 idle CPU after the fixes (c79f8b477, ad3cc4e1c) | under 2 %, shown and hidden, the same window | not measured cleanly: 4.98 % (load 43) and 12.06 % (load 73) on c79f8b477, 13.65 and 13.10 % (load 69, 86) on ad3cc4e1c; stopped at load 70 to 86 before any 180 s or hidden reading. Two causes left open: the usage store (about 1.1 %) and a regression after c79f8b477 in the command reads (5 to 12 %, the feed's AJ-E3705/D-157 commits); see the record | FAIL | 2026-11-28 | claude-opus |
| R3 cause: the usage pipeline wrote its whole state each second | the thread no longer does it | 68ea3d2f4: kept in memory, stored at most every 30 s, on a whole re-read, a forgotten account and on quit; the thread 0.40 to 0.54 % to under 0.01 % on the default stand-ins; `usage_pipeline::kept_tests` (3), the usage integration tests (7 files) pass | PASS | 2026-11-28 | claude-opus |
| R3 cause: Home drew every post and runway row on each draw | a post or row draws only when what it shows changed | cc2dc34c2: about 12,000 to 2,800 draws a minute (probe build); `home-feed-draws.test.tsx`, `home-runway-draws.test.tsx` (fail without the memo: 18 and 12 draws) | PASS | 2026-11-28 | claude-opus |
| R3 cause: reads answering nothing new | no read while nothing can have changed | dc9a69d08 (`fleet_remote` only while a Mac is paired: 42 a minute shown to 0), c79f8b477 (a shared list read once per change: 4 reads to 2), 6e30e1088 (an index change reads the projects alone: 5 reads to 1); `paired-macs.test.tsx`, `paged.test.tsx`, `use-app-data-reads.test.ts`, each failing without its fix | PASS | 2026-11-28 | claude-opus |
| R3a the stand-ins' event and process load against a real session | within the run-to-run spread | Claude Code 2.1.330 on the Lab CLI App (`claude -p`, a 101 s coding task) against the stand-ins: file events 14.5 against 15.0 a minute (match); lines 112 against 30, bytes 330 against 16 KB a minute (no match), so `--work` (2899d62fd, 8e5d39192): 100 lines, 314 KB, 15.0 events, rows 1.0, 0.5 to 0.67 child processes a minute against 0.66 (match). Not matched: subagents (none in either), Codex (no lab Codex sign-in), an interactive session, hooks | UNPROVEN | 2026-11-28 | claude-opus |
| R3b the real Mac, read-only by pid | under 2 % | the Nightly wasn't running (not started: not this reading's to do); the installed AI Juggler 0.4.9 with the maintainer's apps: 60 s **6.31 to 6.58 %**, 180 s **6.40 %**, 120 s **7.98 %** (load 5 to 18), its `subagents` thread **4.73 %** (every live session's subagent folder listed and every subagent built again every 2 s; HEAD does the same) | FAIL | 2026-11-28 | claude-opus |

### The feed's regression after c79f8b477 (blocks 0.5.3)

Probe builds of v0.5.2, dcf0fb375, ee2a879b2 and 339876a3f on one lab with
`--work` stand-ins, 16 to 25 minutes each, 14:33 to 16:20; then v0.5.2
against 762c32b1b and against 16c1e5eb9, ABAB, 22 minutes each, on
2026-11-28 and 2026-11-29 ([`idle-0.5.3.md`](idle-0.5.3.md), "The feed's
regression"). **Quiet rule:** a CPU reading counts only when the
1-minute load stayed under 8 for the minute before it and through it. No
minute qualified on 2026-11-28 (load 9 to 126 from other projects'
work), so those verdicts rest on what doesn't depend on the load:
commands, their times, the command-read threads. On 2026-11-29, 22
minutes qualified.

| Claim | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|
| A finished turn's summary and review are asked for once per turn | none asked again for a turn answered | d34f43cb0: `turn-asks.test.tsx` (five mounts: one ask; failing without it). In the lab no `feed_line` or `review_turn` was asked at all (no engine served) | PASS | 2026-11-28 | claude-opus |
| A finished turn is read from its transcript once while the file only grows | no read after the first for an unchanged or grown transcript | 8b88a2d85: `feed::turn_reads` tests (twenty asks, one read; appended lines, none; a file written shorter, one) | PASS | 2026-11-28 | claude-opus |
| A page reads only what a transcript appended | after the first page, append-only growth parses only the bytes appended; an unchanged page none | 762c32b1b: `last_turns::Follow` and `TranscriptTail::grow` (a file replaced, shorter or written over is read whole); tests: about 100 small appends parse exactly the appended bytes per read and equal a whole read at every step; pages over append-only growth parse only what was appended, an unchanged page nothing, and no finished turn's diff stat is read again; 23 conversations paged one and three at a time come once each (the ranking, `top_where`) | PASS | 2026-11-28 | claude-opus |
| A turn at work isn't worked out at each page | the page's read of a working transcript after one step stays flat as the turn grows | 16c1e5eb9: the last turn ending on its calls keeps its facts pending until a post asks; release, a stand-in's open turn of 1 to 8 MB with one step appended: 9 to 59 ms before, 0.27 to 1.0 ms after (`a_stand_ins_open_turn_measured`); `a_turn_at_work_is_read_for_its_facts_only_when_a_post_asks` | PASS | 2026-11-28 | claude-opus |
| The feed doesn't make AI Juggler busier at idle than 0.5.2 | `feed_page` per call and command-read threads no higher than v0.5.2's in the same window | Series 2 ([`idle-0.5.3.md`](idle-0.5.3.md), "HEAD against v0.5.2, side by side"), ABAB, 2026-11-29: `feed_page` **45.2 and 46.4 ms** a call on 16c1e5eb9 against 74.4 and 43.2 ms on v0.5.2; command-read threads **0.40 and 0.51 %** against 0.87 and 0.53 %; quiet-rule CPU (22 quiet minutes) a median **3.40 %** against 3.76 %. Series 1 (762c32b1b) had been 172 and 204 ms, 2.50 and 0.89 %, against 71 and 48 ms, 0.64 and 0.50 %, which led to 16c1e5eb9 | PASS | 2026-11-29 | claude-opus |
| final1's jump to 5 to 12 % twelve minutes after launch | reproduced, then gone | not reproduced in 25 minutes of the same code (dcf0fb375) | UNPROVEN | 2026-11-28 | claude-opus |

**0.5.4 condition (the coordinator's, 2026-11-28):** the remaining usage
store (about 1.1 %), the subagent listing (R3b) and the path to under
2 % may move to 0.5.4 once the feed's regression is fixed and HEAD
measures no worse than 0.5.2. **Met on 2026-11-29** (16c1e5eb9, series
2 above): HEAD is at or under v0.5.2 on `feed_page` time, the
command-read threads and the quiet minutes' CPU. Both builds are still
over the 2 % budget (quiet minutes 3.2 to 4.8 %). Next shared cost: a
working conversation's `worked` post reads its diff stat again at every
page (1 to 16 ms per working transcript, growing with the file).

## 0.5.4: the subagent count's thread, and the usage store (2026-11-30)

The record: [`idle-0.5.4.md`](idle-0.5.4.md) (the subagent count) and
[`store-pass-proposal.md`](store-pass-proposal.md) (the usage store: a
proposal, no storage code changed). One lab (PD3 imported, restored from a
snapshot before every launch), stand-ins that run subagents as Claude Code
does (`replica.py live --work --subagents 400`: 2,400 to 2,600 subagent
records on six working sessions), release builds from a detached
worktree, read by pid. Load 5 to 23 from other work: thread CPU compared,
process totals given with the load.

| Claim | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|
| A still session costs the count a few `stat`s, whatever its history | the folder not listed, nothing counted, listed or saved again while nothing changed; a change picked up at once | bfeb7d493, 04639c591, e60e911ae, 753243030: `a_still_session_is_not_read_again_and_what_changed_is_picked_up`, `a_folder_changed_just_now_is_listed_until_its_time_is_old_enough`, `a_reader_whose_revision_stands_is_not_counted_listed_or_saved_again`, `a_held_back_checkpoint_is_taken_once_its_wait_is_over`, `file_stamp` (3); every earlier subagent test passes. `subagents_cost` count pass at rest: 1,000 subagents 2.74 ms → 0.13 ms, 275: 0.55 → 0.06 ms | PASS | 2026-11-30 | claude-opus |
| The `subagents` thread in the lab with subagents | lower than before, the same stand-ins | 71ff80209 **0.316 %**, db21b1d53 0.196 %, 753243030 **0.121 %** of a core (480 s windows) | PASS (lab) | 2026-11-30 | claude-opus |
| R3b the real Mac's `subagents` thread on a build with these commits | well under 4.73 % | not taken (the maintainer's build, by pid) | OPEN | 2026-11-30 | claude-opus |
| The usage store's ~1.1 % (0.5.3 finding 1) | a proven cause | `Owners::finish` re-settles every shared message of a session with no message of its own at every new message; the 0.5.3 lab hit it every pass because the `--work` stand-ins shared their response ids (fixed in fb7e72f28). Probe: 57.7 ms a 24-event pass with the colliding ids, **2.0 ms** with unique ids on the grown lab; the pipeline's thread 1.82 % → **0.27 %**. A narrower re-settle proposed for the rare real shape | PASS (cause); change proposed, not made | 2026-11-30 | claude-opus |
