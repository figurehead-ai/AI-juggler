//! AJ-E1402: AI tools AI Juggler did not start are measured read-only
//! over their whole tree; supervised pids (and AI Juggler itself) never
//! count twice.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::HashSet;
#[cfg(unix)]
use std::os::unix::process::CommandExt as _;

use juggler_supervisor::ProcessRow;
use juggler_supervisor::supervisor::observed_sums;
#[cfg(unix)]
use juggler_supervisor::{LiveStatsCollector, ObservedRoot, Supervisor};

// The shared reaper (the rest of the kit serves other suites).
#[allow(dead_code)]
mod fixtures;

fn row(pid: u32, parent: u32, rss: u64, cpu: f64) -> ProcessRow {
    ProcessRow {
        pid,
        parent_pid: Some(parent),
        name: format!("p{pid}"),
        cpu_pct: Some(cpu),
        rss_bytes: rss,
        ..ProcessRow::default()
    }
}

#[test]
fn excluded_subtrees_are_pruned_from_the_sums() {
    // Terminal `claude` (10) → node (11) → AI Juggler (12) → its session (13).
    let rows = vec![
        row(10, 1, 400, 5.0),
        row(11, 10, 100, 1.0),
        row(12, 11, 300, 2.0),
        row(13, 12, 900, 50.0),
        row(14, 11, 50, 0.5),
    ];
    let all = observed_sums(&rows, &HashSet::new());
    assert_eq!(all.rss_bytes, 1_750);
    assert_eq!(all.child_count, 4);
    let excluded: HashSet<u32> = [12].into_iter().collect();
    let sums = observed_sums(&rows, &excluded);
    assert_eq!(
        sums.rss_bytes, 550,
        "AI Juggler and its session are not the tool's"
    );
    assert_eq!(sums.child_count, 2);
    assert!((sums.cpu_pct.unwrap() - 6.5).abs() < 1e-9);
}

#[cfg(unix)]
#[test]
fn a_tree_we_did_not_start_is_measured_without_touching_it() {
    // A small tree outside the supervisor: sh → two sleeps.
    let mut child = std::process::Command::new("/bin/sh")
        .args(["-c", "sleep 30 & sleep 30 & wait"])
        .process_group(0)
        .spawn()
        .unwrap();
    let root = child.id();
    let mut reaper = fixtures::Reaper::default();
    reaper.group(root);
    let supervisor = Supervisor::new();
    let mut collector = LiveStatsCollector::new();
    collector.set_observed_roots(vec![ObservedRoot {
        pid: root,
        start_time: None,
    }]);
    let mut found = None;
    for tick in 0..20 {
        collector.tick(&supervisor, i64::from(tick) * 2_000);
        let snapshot = collector.observed_snapshot();
        if let Some(tree) = snapshot.get(&root)
            && tree.stats.child_count >= 2
        {
            found = Some(tree.clone());
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let tree = found.expect("the observed tree with its two children");
    assert!(tree.stats.rss_bytes > 0);
    assert!(!tree.ring.is_empty());
    // Nothing of it reached the supervisor's sessions.
    assert!(collector.stats_snapshot().is_empty());
    // Read-only: the tree is still running after being measured.
    assert!(child.try_wait().unwrap().is_none(), "never signalled");
    child.kill().unwrap();
    child.wait().unwrap();
    // A root that exited drops out at the next tick.
    for tick in 20..23 {
        collector.tick(&supervisor, i64::from(tick) * 2_000);
    }
    assert!(!collector.observed_snapshot().contains_key(&root));
}

/// AJ-E805 (0.4.5, idle CPU; D-110): a listing reads the watched trees'
/// processes, not every process on the Mac. It read all of them (about
/// 850 on the reference Mac) every 4 s, arguments and all: a fifth of the
/// app's idle CPU in the lab.
#[cfg(target_os = "macos")]
#[test]
fn a_listing_reads_the_watched_trees_not_every_process() {
    let mut child = std::process::Command::new("/bin/sh")
        .args(["-c", "sleep 30 & sleep 30 & wait"])
        .process_group(0)
        .spawn()
        .unwrap();
    let root = child.id();
    let mut reaper = fixtures::Reaper::default();
    reaper.group(root);
    let supervisor = Supervisor::new();
    let mut collector = LiveStatsCollector::new();
    collector.set_observed_roots(vec![ObservedRoot {
        pid: root,
        start_time: None,
    }]);
    let mut measured = false;
    for tick in 0..20 {
        collector.tick(&supervisor, i64::from(tick) * 2_000);
        measured = collector
            .observed_snapshot()
            .get(&root)
            .is_some_and(|tree| tree.stats.child_count >= 2);
        if measured && collector.work().listings >= 2 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(measured, "the tree is measured from the listing");
    let work = collector.work();
    let ps = std::process::Command::new("/bin/ps")
        .args(["-ax", "-o", "pid="])
        .output()
        .unwrap();
    let everyone = String::from_utf8_lossy(&ps.stdout).lines().count() as u64;
    let per_listing = work.listed_read / work.listings.max(1);
    assert!(
        per_listing < 20 && everyone > 100,
        "a listing read {per_listing} processes, the Mac runs {everyone}"
    );
    child.kill().unwrap();
    child.wait().unwrap();
}

/// AJ-E805 round 4 (D-110's task read): once an observed tree's processes
/// are known, a listing measures them from the kernel's task record alone
/// (memory and CPU time), never reading their arguments again; their CPU
/// still reads. Through `sysinfo`, every listing read each of them whole
/// (the Claude app's ~300 processes, every 4 s).
#[cfg(target_os = "macos")]
#[test]
fn a_known_trees_listing_reads_no_process_whole_again() {
    let mut child = std::process::Command::new("/bin/sh")
        .args([
            "-c",
            &format!(
                "bash -c 'while [ $SECONDS -lt {} ]; do :; done' & sleep 30 & wait",
                fixtures::FIXTURE_LIFETIME_SECS
            ),
        ])
        .process_group(0)
        .spawn()
        .unwrap();
    let root = child.id();
    let mut reaper = fixtures::Reaper::default();
    reaper.group(root);
    let supervisor = Supervisor::new();
    let mut collector = LiveStatsCollector::new();
    collector.set_observed_roots(vec![ObservedRoot {
        pid: root,
        start_time: None,
    }]);
    let known = |collector: &LiveStatsCollector| {
        collector
            .observed_snapshot()
            .get(&root)
            .is_some_and(|tree| tree.stats.child_count >= 2)
    };
    let mut tick = 0_i64;
    while !(known(&collector) && collector.work().listings >= 2) && tick < 20 {
        tick += 1;
        collector.tick(&supervisor, tick * 2_000);
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(known(&collector), "the tree is measured from the listing");
    let before = collector.work();
    for _ in 0..6 {
        tick += 1;
        collector.tick(&supervisor, tick * 2_000);
        std::thread::sleep(std::time::Duration::from_millis(400));
    }
    let after = collector.work();
    let listings = after.listings - before.listings;
    let measured = after.listed_read - before.listed_read;
    assert!(
        listings >= 2 && measured >= 3 * listings,
        "{listings} listings measured {measured}"
    );
    assert_eq!(
        after.listed_whole, before.listed_whole,
        "{listings} listings of a known tree read processes whole"
    );
    let tree = collector.observed_snapshot().get(&root).cloned().unwrap();
    let busiest = tree
        .rows
        .iter()
        .filter_map(|row| row.cpu_pct)
        .fold(0.0_f64, f64::max);
    assert!(
        busiest > 30.0,
        "the busy helper reads busy, from its task record: {:?}",
        tree.rows
    );
    drop(reaper);
    let _ = child.wait();
}

/// AJ-E805 (0.4.5, idle CPU; D-110): after its first, a full scan reads
/// whole only the processes that are new since; every process's memory is
/// still there for This Mac's other apps. It read every process on the
/// Mac whole (arguments and all) every 10 s.
#[cfg(target_os = "macos")]
#[test]
fn a_full_scan_reads_the_new_processes_not_every_one() {
    let supervisor = Supervisor::new();
    let mut collector = LiveStatsCollector::new();
    for tick in 1..=4 {
        collector.tick(&supervisor, i64::from(tick) * 2_000);
    }
    let before = collector.work();
    collector.tick(&supervisor, 10_000);
    let after = collector.work();
    assert_eq!(
        after.full_scans,
        before.full_scans + 1,
        "tick 5 is a full scan"
    );
    let read = after.full_read - before.full_read;
    let others = collector.other_processes();
    assert!(
        read < 60 && others.len() > 20,
        "a full scan read {read} whole; {} other processes measured",
        others.len()
    );
    assert!(others.iter().all(|process| process.rss_bytes > 0));
}

/// Review of #68: a helper of an observed tree is refreshed on EVERY tick,
/// not only on full scans. `sysinfo` divides a process's CPU delta since
/// its own last refresh by the time since the last refresh call, so a
/// helper skipped on the hot ticks read several times too high at each
/// full scan and froze in between. One busy helper (a single-threaded
/// loop, at most one core) must never read far above 100 %.
#[cfg(unix)]
#[test]
fn a_busy_helper_reads_one_core_not_five() {
    // The busy loop stops itself after the fixtures' lifetime (bash's
    // `SECONDS`, no forks), and its group dies with the test, a failed
    // assertion's unwind included: a leaked one would hold a core.
    let mut child = std::process::Command::new("/bin/sh")
        .args([
            "-c",
            &format!(
                "bash -c 'while [ $SECONDS -lt {} ]; do :; done' & wait",
                fixtures::FIXTURE_LIFETIME_SECS
            ),
        ])
        .process_group(0)
        .spawn()
        .unwrap();
    let root = child.id();
    let mut reaper = fixtures::Reaper::default();
    reaper.group(root);
    let supervisor = Supervisor::new();
    let mut collector = LiveStatsCollector::new();
    collector.set_observed_roots(vec![ObservedRoot {
        pid: root,
        start_time: None,
    }]);
    let mut readings = Vec::new();
    // Ticks 1–3 are full scans (warm-up), then every 5th: 13 ticks cover
    // hot ticks and two full scans after the helper is known.
    for tick in 1..=13_i64 {
        collector.tick(&supervisor, tick * 300);
        std::thread::sleep(std::time::Duration::from_millis(300));
        if tick > 3
            && let Some(tree) = collector.observed_snapshot().get(&root)
            && let Some(cpu) = tree.stats.cpu_pct
        {
            readings.push(cpu);
        }
    }
    drop(reaper);
    let _ = child.wait();
    assert!(readings.len() >= 8, "measured: {readings:?}");
    let max = readings.iter().copied().fold(0.0_f64, f64::max);
    assert!(
        max < 160.0,
        "a single busy helper read {max:.0} % of a core: {readings:?}"
    );
    assert!(
        readings.iter().filter(|cpu| **cpu > 50.0).count() >= readings.len() / 2,
        "and it reads as busy, not frozen at a stale value: {readings:?}"
    );
}

/// Review of #68: a root is pinned to the process the scan saw. If the pid
/// now names a different process (another start time), it is never
/// measured as the tool and is dropped.
#[cfg(unix)]
#[test]
fn a_reused_pid_is_never_measured_as_the_tool() {
    let mut child = std::process::Command::new("/bin/sleep")
        .arg("30")
        .spawn()
        .unwrap();
    let pid = child.id();
    let supervisor = Supervisor::new();
    let mut collector = LiveStatsCollector::new();
    // The scan saw a process with this pid that started at another time.
    collector.set_observed_roots(vec![ObservedRoot {
        pid,
        start_time: Some(1),
    }]);
    for tick in 1..=3_i64 {
        collector.tick(&supervisor, tick * 2_000);
    }
    assert!(
        !collector.observed_snapshot().contains_key(&pid),
        "a different process under a reused pid is not the tool"
    );
    child.kill().unwrap();
    let _ = child.wait();
}
