# Measured budgets

Each operation's p50 and p95 in milliseconds, against its p95 budget
(ADR-0038 §3), from `cargo test -p gyrus --release --test budgets --
--include-ignored --nocapture --test-threads=1` on 2026-11-26.

**The machine:** one Apple-silicon Mac (30 cores), shared with other work
during the run (load average about 5). **The graph:** the benchmark's synthetic
one (`benches/workload.rs`): N links over N ÷ 5 nodes of 15 kinds and 24
link kinds, hubs drawn from a Zipf-like spread, random weights and
confidences, 3–6 word labels from a 2,000-word vocabulary, aliases on 1 % of
nodes, 384-dimension vectors on up to 10,000 nodes. SQLite in WAL mode with
`synchronous = NORMAL`, its default page cache, no memory map. **The
queries:** `seed` asks two random words plus an alias with a vector; `expand`
walks from a hub and two other nodes, depth 3, at most 200 nodes; `rank`
takes the top 50 of a walk; `matches` binds a 3-node pattern anchored on a
hub; `as_of` is `expand` at a past time; `touch` applies 50 queued uses;
`dream` plans one batch of at most 200 writes (three months on) and
writes it; `forget` removes one labelled node with its links and rebuilds its keyword
bucket, then truncates the WAL.

| Links | Nodes | Index built | Operation | p50 | p95 | Budget |
|---|---|---|---|---|---|---|
| 10,000 | 2,000 | 4 ms | seed | 0.69 | 0.87 | 5 |
| | | | expand | 0.04 | 0.07 | 5 |
| | | | as_of | 0.003 | 0.005 | 5 |
| | | | rank | 0.001 | 0.001 | 1 |
| | | | matches | 0.002 | 0.005 | 5 |
| | | | touch | 0.18 | 0.20 | 3 |
| | | | dream (one batch) | 0.82 | 0.89 | 200 |
| | | | forget | 0.99 | 1.19 | 20 |
| 100,000 | 20,000 | 51 ms | seed | 2.12 | 2.41 | 5 |
| | | | expand | 0.10 | 0.14 | 5 |
| | | | as_of | 0.012 | 0.017 | 5 |
| | | | rank | 0.001 | 0.001 | 1 |
| | | | matches | 0.018 | 0.029 | 5 |
| | | | touch | 0.21 | 0.24 | 3 |
| | | | dream (one batch) | 0.92 | 1.03 | 200 |
| | | | forget | 1.70 | 3.78 | 20 |
| 1,000,000 | 200,000 | 887 ms | seed | 2.83 | 3.90 | 5 |
| | | | expand | 0.38 | 0.49 | 5 |
| | | | as_of | 0.048 | 0.086 | 5 |
| | | | rank | 0.001 | 0.001 | 1 |
| | | | matches | 0.033 | 0.050 | 5 |
| | | | touch | 0.21 | 0.23 | 3 |
| | | | dream (one batch) | 3.13 | 3.44 | 200 |
| | | | forget | 9.22 | 10.36 | 20 |

Earlier runs the same day, with the machine busier (load 6–10), measured
the 1M-link seed at p95 4.2–4.5 ms and forget at p95 12.6–19.3 ms: forget
is the budget closest to its limit.

**What it took to stay within budget at 1M links,** and the limits that
follow:

- **Vectors are packed 64 to a row** and stored at length 1: a scan of
  10,000 384-dimension vectors read one row per vector at about 5 ms (SQLite
  reading the rows), 2 ms packed. The scan is still exact and exhaustive;
  with a memory map (`PRAGMA mmap_size`) it took 0.6 ms, which a host may
  choose.
- **Keyword search leaves out stop words:** a word in more than 2 % of the
  labels (counted in one bucket) ranks nothing and costs a score per label.
  Below about 12,800 labels every word counts.
- **The keyword index is split into 32 buckets** so a forget rebuilds one
  thirty-second of it (the rebuild clears FTS5's page separators); forget is
  the tightest budget at 1M links, and only a node whose label was ever
  indexed pays it.
- The index's build at 1M links took about 1 s (ADR-0038's estimate:
  0.5–1 s), which is why a host builds it lazily, in the background.

## 2026-11-27: CI's runner, and the exact budgets here again (ADR-0038 §3, amended)

GitHub's shared macOS runner (PR #257, build-macos) measured seed p95 16.2 ms at
100k links and 8.3 at 1M against 5, forget 21.5 at 100k and 40.4 at 1M against
20: noisy (slower at 100k than at 1M), up to about 4× this Mac. CI now gates at
`AIJ_BUDGET_FACTOR=4`; the exact budgets (factor 1) run here through
`just gyrus-budgets`, a step of `scripts/preflight.sh --full`.

Three runs at factor 1 on this Mac the same afternoon, with the machine busy
with other sessions' work (load average 12, against about 5 on 2026-11-26),
p95 in ms:

| Links | seed | expand | touch | forget | Result |
|---|---|---|---|---|---|
| 10,000 | 1.29–1.54 | 0.06 | 0.40 | 1.64–2.28 | within, 3 of 3 |
| 100,000 | 3.31–4.41 | 0.33 | 0.46 | 3.27–3.96 | within, 3 of 3 |
| 1,000,000 | 4.97, 5.03, 6.42 | 1.25 | 0.40 | 15.8, 17.7, 20.2 | within 1 of 3; seed and forget past their budget by up to 1.4 and 0.2 ms in the other two |

At 10k and 100k links every operation stays well inside its budget. At 1M
links seed and forget sit at their budgets' edge on a loaded machine (on
2026-11-26, load 5: seed 3.9, forget 10.4–19.3), so `just gyrus-budgets`
belongs on a quiet Mac, as preflight runs it, one heavy run at a time. The
budgets are unchanged.

## The thread's CPU time, not the wall clock (2026-12-15)

The coordinator's ruling: the gate (`tests/budgets.rs`, `just gyrus-budgets`)
now takes each operation's p95 of the CPU time its thread spent
(`cpu_time::ThreadTime`, as the Bot's budgets do), with the wall clock printed
beside it. The budgets are unchanged. Two tests keep the measure honest: an
extra cost on every node, twice seed's budget in all, fails seed's budget in
every build; a seed that waits off the CPU for twice its budget is over on the
wall clock and within on CPU time (release builds).

Why: at load 18–19 the full preflight's seed at 1M links missed by wall clock
(p95 6.1 ms), and shipped 0.5.9 (origin/main) missed by more than the branch
did (7.4–9.6 ms against 7.1–7.8, three runs each, alternating).

What CPU time does not remove: this Mac has 10 performance and 20 efficiency
cores. With about 10 cores held by other work, the same run's seed at 1M links
took 5.5–5.9 ms of CPU time at p50 and 7.9–8.1 at p95 (13.1 under `nice 10`),
against 3.9 ms p95 on 2026-11-26: on an efficiency core the same work costs
more CPU time. At 10k and 100k links it stayed within (p95 2.3 and 5.0).

## 100k and 1M: the budget, else an A/B (2026-12-15, 2026-12-16)

The coordinator's rulings, built into the gate (`scripts/gyrus_budgets.py`,
which `just gyrus-budgets` runs; heavy.sh's `nice 10` stays, on both sides).
The bar: within the promise, or no worse than shipped.

- **10k links** keeps its absolute budgets only, with both tests above.
- **No load-average switch** (2026-12-16). The first gate judged every size
  by its absolute budgets when the load average was under the performance
  cores; on a shared Mac that cut-off is fragile: at load 9.1 (10
  performance cores) it counted as quiet, and the 1M seed's p95, 6.1 ms of
  CPU time, failed its 5 ms budget, though the A/B had shown v0.5.9 no faster
  there (8.2 against the tip's 8.0 under load).
- **100k and 1M links, every run:** an interleaved A/B at each size.
  The last release tag's gyrus and the tip's, both measured by the tip's
  harness, eight runs each, alternating. The base is built from a temporary
  worktree of the tag into its own target
  (`AIJuggler-shared-target/gyrus-ab/target`) through `scripts/heavy.sh`,
  gyrus and its dependencies only. **Each operation passes when the median of
  the tip's p95s is within its absolute budget** (the promise we make), **or
  else is at most 1.1 times the median of the base's.** So the A/B decides
  only an operation over its budget, and noise in tiny operations can't fail
  the gate. The first A/B, judged on 1.1× alone, failed as_of (0.161 → 0.287
  ms, budget 5) and, between two identical builds, touch (0.327 → 0.391 ms,
  budget 3).
- **The noise floor** (accepted by the coordinator): a difference under 2 %
  of the operation's budget counts as the same. Touch's p95, about 0.3 ms
  against a 3 ms budget, moved 0.06 ms between two identical builds, which a
  bare 1.1× fails at random. With the budget checked first the floor can no
  longer change a verdict (an operation over its budget whose difference is
  under the floor is already within 1.1×); it stays as ruled.
- **The injected cost must fail:** in the same run, the tip against itself
  with the per-node cost added (10k links): its seed is over budget and past
  1.1×, so the gate fails if the A/B passes it. The gate prints both sets of
  numbers and says which operations were judged by the A/B rather than their
  budget. `--selftest` checks the judge itself.
