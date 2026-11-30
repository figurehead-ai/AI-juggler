# AJ-E805 R3: the usage store's pass, profiled, and a proposed change

2026-11-30, reviewer claude-opus (the 0.5.4 AJ-E805 builder). **A proposal
only: no storage code is changed.** Storage decisions are discussed with
the maintainer first. Follows [`idle-0.5.3.md`](idle-0.5.3.md) finding 1:
the pass's `store_pass` at a median 2.1 ms for 1 to 3 usage events and
44 to 48 ms once a pass held 4 or more, about 1.1 % of a core, "pointing at
the holders' settling (`Owners::finish`), not yet proven".

**Decision (the coordinating session, 2026-11-30):** filed as low priority, with no storage change now. The proven cause in the lab was the stand-ins' shared message ids (fixed in the lab tool, fb7e72f28); with real-shaped ids the pass costs about 2 ms and the usage thread 0.27 %, so the change saves nothing measurable. It's taken up again only if a real-Mac reading shows the step.

## Summary

- **Cause, proven:** `Owners::finish` settles again *every* shared message
  of each session whose standing moved. A session with no message of its
  own (every message it holds, another session holds too) has its last
  message in its rank (rule 3 of `Span::rank`), so each new message moves
  it, and every pass it writes in re-settles its whole shared history:
  about 10 µs a message (two holder queries, the holders' standings, and
  the row's find, detail check and move), growing with the history.
- **Why the lab hit it every pass: a stand-in bug, fixed (not storage).**
  The `--work` stand-ins named every response `msg_<start second>_<turn>`;
  started in the same second, all six wrote the same ids, so every
  response was a copy six sessions shared, no stand-in ever had a message
  of its own, and each one's every pass re-settled everything. Real
  responses' ids are unique. Fixed in fb7e72f28 (the ids carry the
  session's id).
- **With unique ids (real-shaped), on the grown lab** (4,800 transcripts,
  every original shared with 15 copies), no standing moved in 317 passes:
  a 24-event pass took a median **2.0 ms** of CPU (p90 4.4), and the
  usage pipeline's thread (`-`) read **0.27 %** of a core against **1.82 %**
  with the colliding ids. So the 0.5.3 lab's ~1.1 % was the stand-ins'
  artifact; on a real Mac the expensive path runs only while a session
  writes nothing but messages another session holds too (rare: a copy
  writes its own messages from its first new turn).
- **Proposed change:** when a session's only move is a later last message
  and it had and has no message of its own, its rank only got worse, so
  only the shared messages it *keeps* can change keeper: settle those, not
  every message it shares; and settle each message with one read of its
  holders. No schema change is needed for the first part; an index on
  `usage_events(account, session)` makes "the messages it keeps" one
  indexed read (an additive index, built once at the next open).
- **Expected saving:** none measurable on real-shaped load (already
  ~2 ms a pass); in the shape that hits it, an estimated 58 ms → 10 to
  15 ms a pass (below). It removes a cost that grows with a session's
  history, not a cost the bar sees today: **low priority**, for the
  maintainer to weigh. **Risk:** the keeper rule's answer
  must stay what a brute-force reading over every holder gives
  (`usage_owners_props.rs`, `usage_copies.rs` already check it; one more
  case below). **Migration:** none, or the one additive index.

## Method

A measurement-only build (never committed) of 753243030 with timers in
`UsageRepo::store_events` (opening the transaction, the body, the commit,
and the thread's own CPU time by `clock_gettime(CLOCK_THREAD_CPUTIME_ID)`),
in `store_in` (each event's holder look-up, find, offer, insert and detail;
the statements' preparation; `Details::new`), in `Owners::finish` (the
recount, the sessions touched and moved, the shared keys each moved
session listed, the keys settled, the standings read and counted) and in
the pipeline's `store_pass` (the storage lock's wait, the store, what
follows). Each pass printed one line to the app's log. Launched on the
lab as [`idle-0.5.4.md`](idle-0.5.4.md) describes, with the stand-ins
writing (`replica.py live --claude 7 --codex 3 --no-desktop --work
--subagents 400`).

**Two runs** of the probe build, the same stand-ins (six working Claude,
one idle, three Codex), 480 s windows after settling:

| Run | Lab | Stand-ins' ids | Passes | 1-3 events: CPU median (p90) | 4+ events: CPU median (p90) | standings moved (4+) | keys settled a pass | store CPU over the run | `-` thread |
|---|---|---|---|---|---|---|---|---|---|
| after2 | PD3, 340 conversations | colliding (the bug) | 269 | 0.54 ms (0.95) | **57.7 ms** (65.2) | 4 in 169 of 175 | ~5,500 (49.6 ms; 11,100 holder queries, 28.1 ms) | 10.0 s | 1.82 % |
| probe-grown | PD3 grown ×15, 4,800 | unique (fb7e72f28) | 317 | 0.78 ms (1.63) | **2.0 ms** (4.4) | none | 0 | 0.66 s | 0.27 % |

The colliding run reproduces 0.5.3's figures (2.1 ms for 1-3 events,
44-48 ms for 4 or more) and their step: a pass with 4 or more events is
one where the stand-ins' turns met, and each stand-in in it moved.
In both runs CPU time was within a few percent of wall time in the body,
and the storage lock was waited on for over 1 ms twice in 350 takes.
The commit's wall time was 0.1 to 1 ms at the median, with 37 spikes
over 5 ms (to 43 ms wall, 16 ms CPU) in the grown run: SQLite's
automatic WAL checkpoint, run by whichever commit crosses its page
count; a separate, small cost (about 0.1 % of a core at most here), not
part of this proposal.

## The cause, step by step

1. Each event's own work is small: the holder look-up, find, offer, insert
   and detail together took 0.2 to 0.4 ms for a 24-event pass; preparing
   the statements 0.3 ms; `Details::new` 0.02 ms; the commit 0.1 to 0.5 ms
   (WAL, `synchronous=NORMAL`). CPU time equalled wall time: no lock wait
   and no disk wait (the storage lock was taken at once, 0.00 ms).
2. All the rest was `Owners::finish`: in every slow pass four sessions'
   standings moved (`moved=4`), each listed its ~5,300 shared keys
   (`shared_keys`, 4.4 to 5 ms for the four) and the ~5,300 distinct keys
   were settled (`settled`, 48 to 56 ms: 10,600 holder queries, 28 to
   31 ms of them).
3. Why they moved: `Span::moved_from` counts a change of the last message
   for a session with no own start (`own_start` none), since rule 3
   ranks such sessions by it. A session that writes only shared messages
   never gets an own start, so every pass it writes in moves it.
4. Why that is wasteful: rule 3 prefers the *earlier* last message, and a
   last message only grows, so such a move only makes the session a worse
   keeper. A message it doesn't keep can't come to it; only the ones it
   keeps can go. `finish` settles all of them anyway.

## The proposed change

In `juggler-core::storage::usage::owners` (and only there):

1. **A narrower re-settle for a later last message.** In `finish`, for a
   touched session whose `first` and `own_start` didn't change, whose
   `own_start` is none, and whose `last` grew: settle only the shared
   messages whose row is on this session now (it keeps them), instead of
   every shared message it holds. Every other move (a new or earlier
   first, an own start that came, went or moved) keeps today's full
   re-settle. Today's rule and its answers don't change; only which
   messages are looked at again.
   - *How "the ones it keeps" are found:* the rows `usage_events` holds
     for its account and session whose key another session holds too.
     Today `usage_events` has no index on `(account, session)`
     (`idx_usage_acct_ts` is `(account, ts)`), so either an additive
     `CREATE INDEX IF NOT EXISTS idx_usage_events_session ON
     usage_events(account, session)` in the derived set (built once at
     the next open: no data changes, nothing to move back from), or,
     without it, the shared keys from `usage_holds` (as today) each
     checked against its row's session (one indexed point read, about a
     tenth of a settle).
2. **One read of a message's holders per settle.** `settle` reads the
   holders (`holders`) and then the same rows again for their accounts
   (`holding_accounts`); `Rows::give` then reads each account's row. One
   read gives both, halving the holder queries (28 to 31 ms of the 48 to
   56 ms above).
3. Not proposed: changing the rule itself (which session keeps a
   history) or the tables' shape. The rule's known limits are pinned by
   tests and the maintainer ruled on them; this change keeps every
   answer.

## Expected saving

- **Real-shaped load:** nothing measurable; no standing moved in 317
  passes, and a pass is ~2 ms.
- **The shape that hits it** (sessions with no message of their own that
  keep writing shared messages; the colliding stand-ins): each of the four
  moving sessions settled every one of its ~5,500 shared keys; with the
  narrowing, each settles only the keys it keeps (the keys are kept once
  among the six, so at most the ~5,500 together, and fewer once a keeper
  flips), and with one holder read per settle each costs about 6 µs
  instead of 9. Estimated 58 ms → 10 to 15 ms a pass; not measured (no
  storage code was changed). The rule still moves every key when its
  keeper really changes; that work is the rule's, and stays.

## Risk

- **The answer must not depend on which messages are looked at.** The
  narrowing is safe only if a session whose rank got worse can't gain a
  message: true for rule 3 alone (a larger last never ranks better), and
  the narrowing applies only when nothing else in its standing moved. A
  wrong case would leave a message on a session that should have lost
  it. `usage_owners_props.rs` (random trees of copies and forks, read in
  random passes and orders, against a brute-force reading of the rule)
  and `usage_copies.rs` (copies across accounts) check exactly this; add
  a case where several sessions with no own messages write the same
  messages in turns (the stand-ins' shape), each pass checked against the
  brute force.
- **A message another session still holds after its keeper left** keeps
  today's path (a removal re-settles through `Removed`).
- **The index** costs write time on every insert into `usage_events`
  (one more B-tree) and some disk (a key per row); its build at first
  open takes seconds on a large store. The variant without it costs a
  point read per shared message instead of a settle.

## Migration

None for the narrowing and the single holder read (query and code only;
an older build reading the same store gives the same answers, since the
rows end up where the rule puts them either way). The optional index is
additive (`CREATE INDEX IF NOT EXISTS` in the derived set, as
`idx_usage_holds_*` are), dropped by nothing, harmless to an older build.

## Raw

Probe lines: `~/Dev/AIJuggler-e805-054-out/*.log` (`probe-store`,
`probe-pass`, `probe-parts`, `probe-lock`), outside the repository; the
probe's patch is not committed.
