# Evidence manifest — AJ-E827

Task: `docs/tasks/E8-validation-visual-performance-quality.md` AJ-E827, the
alerts tick never holds the storage lock for a second (P2; moved from 0.5.11
to 0.5.10: everything known ships in 0.5.10). Seen in 0.5.8 and 0.5.10's
logs: `storage held 1–2 s at …/alerts/mod.rs:178`.
Status: **DONE** (2026-12-14, release/0.5.10).

The shape (`crates/juggler-app/src/features/alerts/hold_tests.rs`): 13
Accounts (seven Claude, Codex, Grok, Kimi Code, Muse, OpenCode, Z Code), 90
days of readings every 10 minutes per window (Claude's two model weeks and
Kimi's month too, about 520,000 rows), and a call every 5 minutes per
Account (about 337,000 events); a fixed clock, two ticks at noon. Debug
build, this Mac.

| | Holds a tick | Longest hold | Held in all |
|---|---|---|---|
| Before (0.5.9's tick, one hold) | 1 | 403 ms | 403 ms |
| After | 15 | 13 ms | 137–141 ms, in 15 holds |

Most of the before was the model weeks: every reading of each model's week
was read each tick (28 ms a Claude Account, 13,000 rows a model); they are
now read as the other windows are, the last two weeks and the newest before.

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `alerts/mod.rs`: `AlertReads::read` reads under the lock (one hold for the machines and digest blobs, the warning levels, the Accounts and the digest lines' owners; then one hold per Account for `QuotaInputs::read_own`: its readings, week of usage, caps, terms and credits). `step_all` steps every machine and works out every display (`quota_display_from`, no storage) with the lock let go; `write_back` takes it once more to write the machines and the digest (with the reset queue and the digest's flush, which read and write in that hold). `quota_display_inner`/`quota_display_as` are the same read then work-out (`features/quota/inputs.rs`), so every screen's display is unchanged. The per-Account holds are a refinement of R1's one read hold: one hold for all 13 took 141 ms in a debug build, each Account's at most 13 ms. |
| R2 | PASS | `write_back` compares the stored machines and digest with what the tick read; if another tick wrote in between, the newer ones stay, nothing this tick stepped is told, and the reset queue and the flush run on the newer digest. Test `a_tick_never_writes_back_over_a_newer_tick` (an older tick's write after a whole newer tick: both blobs unchanged, no quota alert told twice; with nothing in between, the write lands). |
| R3 | PASS | Test `the_tick_on_the_maintainers_shape_holds_the_lock_briefly_and_gives_the_same_results`: every hold under 50 ms (longest 13 ms; the tick's 15 holds add to about 140 ms in a debug build, never one at a time over 13 ms), and the two ticks' results (alerts stepped, readings, stored machines and digest) equal `hold_golden.txt`, written by 0.5.9's one-hold tick on the same data before the change and unchanged since. The existing alerts and quota tests pass unchanged (`juggler-app --lib` alerts/quota filter, `account_quota_notices`, `ranking_alerts_guardrails`, `quota_display`, `claude_limits_records`). |
| R4 | PASS | The slow-lock line (`held.rs`, over 1 s) can't name this site on that data: no hold of the tick passes 13 ms there. The day's log on an installed Nightly is the live check, after this ships. |

Quality gates: `cargo clippy -p juggler-core -p juggler-app --all-targets -D
warnings` clean; `cargo fmt`. The Linux target's clippy runs in CI's
static-rust job.
