# The journal gaps the feed needs (AJ-E3704): the schema proposal

> Status: proposal, 2026-11-30 (0.5.4, Opus). Written before any build, as AJ-E3704 asks. The gaps are from [`docs/research/home-feed/events.md`](../research/home-feed/events.md) §7: G2, G3, G6 and G7.

## The short version

| Gap | What the feed can't say today | What it needs | Schema |
|---|---|---|---|
| **G2** a switch's completion time | "moved at 9:58 AM": the edge keeps only `created_at` (when it was staged) | `switch_edges.state_changed_at`, written by each state transition | **one nullable column** |
| **G3** runway crossings | "Work Max dropped to 12 % at 2:10 PM": the alert machine's phase changes update the open `quota` need in place, so the history is lost | Earlier notices of kind `runway`, one per Account, window and phase; and `Observed::RunwayLeft` published on the observation bus | none (a notice kind) |
| **G6** the digest's inputs: yesterday's usage | "Yesterday: 1.4M tokens across 3 accounts and 18 sessions" | a per-day sum computed at read time from the usage store, cached | none (a read) |
| **G7** files left behind | "3 files not committed": `git_dirty_count` is live only | the ending's facts on its `ended:` lifecycle row | **one nullable column** |

- **The migration:** one, **V58**, two `ALTER TABLE … ADD COLUMN` statements. No new table.
- **Not a core-schema decision.** This is a small additive journal change. Nothing about storage engines, the data model or the memory store changes. The maintainer's line (2026-11-26) puts migrations with the architect: "trigger kinds and migrations" are "mine to decide and report". So no discussion is needed first; the coordinator reports it.

## G2: when a switch finished

**Today.** `switch_edges` (`storage/mod.rs`) has `created_at` only. `mark_launched`, `mark_confirmed` and `mark_failed` (`storage/switch_graph.rs`) update `state` in place. The feed's switch read (`storage/feed.rs` `switches()`) pages by `created_at`. So a confirmed switch sits at the time it was staged, and `FeedSwitch`'s own comment says so ("the edge keeps no other time until F2's G2").

**The change.**
- **Column:** `switch_edges.state_changed_at INTEGER`, nullable.
- **Written:** in the same `UPDATE` as each state transition (`launched`, `confirmed`, `failed`). Each `mark_*` takes the time as an argument (`at: Timestamp`), so tests can step a clock. This keeps the edge's invariant S-G1 (ADR-0011): a state transition within one edge, never a rewrite. The column is part of that transition, as `to_epoch` is for `launched`. A retry still appends a new edge.
- **No backfill.** An edge written before V58 keeps `NULL`. Copying `created_at` in would claim a finish time nobody measured ("Accuracy means what it claims").
- **Read:** the feed's `switches()` pages by `COALESCE(e.state_changed_at, e.created_at)`. An expression index makes that a keyset walk: `idx_switch_edges_changed ON switch_edges(COALESCE(state_changed_at, created_at))`. It goes in `FEED_DERIVED`, the indexes made on every open with no version of their own. The query must use exactly that expression. `FeedSwitch` gains `started_ms` (from `created_at`) and `finished_ms: Option<i64>`.
- **Feed item W1** (switch done) and **W2** (didn't carry):
  - With `finished_ms`, the card sits at the finish and `feed-words.ts` can say the time and how long it took ("moved … at 9:58 AM, in 40 s").
  - Without it (an older edge), the card sits at its start, as today, and says no finish time.
- **Also reads it:** the A→B→A chain rollup (W1's "within 1 h" uses the finish times when known).
- **Callers to change:** the three `mark_*` sites and their callers (handover arrival, launch). The task's handover note stands: check no other session is editing `storage/switch_graph.rs` before the migration lands.

## G3: runway crossings

**Today.**
- The alert pass (`features/alerts/mod.rs`) steps each folder's two window machines and emits `TrayAmber`, `Actionable`, `ExhaustedNotification` or `ResetReached`.
- `notifications::sources::quota_pass_at` turns those into the Account's open `quota` need. It is one row, refreshed in place, then resolved. A reset is already an Earlier `reset` notice (`reset_notice`, W6).
- `Observed::RunwayLeft { percent }` exists on the observation bus, but nothing publishes it. Three readers wait for it:
  - the watches' `RunwayBelow` condition;
  - the digest's `runway_left` fact (`digest/rollup.rs`);
  - `publish_model_event`, whose comment says "an account's share left waits for AJ-E3704's runway crossings".

**The change (no schema).**
- **Notices:**
  - **When:** in `quota_pass_at`, for each emitted `tray-amber`, `actionable` or `exhausted`.
  - **What:** an Earlier notice (`needs = 0`, origin `app`), kind **`runway`**, per Account. This follows D-62's grouping: the alerts are per folder, the notices per Account, named by its newest reading (`newest_reading`).
  - **Key:** `runway:{account}:{window}:{resets_at_ms / 60000 or "none"}:{phase}`. `centre::record` writes an Earlier key once while it is kept, so there is one row per Account, window and phase.
  - **Contents:** `meter` holds the percent left. `data` holds the window, the Account's name, `resets_at_ms`, whether it is an estimate, and the Account folder to open.
  - **Kept** 30 days, as every notice is (`NOTICE_KEEP_DAYS`).
- **No duplicate reset.** `ResetReached` is already told by the `reset` notice. The feed coalesces `runway` and `reset` under one key per Account window (`runway:{account}:{window}:{resets}`), so a window's story is one card: "dropped to 22 %, then 9 %, out at 1:40 PM; room again at 3:13 AM".
- **No second notification.** The kind is registered in `notifications/centre.rs` as history only. The alert machine already sent the OS notification or the tray change for the phase. A `runway` notice never does, and it is never a need.
- **The bus:** each alert pass publishes `Observed::RunwayLeft { percent }` for an Account window whose whole percent left changed since its last publish. This is held in memory, per Account and window, not stored. Publishing only at the three phases would starve a watch set at 50 %.
  - **Watches:** `RunwayBelow` (any bound from 5 to 95) and the replay on start read it.
  - **Digest:** the digest's `runway_left` reads it.
- **Feed item W4** (runway low): the notices source already pages Earlier notices. The new kind needs one entry in `features/feed/items.rs` (level L1 at 11–25 %, L2 at ≤10 % with a live session) and its words in `feed-words.ts`. **W5** (out of room) is the `exhausted` phase of the same card.

## G6: yesterday's usage, the digest's input

**Today.**
- `usage_events` hold every call. `usage_hour_rollup` (derived, `storage/usage_history/rollup.rs`) keeps settled hourly sums per profile, session and model. `quota_samples` keep each window's readings.
- Nothing sums a day for the feed.
- The away digest (D1) and AJ-E3712's agent digest have no usage line.

**The change (no schema, no job).**
- **The read:** `UsageHistoryRepo::day(start_ms, end_ms)` returns one row for a local day:
  - tokens (the five counts);
  - the number of distinct sessions;
  - the distinct Accounts, folders grouped by Account as D-62 groups them;
  - the busiest project by tokens, through the session's project (and a conversation's folder), or none;
  - the top window reading per Account from `quota_samples` (for "Work Max reached 92 % of its weekly window").
- **Sources:** settled hours come from `usage_hour_rollup`. The unsettled tail (the last `SETTLED_MS`) comes from `usage_events` through the `(account, ts)` index.
- **Local days:** `jiff` (already in `juggler-app`, `tz-system`) gives each day's bounds, so a DST day is 23 or 25 hours, never a UTC day.
- **Lazy and cached:**
  - It is computed only when a feed page reaches that day.
  - It is kept by `(day, settled_stamp)`: the store's stamp moves when an older message is written or its cost changes, so a late ingest recomputes only then.
  - The cache is the registered, clearable local cache (D-58).
  - Budget: ≤ 30 ms per day computed. Never a background job: the task's rule and "instant and paged".
- **Feed item W10:** a new feed source, `usage_days`, with rank 8 (after the digests' 7):
  - **One item per local day that had usage,** keyed at the day's end. The pages walk days backwards from the page's start, at most `limit` days with usage and at most 30 days back (the notices' horizon).
  - **Placement:** the unfiltered feed and the Account filter only. A project or pool filter leaves it out, as the digest's source does.
  - **Words:** "Yesterday: 1.4M tokens across 3 accounts and 18 sessions. web-app was the busiest."
- **The digests read it:**
  - The away digest (D1) names the days it spans.
  - AJ-E3712's digest takes the same row as a fact (missing facts are left out, ADR-0036 §1.4).

## G7: what a session left

**Today.**
- `instance_lifecycle(session_id, event, at_ms)` keeps the ending as a sentence (`ended: error (exit code 1)`, `juggler_core::model::ending_event`).
- There are 16 call sites that write one.
- `git_dirty_count` exists only on the live read model (`sessions/read_model.rs`, from the worktree status cache).
- The digest's `AgentFacts.files` is "as git says now", not at the end.

**The change.**
- **Column:** `instance_lifecycle.facts TEXT`, nullable, a JSON object read through one typed struct, `EndFacts { dirty_files: Option<u32>, edited_files: Option<u32> }`. Unknown keys are kept, so a later end fact (AJ-E3706's commit count) needs no migration. The pattern is `notices.data`'s.
- **Written at the ending:**
  - **One entry point.** `SessionsRepo::record_ending(id, event, facts)`, called through one app helper (`features/sessions/ended.rs`). The 16 sites move to it. A test fails any `record_lifecycle(…, ending_event(…))` left outside it.
  - **`dirty_files`** comes from the worktree's cached status (`worktree::cached_status`, at most 30 s old): changed plus untracked, as `git_dirty_count` counts. The end path never waits on git. With no cached status the field stays `NULL`, never 0. `cached_status`'s own background refresh may start, as on any read, but the ending doesn't wait for it. The folder rule is `os_prompts::may_read`, as every git read.
  - **`edited_files`** is set once, afterwards, by a one-shot read off the main thread:
    - It reads the files the session's turns edited, through the adapter's `turn_changes`. Only adapters that declare `reports_activity` or `STORED_TURNS` are read, under `feed::changes`' own gate and bounds.
    - It is written with `UPDATE … SET facts = json_set(facts, '$.edited_files', ?) WHERE rowid = ? AND json_extract(facts, '$.edited_files') IS NULL`: set once, like `to_epoch`.
    - Another tool's ending keeps `NULL`.
- **Read:**
  - `FeedLifecycle` gains `facts`. The finished card (S5) carries S12: "3 files not committed", and "changed 5 files" where known.
  - The digest's `AgentFacts.files` reads the ending's `dirty_files` when the session ended inside the window, and git now only while it still runs.
- **Feed item S12:** inside S5, as `events.md` says.

## The migration: V58

```sql
-- V58 (0.5.4, AJ-E3704): the feed's measured times and counts.
ALTER TABLE switch_edges ADD COLUMN state_changed_at INTEGER;
ALTER TABLE instance_lifecycle ADD COLUMN facts TEXT;
```

The expression index for G2 goes in `FEED_DERIVED`, not in V58.

**Why V58.** I scanned every local and remote ref (513) on 2026-11-30 for the highest entry in `MIGRATIONS` (`crates/juggler-core/src/storage/mod.rs`):
- V57 (the scheduler's table, AJ-E2027) is the highest on every one: `release/0.5.2`, `release/0.5.3`, `release/0.5.4`, `main` and `origin/main`.
- No ref defines a `const V58`.
- No document claims V58.

**ADR-0040 and ADR-0041.**
- D-163's broker (ADR-0041) is an in-process actor and names no table.
- D-162 (ADR-0040) approved two tables, `bot_jobs` and `bot_job_steps`, and D-163 orders ADR-0041 before ADR-0040's harness. That puts the harness late in 0.5.4.
- So I assume **AJ-E3704 takes V58 and ADR-0040 takes V59**.
- The number is taken at commit time, not here. Whoever lands second renumbers before committing, and checks every branch again (the scan above plus `scripts/migration_clash.py`).
- Both are on `release/0.5.4` (one branch per release), so a second V58 can't compile beside the first in `MIGRATIONS`.

**Safety.**
- **Additive only:** two nullable columns, no rewrite of any row. Old readers that `SELECT *` by column name are unaffected (`switch_graph::edge`, backup counts).
- **Tests:** up from the 0.4 schema (V53) and from V57, every row kept and the new columns `NULL`. A V57 build opening a V58 database refuses with `SchemaTooNew`, as for any version.
- **Backup/restore:** `backup.rs` counts rows; nothing changes there.

## Where each is written and read

| Gap | Written by (owner module) | Stored | Read by |
|---|---|---|---|
| G2 | `storage/switch_graph.rs` `mark_launched` / `mark_confirmed` / `mark_failed` | `switch_edges.state_changed_at` | `storage/feed.rs` `switches()` → `features/feed/items.rs` W1, W2 → `feed-words.ts` |
| G3 | `notifications/sources.rs` `quota_pass_at` (notice); the alert pass (bus) | `notices` kind `runway`; `Observed::RunwayLeft` in memory | the feed's notices source → W4, W5; `watches::conditions::runway_below`; `digest::rollup` |
| G6 | nothing (a read) | the cache (D-58), by day and settled stamp | `UsageHistoryRepo::day` → feed source `usage_days` → W10; the away digest (D1); AJ-E3712's digest |
| G7 | `features/sessions/ended.rs` → `SessionsRepo::record_ending`; the one-shot edited count | `instance_lifecycle.facts` | `storage/feed.rs` lifecycle read → S5 with S12; `digest::runtime` `AgentFacts.files` |

## Performance

| Gap | Cost |
|---|---|
| G2 | One more column in an `UPDATE` that already runs. |
| G3 | One insert per phase change. The bus publish is in memory. |
| G6 | No work unless a page reaches a day; then ≤ 30 ms per day, cached. |
| G7 | One column at an insert that already runs, with no git process. The edited count is one bounded read off the main thread per ending, only for tools whose turns are read. |

Nothing runs on a timer.

## Tests the build carries

- **G2:**
  - Each transition stamps the given time.
  - A confirmed edge pages at its finish.
  - An old edge (`NULL`) pages at its start and says no finish time.
  - Two edges with the same time stay in a total order.
- **G3:**
  - One notice per Account, window and phase, even with two folders on one Account.
  - A new window after a reset tells its phases again.
  - No `runway` notice notifies.
  - `RunwayLeft` is published only when the whole percent changes.
  - A `RunwayBelow` watch at 50 % fires.
- **G6:**
  - A day across DST.
  - A late ingest into a settled hour recomputes that day only.
  - An empty day gives no item.
  - The page walk is bounded.
  - The Account filter keeps the item; a project filter drops it.
- **G7:**
  - Every ending goes through the helper (the grep test).
  - No cached status gives `NULL`.
  - The edited count is set once.
  - A tool that declares nothing keeps `NULL`.
- **Migration:** up from V53 and from V57, rows kept.
