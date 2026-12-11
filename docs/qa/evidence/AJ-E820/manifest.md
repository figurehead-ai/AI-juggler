# Evidence manifest: AJ-E820 (the scenario tests read their own process table)

Built 2026-12-11 on release/0.5.9 (Opus). Found on 0.5.8's RC preflight:
`pd4s_stopped_leftover_leaves_every_count_at_the_next_tick` failed (2, 2) for (1, 1) because the
graph read this Mac's process table, where another project's idle 11 GB process, outside every
session, is outsized and so one more to clean up.

R1: PASS — the scenario tests that tick `features::processes` read a table the test supplies.
`tests/common/own_table.rs` (`OwnTable::install`) gives the supervisor, on each tick, the table it
makes of the machine's: the test process's own tree, the processes the test names (a leftover its
session's end handed to launchd), kept processes' memory as the test sets it, rows it seeds, and a
sentinel. Every reader downstream takes it: the supervised trees, the reconciler, the outsized
rule, the strays (`outside::find`), the alive checks, and the other tools' trees (their walk goes
through the processes the table keeps, no others). Applied to `qa_scenario_seed` (PD4, the one
scenario test that ticks processes) and `processes_live` (the one other test asserting the graph's
counts), whose counts are now exact: (1, 0) to clean up / outsized, leftovers 1; it used to allow
"≥ 1" and subtract whatever this Mac had outsized. The other tests that tick processes (cleanup,
tiers, recovery, ports, observed_*, load_budgets, dogfood_e5, qa_real_readonly) assert on their own
spawned processes by pid, not on counts the machine can change; `qa_real_readonly` reads the real
install by design.

R2: PASS — the seam is test-only: `juggler-supervisor`'s new `test-support` feature (only
juggler-app's dev-dependencies turn it on; resolver 2 keeps it out of every shipped build) holds
`Supervisor::set_table_for_tests` and the slot it sets; the collector's tick reads
`table_as_read`, which without the feature is the machine's table unchanged. `nm` on the debug
`juggler-app` binary: `set_table_for_tests` 0. The machine sampler's limits need no seam: the
seeded process reads 12 GiB, over the memory line on every Mac (at most `outsized::RSS_CAP`,
10 GiB, whatever the Mac's memory), and idle, so the CPU line (cores-dependent) never applies; the
verdict is the same on every machine.

R3: PASS — PD4 seeds an outsized idle process outside every session: a real one (this test binary
idling, started in a folder no project holds and handed to launchd at once, as another project's
would be; macOS's own programs are never counted and a copy of one won't run), which the own table
reads at 12 GiB. The test now asserts exact numbers: before the stop (to clean up 2, outsized 1,
listed as left behind 1) and Needs you "2 processes"; after it (1, 1, 0), the top bar's count 1,
Needs you lets the leftover go on the same tick ("1 process", the outsized one), This Mac's
leftovers 0. The idle process is stopped when the test ends (`pgrep` finds none after).

R4: PASS — the guard `common::own_table::assert_own_read` fails a test whose last published table
lacks the sentinel row (pid 4 194 400, past any pid macOS or Linux hands out); PD4 and
`processes_live` call it after their ticks. Its selftest
(`the_own_table_guard_fails_on_this_macs_table`) ticks once on this Mac's table and sees the guard
fail ("read this machine's process table (N processes)"), then installs the own table, ticks, sees
it pass, and checks every row but the sentinel is the test process or under it.

Checks: `qa_scenario_seed` (24 tests) and `processes_live` pass; `juggler-supervisor`'s tests;
clippy `-D warnings` (all targets, and the supervisor's lib alone, without the feature). The task's
"suite beside a large process" gate is met by construction and checked by R4's selftest (no row
from outside the test); a 10 GiB allocation on the shared Mac was not run.
