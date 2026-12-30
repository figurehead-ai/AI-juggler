//! The collateral suite for Tier 1 over sessions in the user's own apps:
//! a leftover of a closed CLI session (the test's own `/bin/sleep`, sighted
//! under it) is tidied after the grace, the notice and its Undo window, when
//! the session closed between turns and its Account opted in, audited as
//! `auto:tier-1`. Each other case gets zero signals: a close during a turn,
//! no opt-in, a session paused at its usage limit, a reused pid, a process
//! inside an app bundle, and a session still running.
//!
//! Every process here is the test's own, reaped by a guard.

use std::path::Path;
use std::process::{Child, Command};

use juggler_core::storage::{CleanupTierSettings, Sighting};

use crate::features::processes::model::Origin;
use crate::features::processes::roles::Role;
use crate::features::processes::stop;
use crate::state::AppState;
use crate::test_support::{closed_session, graph_of, leftover_node};

const ACCOUNT: &str = "acct-t1";
const TOOL: &str = juggler_adapters::CLAUDE_CODE_ID;
const SESSION: &str = "c-left";
/// Past the grace (60 s), then past the notice's Undo window (30 s).
const PAST_GRACE: i64 = juggler_supervisor::AUTO_CLEANUP_GRACE_MS + 1_000;
const PAST_WINDOW: i64 = PAST_GRACE + super::super::sweep::TIER2_UNDO_WINDOW_MS + 1_000;

/// The test's own processes, ended and reaped however the test ends.
struct Fixtures(Vec<Child>);

impl Fixtures {
    fn spawn(&mut self, program: &Path) -> u32 {
        let child = Command::new(program).arg("300").spawn().unwrap();
        let pid = child.id();
        self.0.push(child);
        pid
    }

    fn sleep(&mut self) -> u32 {
        self.spawn(Path::new("/bin/sleep"))
    }

    fn end(&mut self, pid: u32) {
        let child = self.0.iter_mut().find(|child| child.id() == pid).unwrap();
        child.kill().unwrap();
        child.wait().unwrap();
    }

    fn alive(&mut self, pid: u32) -> bool {
        let child = self.0.iter_mut().find(|child| child.id() == pid).unwrap();
        child.try_wait().unwrap().is_none()
    }
}

impl Drop for Fixtures {
    fn drop(&mut self) {
        for child in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// How a case differs from the one that is tidied.
#[derive(Clone, Copy, Default)]
struct Case {
    mid_turn: bool,
    not_opted_in: bool,
    paused: bool,
    reused_pid: bool,
    in_bundle: bool,
    session_runs: bool,
}

fn start_of(pid: u32) -> i64 {
    let stop::Seen::Running(now) = stop::read_now(pid) else {
        unreachable!("a running child is readable");
    };
    now.start_time
}

fn sighting(state: &AppState, pid: u32, start: i64, root: bool) -> Sighting {
    Sighting {
        pid,
        start_time: start,
        boot_id: state.ledger.boot_id().to_owned(),
        exe_name: "sleep".into(),
        cmd_hash: "keyed".into(),
        tool: TOOL.into(),
        session_id: SESSION.into(),
        app: Some("Terminal".into()),
        session_root: root,
        parent_pid: Some(1),
        first_seen: 1,
        last_seen: 2,
    }
}

/// Runs `case`: a session in the user's terminal on Account `acct-t1`
/// closed at `t0` and left one process (sighted under it, listed as a dev
/// server); the sweep runs past its grace, then past the notice's window.
/// Returns whether the process still runs, and the audit's actors.
fn run(case: Case) -> (bool, Vec<String>) {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::claude_state(dir.path(), false);
    state
        .storage
        .lock()
        .unwrap()
        .accounts()
        .insert(&crate::test_support::account(
            ACCOUNT,
            TOOL,
            "work",
            dir.path().join("work"),
        ))
        .unwrap();
    state
        .cleanup_settings
        .set(
            ACCOUNT,
            &CleanupTierSettings {
                tier1_opt_in: !case.not_opted_in,
                tier2_opt_in: true,
            },
        )
        .unwrap();
    let mut fixtures = Fixtures(Vec::new());
    // The session's own process ran, and closed (or still runs).
    let root = fixtures.sleep();
    let root_start = start_of(root);
    if !case.session_runs {
        fixtures.end(root);
    }
    let helper = if case.in_bundle {
        let bundle = dir.path().join("An.app/Contents/MacOS");
        std::fs::create_dir_all(&bundle).unwrap();
        std::fs::copy("/bin/sleep", bundle.join("sleep")).unwrap();
        // On macOS a system program copied out of its place runs only once
        // signed again (ad hoc, with the system's own tool); elsewhere it
        // runs as it is. The bundle is told by its path on every system.
        if cfg!(target_os = "macos") {
            let signed = Command::new("/usr/bin/codesign")
                .args(["--sign", "-", "--force"])
                .arg(bundle.join("sleep"))
                .output()
                .unwrap();
            assert!(signed.status.success(), "{signed:?}");
        }
        fixtures.spawn(&bundle.join("sleep"))
    } else {
        fixtures.sleep()
    };
    // A reused pid: what was sighted under this pid started earlier.
    let start = start_of(helper) - if case.reused_pid { 100 } else { 0 };
    state
        .storage
        .lock()
        .unwrap()
        .sightings()
        .record(&[
            sighting(&state, root, root_start, true),
            sighting(&state, helper, start, false),
        ])
        .unwrap();
    let t0 = crate::commands::now_millis();
    state.processes.closed(TOOL, SESSION, !case.mid_turn, t0);
    let mut session = closed_session(
        Origin::Theirs,
        (TOOL, SESSION),
        None,
        vec![leftover_node(helper, start, "node (vite)", Role::DevServer)],
    );
    if case.paused {
        session.paused = Some(crate::features::sessions::paused::PausedInfo::default());
    }
    crate::test_support::outside_conversation(
        &state,
        (ACCOUNT, TOOL),
        SESSION,
        "Tidy the build",
        dir.path(),
        t0 - 60_000,
    );
    state
        .processes
        .set_graph_for_test(graph_of(vec![session], t0));
    // Within the grace: nothing, not even a notice.
    super::super::sweep::auto_cleanup_sweep(&state, t0 + 10_000);
    assert!(state.tier2_pending.lock().unwrap().is_empty());
    super::super::sweep::auto_cleanup_sweep(&state, t0 + PAST_GRACE);
    super::super::sweep::auto_cleanup_sweep(&state, t0 + PAST_WINDOW);
    // `sleep` exits on TERM; give the kernel a moment to say so.
    let mut alive = fixtures.alive(helper);
    for _ in 0..50 {
        if !alive {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        alive = fixtures.alive(helper);
    }
    let actors = state
        .audit
        .history(0)
        .unwrap()
        .into_iter()
        .map(|row| row.actor)
        .collect();
    (alive, actors)
}

#[test]
fn a_leftover_of_a_session_closed_between_turns_is_tidied_at_tier_1() {
    let (alive, actors) = run(Case::default());
    assert!(!alive, "the leftover stopped");
    assert_eq!(actors, [juggler_core::storage::ACTOR_AUTO_TIER1]);
}

#[test]
fn the_notice_comes_first_and_keep_holds_it() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::claude_state(dir.path(), false);
    let now = crate::commands::now_millis();
    let opened = super::super::sweep::notice_window(&state, 77, "k", "node (vite)", now);
    assert!(matches!(opened, super::super::sweep::NoticeWindow::Open));
    crate::features::cleanup::status::cleanup_tier2_decide_arc(&state, 77, true).unwrap();
    let kept = super::super::sweep::notice_window(&state, 77, "k", "node (vite)", now + 60_000);
    assert!(matches!(kept, super::super::sweep::NoticeWindow::Kept));
}

#[test]
fn every_other_case_sends_zero_signals() {
    let cases = [
        (
            "closed during a turn",
            Case {
                mid_turn: true,
                ..Case::default()
            },
        ),
        (
            "not opted in",
            Case {
                not_opted_in: true,
                ..Case::default()
            },
        ),
        (
            "paused at a limit",
            Case {
                paused: true,
                ..Case::default()
            },
        ),
        (
            "a reused pid",
            Case {
                reused_pid: true,
                ..Case::default()
            },
        ),
        (
            "inside an app bundle",
            Case {
                in_bundle: true,
                ..Case::default()
            },
        ),
        (
            "its session still runs",
            Case {
                session_runs: true,
                ..Case::default()
            },
        ),
    ];
    for (name, case) in cases {
        let (alive, actors) = run(case);
        assert!(alive, "{name}: never signalled");
        assert!(actors.is_empty(), "{name}: nothing audited: {actors:?}");
    }
}
