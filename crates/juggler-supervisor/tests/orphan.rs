//! AJ-E410 orphan-contract integration: a real supervised process that
//! leaves a child behind and the 10 s grace. The tracker only detects;
//! stopping goes through the verified ladder (`terminate_group`, behind
//! the app's identity check and audit). Real processes, real signals,
//! real timing — the evidence for `docs/qa/evidence/AJ-E410/manifest.md`.

// Test crates are pragmatic by policy (QUALITY.md §2).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::pedantic)]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use juggler_adapter::{EnvMap, LaunchSpec};
use juggler_core::model::SessionId;
use juggler_supervisor::{
    DescendantRow, ExitKind, ExitSnapshot, LifecycleEvent, LiveStatsCollector, ORPHAN_GRACE_MS,
    OrphanTracker, ProcessOutcome, Supervisor, process_alive, terminate_group,
};

/// The ladder over one pid (the primitive the app's verified path runs).
fn ladder(pid: u32, grace: Duration) -> ProcessOutcome {
    let outcome = terminate_group(grace, move || vec![pid], || false);
    assert_eq!(outcome.members.len(), 1);
    outcome.members[0].1
}

fn fake_harness_bin() -> PathBuf {
    if let Some(path) = option_env!("CARGO_BIN_EXE_fake-harness") {
        return PathBuf::from(path);
    }
    let target = std::env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target"));
    for profile in ["debug", "release"] {
        let candidate = target.join(profile).join("fake-harness");
        if candidate.exists() {
            return candidate;
        }
    }
    unreachable!("fake-harness binary not found under {}", target.display());
}

fn harness_spec(extra: &[&str], cwd: &std::path::Path) -> LaunchSpec {
    LaunchSpec {
        program: fake_harness_bin(),
        args: extra.iter().map(|arg| (*arg).to_string()).collect(),
        env: EnvMap::from([("JUGGLER_TEST".to_string(), "1".to_string())]),
        cwd: cwd.to_path_buf(),
        needs_pty: false,
    }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|dur| i64::try_from(dur.as_millis()).unwrap_or_default())
        .unwrap_or_default()
}

/// The full contract against real processes: harness spawns a `sleep`
/// child, exits non-clean, the child surfaces as an orphan after the
/// 10 s grace, and once it is stopped the tracker stops watching it.
fn ledger_test_ctx() -> juggler_supervisor::tree::SpawnContext {
    juggler_supervisor::tree::SpawnContext {
        provider: "claude-code".into(),
        account_id: Some("acc-test".into()),
        project_id: Some("proj-test".into()),
        machine: juggler_core::model::MachineId::new("machine-test"),
        role: "root",
    }
}

#[test]
fn orphan_detected_after_grace_and_stopped_gone() {
    let dir = tempfile::tempdir().unwrap();
    let supervisor = Supervisor::with_journal(dir.path()).unwrap();
    let session = SessionId::new("orphan-fixture");
    let go = dir.path().join("go");
    supervisor
        .spawn(
            &session,
            &harness_spec(
                &[
                    "run",
                    "--dir",
                    dir.path().join("transcripts").to_str().unwrap(),
                    "--turns",
                    "2",
                    // Ends when the test has seen the tree (a 2 × 200 ms
                    // window was missed under load).
                    "--exit-when",
                    go.to_str().unwrap(),
                    "--spawn-child",
                    "/bin/sleep",
                    "--child-args",
                    "60",
                    "--exit",
                    "7",
                ],
                dir.path(),
            ),
            &ledger_test_ctx(),
        )
        .unwrap();

    // Sample the tree while the harness is alive so the collector has
    // pre-exit rows (the snapshot source). Two ticks = real CPU deltas.
    // The tree it means: the root and its child running `sleep` (a tick
    // between the child's fork and its exec sees it still as the harness:
    // CI tests 2/4 on ae7ed41bc).
    let mut collector = LiveStatsCollector::new();
    let mut root_pid = 0_u32;
    let mut seen: Vec<Vec<(u32, String)>> = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        collector.tick(&supervisor, now_ms());
        if let Some(rows) = collector.rows(&session) {
            let named: Vec<(u32, String)> =
                rows.iter().map(|row| (row.pid, row.name.clone())).collect();
            if seen.last() != Some(&named) {
                seen.push(named);
            }
            // Root first, then the spawned sleep child.
            if rows.len() >= 2 && rows[1..].iter().any(|row| row.name.contains("sleep")) {
                root_pid = rows[0].pid;
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(
        root_pid != 0,
        "collector never saw the tree (root + a child running sleep); rows seen, (pid, name), each time they changed: {seen:?}"
    );
    std::fs::write(&go, b"").unwrap();

    // Wait for the non-clean exit (code 7).
    let mut exit: Option<(u32, ExitKind)> = None;
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if let Some(LifecycleEvent::Exited { pid, kind, .. }) = supervisor.try_recv() {
            exit = Some((pid, kind));
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let (pid, kind) = exit.expect("harness never exited");
    assert_eq!(pid, root_pid);
    assert_eq!(kind, ExitKind::Code(7));

    // The exit snapshot: frozen pre-exit rows minus the dead root.
    let rows: Vec<DescendantRow> = collector
        .rows(&session)
        .unwrap_or_default()
        .into_iter()
        .filter(|row| row.pid != root_pid)
        .map(|row| DescendantRow {
            pid: row.pid,
            name: row.name,
            rss_bytes: row.rss_bytes,
        })
        .collect();
    assert_eq!(rows.len(), 1, "exactly the spawned sleep child remains");
    let child_pid = rows[0].pid;
    assert!(
        process_alive(child_pid).is_some(),
        "child outlived the harness"
    );

    // Journal the durable allow-list, record the tracker snapshot.
    supervisor
        .journal_ref()
        .expect("journal open")
        .record_descendants(&session, root_pid, false, &rows)
        .unwrap();
    let tracker = OrphanTracker::new();
    tracker.record_exit(ExitSnapshot {
        session: session.clone(),
        root_pid,
        root_program: "fake-harness".into(),
        clean: false,
        taken_ms: now_ms(),
        rows,
    });

    // Grace: poll with the REAL clock until the orphan surfaces. The
    // contract budget is 10 s grace + the 2 s poll cadence.
    let started = Instant::now();
    let mut confirmed = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(ORPHAN_GRACE_MS.unsigned_abs() + 4);
    while Instant::now() < deadline {
        confirmed = tracker.poll(now_ms(), process_alive);
        if !confirmed.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    let elapsed = started.elapsed();
    eprintln!(
        "[perf] orphan surfaced {elapsed:?} after the harness exited (grace {ORPHAN_GRACE_MS} ms)"
    );
    assert_eq!(confirmed.len(), 1, "one orphan: the surviving sleep child");
    assert_eq!(confirmed[0].pid, child_pid);
    assert_eq!(confirmed[0].parent_label, "fake-harness");
    assert!(
        elapsed >= Duration::from_secs(10),
        "orphan surfaced before the grace window: {elapsed:?}"
    );
    assert!(
        elapsed <= Duration::from_secs(13),
        "orphan surfaced too late (>10 s + 2 s poll + slack): {elapsed:?}"
    );

    // Stopped (TERM suffices for a sleep): the next poll drops it.
    assert_eq!(
        ladder(child_pid, Duration::from_secs(2)),
        ProcessOutcome::ExitedOnTerm
    );
    tracker.poll(now_ms(), process_alive);
    assert!(tracker.orphans_of(&session).is_empty(), "gone row drops");

    // The audit + allow-list are durable: the journal carries both.
    let journal =
        std::fs::read_to_string(supervisor.journal_ref().expect("journal open").path()).unwrap();
    assert!(journal.contains("\"descendants\""));
}

/// The ladder escalates to SIGKILL when the target ignores SIGTERM
/// (`--child-ignore-term`).
#[test]
fn stop_ladder_escalates_when_sigterm_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let supervisor = Supervisor::new();
    let session = SessionId::new("ladder-ignore-term");
    let go = dir.path().join("go");
    supervisor
        .spawn(
            &session,
            &harness_spec(
                &[
                    "run",
                    "--dir",
                    dir.path().to_str().unwrap(),
                    "--turns",
                    "3",
                    "--exit-when",
                    go.to_str().unwrap(),
                    "--spawn-child",
                    "/bin/sleep",
                    "--child-args",
                    "60",
                    "--child-ignore-term",
                    "--exit",
                    "0",
                ],
                dir.path(),
            ),
            &ledger_test_ctx(),
        )
        .unwrap();
    // One collector for the whole test so the tree state persists: tick
    // while the harness is alive, remember the ignoring child's pid from
    // the pre-exit rows (ppid attribution — never a name-based scan).
    let mut collector = LiveStatsCollector::new();
    let mut child_pid = 0_u32;
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        collector.tick(&supervisor, now_ms());
        let rows = collector.rows(&session).unwrap_or_default();
        if let Some(row) = rows.iter().find(|row| row.name.contains("sleep")) {
            child_pid = row.pid;
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(child_pid != 0, "ignoring child never observed in the tree");
    std::fs::write(&go, b"").unwrap();
    // Drain the harness's own exit (it ends immediately after 1 turn).
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline && supervisor.try_recv().is_none() {
        std::thread::sleep(Duration::from_millis(100));
    }
    // TERM is ignored by the child (SIG_IGN survives exec) — the ladder
    // must escalate to SIGKILL.
    assert!(
        process_alive(child_pid).is_some(),
        "child survived the harness"
    );
    assert_eq!(
        ladder(child_pid, Duration::from_millis(800)),
        ProcessOutcome::NeededKill,
        "TERM is ignored — the ladder must escalate to SIGKILL"
    );
}

/// A plain child stops on TERM alone (no escalation).
#[test]
fn ladder_stops_normal_child_with_term() {
    let mut child = std::process::Command::new("/bin/sleep")
        .arg("60")
        .spawn()
        .unwrap();
    let pid = child.id();
    assert_eq!(
        ladder(pid, Duration::from_secs(2)),
        ProcessOutcome::ExitedOnTerm
    );
    let _ = child.wait();
}

/// The 2 s hot path stays cheap at 20 trees. Between full scans (every 5th
/// tick) a tick reads each of our trees' processes once, and every 2nd one
/// also lists every process (new descendants, the other tools' trees); both
/// are asserted exactly. The CPU this thread spends per such tick, listings
/// included, stays under the 1 % budget (20 ms per 2 s) for a release
/// build: 30 ms for a debug build (this code runs 1.3–1.6× slower), 40 ms on
/// a shared CI runner. It is this thread's CPU time, not the wall clock (at
/// load 17–24 the wall clock read 32 ms), measured again only while the
/// machine is busier than its cores.
#[test]
fn collector_targeted_tick_overhead_under_budget() {
    use cpu_time::ThreadTime;
    let dir = tempfile::tempdir().unwrap();
    let supervisor = Supervisor::new();
    let mut sessions = Vec::new();
    for index in 0..20 {
        let session = SessionId::new(format!("budget-{index}"));
        supervisor
            .spawn(
                &session,
                &harness_spec(
                    &[
                        "run",
                        "--dir",
                        dir.path().to_str().unwrap(),
                        "--turns",
                        "200",
                        "--delay-ms",
                        "1000",
                    ],
                    dir.path(),
                ),
                &ledger_test_ctx(),
            )
            .unwrap();
        sessions.push(session);
    }
    let mut collector = LiveStatsCollector::new();
    collector.tick(&supervisor, now_ms()); // collector tick 1 (warmup full)
    let mut step = 0_u32;
    let mut measure = |collector: &mut LiveStatsCollector| {
        let mut cpu = Duration::ZERO;
        let mut targeted = 0_u32;
        let before = collector.work();
        for _ in 0..30 {
            step += 1;
            let collector_tick = step + 1;
            let full = collector_tick <= 3 || collector_tick.is_multiple_of(5);
            let started = ThreadTime::now();
            collector.tick(&supervisor, now_ms() + i64::from(step) * 2_000);
            if !full {
                cpu += started.elapsed();
                targeted += 1;
            }
        }
        (cpu / targeted.max(1), targeted, before, collector.work())
    };
    let (mean, targeted, before, after) = measure(&mut collector);
    // Each of our processes once a targeted tick: 20 trees of the harness.
    let ours = after.targeted_ours - before.targeted_ours;
    let per_tick = ours / u64::from(targeted);
    assert!(
        ours == per_tick * u64::from(targeted) && (20..=60).contains(&per_tick),
        "our processes read once each per targeted tick: {ours} over {targeted}"
    );
    let ticks = after.ticks - before.ticks;
    assert!(
        after.listings - before.listings <= ticks.div_ceil(2),
        "a listing at most every 2nd tick"
    );
    let budget = if std::env::var_os("CI").is_some() {
        Duration::from_millis(40)
    } else if cfg!(debug_assertions) {
        Duration::from_millis(30)
    } else {
        Duration::from_millis(20)
    };
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get) as f64;
    let mut readings = vec![mean];
    while readings.iter().min().is_some_and(|best| *best >= budget)
        && readings.len() < 3
        && sysinfo::System::load_average().one > cores
    {
        readings.push(measure(&mut collector).0);
    }
    eprintln!("[perf] targeted tick CPU {readings:?} (budget {budget:?})");
    let best = *readings.iter().min().unwrap();
    assert!(
        best < budget,
        "targeted tick CPU {best:?} over {budget:?} at 20 trees (readings {readings:?})"
    );
    // Ring retention: capped at the 150-sample 5-minute window by
    // construction; capacity asserted structurally.
    let ring = collector.ring(&sessions[0]);
    assert!(ring.len() <= 150);
    assert!(!ring.is_empty());
}

/// CI tests 2/4 on ae7ed41bc: a process read between its fork and its
/// exec kept its parent's name for good (sysinfo on macOS reads a name
/// once), so the orphan test's `sleep` child showed as `fake-harness`.
/// Here the root is first read as the shell, then execs `sleep`: its row
/// says `sleep` from the next tick. The shell is /bin/bash itself: macOS's
/// /bin/sh execs bash on its own, and a first read after that exec named
/// it `bash`, never `sh` (2 runs in 14 waited for `sh` in vain).
// macOS only: the bug and the fix are macOS's; on Linux `sleep` may be a link into a multi-call coreutils binary, whose name depends on how it was started.
#[cfg(target_os = "macos")]
#[test]
fn a_process_that_execs_after_it_was_first_seen_is_shown_by_its_new_name() {
    let dir = tempfile::tempdir().unwrap();
    let supervisor = Supervisor::with_journal(dir.path()).unwrap();
    let session = SessionId::new("exec-fixture");
    let go = dir.path().join("go");
    let script = format!(
        "while [ ! -e '{}' ]; do sleep 0.05; done; exec /bin/sleep 30",
        go.display()
    );
    let spec = LaunchSpec {
        program: PathBuf::from("/bin/bash"),
        args: vec!["-c".into(), script],
        env: EnvMap::from([("JUGGLER_TEST".to_string(), "1".to_string())]),
        cwd: dir.path().to_path_buf(),
        needs_pty: false,
    };
    supervisor
        .spawn(&session, &spec, &ledger_test_ctx())
        .unwrap();

    let mut collector = LiveStatsCollector::new();
    let root_of = |collector: &LiveStatsCollector| {
        collector
            .rows(&session)
            .and_then(|rows| rows.into_iter().next())
    };
    // The root's first read, under any name but `sleep` (before its exec);
    // each name and exe the reads gave, once.
    let mut seen: Vec<(String, Option<String>)> = Vec::new();
    let mut first = None;
    let deadline = Instant::now() + Duration::from_secs(20);
    while first.is_none() && Instant::now() < deadline {
        collector.tick(&supervisor, now_ms());
        if let Some(root) = root_of(&collector) {
            let read = (root.name.clone(), root.exe.clone());
            if seen.last() != Some(&read) {
                seen.push(read);
            }
            if root.name != "sleep" {
                first = Some(root);
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(
        first.is_some(),
        "the root before its exec never read; names seen: {seen:?}"
    );
    let root_pid = first.unwrap().pid;
    std::fs::write(&go, b"").unwrap();

    // The exec itself is the kernel's: wait for the process to run sleep
    // (its own fresh read), then for the collector to say so.
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline
        && !process_alive(root_pid).is_some_and(|(name, _)| name == "sleep")
    {
        std::thread::sleep(Duration::from_millis(50));
    }
    collector.tick(&supervisor, now_ms());
    let root = root_of(&collector).unwrap();
    supervisor.stop(&session, Duration::from_secs(1)).ok();
    assert_eq!(root.pid, root_pid);
    assert_eq!(
        root.name, "sleep",
        "the root after its exec (exe {:?}; before: {seen:?})",
        root.exe
    );
}

/// A program started through a symlink keeps the symlink's name, never its
/// target's (`claude` is a link to a versioned file: its name would be the
/// version). sysinfo takes the name and the executable from the same exec
/// path; a later version that resolved one of them would change what every
/// row says, so this pins it.
// macOS only: it pins sysinfo's macOS exec path; on Linux `/bin/sleep` may be a multi-call coreutils binary that won't run as "napper".
#[cfg(target_os = "macos")]
#[test]
fn a_program_started_through_a_symlink_is_shown_by_the_links_name() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("napper");
    std::os::unix::fs::symlink("/bin/sleep", &link).unwrap();
    let supervisor = Supervisor::with_journal(dir.path()).unwrap();
    let session = SessionId::new("symlink-fixture");
    let spec = LaunchSpec {
        program: link.clone(),
        args: vec!["30".into()],
        env: EnvMap::from([("JUGGLER_TEST".to_string(), "1".to_string())]),
        cwd: dir.path().to_path_buf(),
        needs_pty: false,
    };
    supervisor
        .spawn(&session, &spec, &ledger_test_ctx())
        .unwrap();
    let mut collector = LiveStatsCollector::new();
    let mut root = None;
    let deadline = Instant::now() + Duration::from_secs(20);
    while root.is_none() && Instant::now() < deadline {
        collector.tick(&supervisor, now_ms());
        root = collector
            .rows(&session)
            .and_then(|rows| rows.into_iter().next());
        std::thread::sleep(Duration::from_millis(100));
    }
    supervisor.stop(&session, Duration::from_secs(1)).ok();
    let root = root.expect("the collector never saw the program");
    assert_eq!(root.name, "napper", "exe {:?}", root.exe);
}
