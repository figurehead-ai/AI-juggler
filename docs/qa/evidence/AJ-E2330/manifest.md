# Evidence manifest — AJ-E2330

Task: `docs/tasks/E23-session-runtime.md` AJ-E2330, a worktree whose lease the Claude app released no longer stops a move. Found by the daily compat watch on this Mac, 2026-11-28 (the Claude app 5.11492.5): two entries with `leasedBy: null` and `leaseCleared: true`, one pooled, one unclean, read by key names and types only.

| Req | Result | Evidence | Walked |
|---|---|---|---|
| R1 | PASS (test) | `claude_move::worktrees::tests::a_released_lease_is_known_and_held_by_no_conversation`: a file with a held lease, a pooled and an unclean released lease reads as known, and only the held one has a holder | — |
| R2 | PASS (code) | The target's same-name entry (worktrees.rs, the collision check): a holder in the moved family passes; another holder refuses as before; a released lease (no holder) now refuses in its own words, "the target profile keeps a worktree named … for reuse, so the move would take it over; Copy carries …", instead of claiming another conversation works there. Never overwritten. No matrix case yet: the walk batch's lab move covers it | — |
| R3 | PASS (test) | `known_formats.json`: `leasedBy` `string\|null`; `leaseCleared` boolean, `pooledAt` number, `parkedStateKey` string, `uncleanSince` number; read 2026-11-28 on 5.11492.5. The same test: a `leasedBy` of 3 is still unknown | — |
| R4 | PASS (test + real run) | `claude_compat_check.py --selftest` ok (pooled and unclean known; a number drifts as `expected string\|null`); the real check on this Mac: `ok`, no drift (it reported five drift lines before) | — |
| R5 | PASS (test) | `cargo test -p juggler-adapters`: every target passes (the lib 170, the move matrix and the rest); clippy `--all-targets -D warnings` and rustfmt clean | — |
| R6 | PASS (lab, Sonnet walker, Opus-checked) | `lab-move.md`: PL1 lab, work holding its leased lab-wt-1 plus two released (lab-wt-pooled, lab-wt-unclean; `lab_seed_worktrees.py released`). The move screen offers Move with no refusal ("Also moves: Its worktree lab-wt-1 (branch lab/wt-1): Claude app · personal owns it after the move", `R6-move-screen-dark.jpg`); the move completes (`R6-moved-result-dark.jpg`); the released entries stay in work's file, only lab-wt-1 moves; Undo puts work's file back byte for byte (sha 4d2f138c8ab422a1 before and after) | 2026-11-29 |
