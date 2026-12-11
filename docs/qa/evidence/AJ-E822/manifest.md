# Evidence manifest: AJ-E822 (History's first page costs a page)

Built 2026-12-11 on release/0.5.9 (Opus; the coordinator's direction: page in SQL, merge the other
apps' conversations, prove it with a ratio). Found on 0.5.8's light preflight (24663d9a2):
`paged_lists::sessions_come_a_page_at_a_time_in_a_stable_order` failed "first page took
1.166687292s" on a loaded Mac.

R1: PASS — root cause, measured before any change (timing lines in `sessions/rows.rs`, then
removed), on the 10 000-session fixture: the "paged" read built a candidate for every session and
every outside conversation, then took 50. Reading every column of every session
(`sessions().list(None)`, `SELECT *` with its JSON columns parsed) took 94 of the page's 111 ms; the
per-row loop 7 ms, the sort 6 ms, building the 50 rows 3 ms. No SQL paging existed, so no plan
could be at fault, but the order also had no index: `EXPLAIN QUERY PLAN SELECT … FROM instances
ORDER BY started_at DESC, id` → `SCAN instances` + `USE TEMP B-TREE FOR ORDER BY` (macOS's own
`sqlite3`, the table's columns and indexes).
Fixed in two steps:
1. A light read (`SessionsRepo::list_light`: no usage, transcript, attention or window JSON) for
   the lists that weigh every row (searches and narrowings no counts hold, facets, scanned counts),
   and the page's own sessions read in full with `get_many`. 111 → 57 ms.
2. Keyset paging for a whole list (History, or one project's, App's, account's or tool's sessions,
   `whole_list`), in the list's own order (needs you, working, open, then newest activity, then
   key; History's order is unchanged):
   - the open sessions (`open_light`, the few ranked by live state) and the other apps'
     conversations (the in-memory index) are weighed whole;
   - the ended sessions come from SQL a page plus one at a time past the cursor
     (`ended_light_after`: `COALESCE(last_activity, started_at) DESC, id`, a project's in SQL too),
     read through the new index `idx_instances_recent` (migration V65);
   - the two are merged by the list's key, and the total is the relation counts' (the list's tabs
     read the same, `SessionsList` asks for them beside the page).
   `EXPLAIN`: the first page `SCAN instances USING INDEX idx_instances_recent` (stops at the
   limit), a later page `SEARCH instances USING INDEX idx_instances_recent (<expr><?)`; no temp
   B-tree.

R2: PASS — the test times the first page against a full read (`session_infos_snapshot`) in the
same run, in this thread's CPU time (`cpu_time::ThreadTime`; the wall clock is printed beside it),
and asserts `page × 5 ≤ full`. Runs: first page 6.6 ms CPU against 150 ms for the full read (about
4 %); before the change 56–66 ms against 147–163 ms (5 stress runs of the light-read step). The
counts, built once and kept, are warmed and printed first ("History's counts (built once, then
kept)": 167 ms), as the app asks for them beside the page. The test's walk of every page (200 at a
time) still sees every row once, in order.

R3: PASS — the other paged tests with a clock bound: the cost table's first page is asserted against
the whole table in the same run (`page × 4 < whole`; 6 ms against 83 ms). Search, the working set,
the pools and a pool's members have no full read to compare with; their 1 s bounds are now thread
CPU time (a busy Mac no longer stretches them).

Checks: `cargo nextest run -p juggler-core` (every storage test, the migration tests updated for
V65: `busy_timeout` undoes v65's index, `relations_storage` counts it), the sessions, relations,
History, facets, counts and migration tests in juggler-app, `paged_lists`; clippy `-D warnings`;
`scripts/migration_clash.py`; `newer_data` names schema 65 as 0.5.9's; the 0.5.9 release notes carry
the downgrade note (`release_notes_check.sh 0.5.9 v0.5.8`).
