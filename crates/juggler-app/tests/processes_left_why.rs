//! 0.5.5 J25: why processes were left behind, from facts already known
//! (fixture inputs, no OS, no store): a session paused at its usage
//! limit whose processes still run (kept: not to clean up, no attention,
//! the paused session counted), one paused while its tool is still open,
//! stopped by you, crashed, finished, and another app's session whose
//! leftovers lost their parent (orphaned) or still have it (ended).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    reason = "test code: fixtures and asserts (QUALITY.md §2)"
)]

use juggler_app::features::processes::dto::ProcessCountsInfo;
use juggler_app::features::processes::model::{
    self, Inputs, LeftWhy, LeftoverInput, Live, OursInput, SessionEnd,
};
use juggler_app::features::sessions::paused::PausedInfo;
use juggler_core::model::Ending;
use juggler_core::storage::{LedgerRow, Sighting};

const NOW: i64 = 1_800_000_000_000;
const HOUR: i64 = 3_600_000;

fn ledger(session: &str, pid: u32, role: &str, state: &str, cmd: &str) -> LedgerRow {
    LedgerRow {
        pid: Some(pid),
        pgid: Some(pid),
        started_at: Some(i64::from(pid) * 10),
        exe_path: format!("/usr/local/bin/{}", cmd.split(' ').next().unwrap()),
        cmdline_hash: "h".into(),
        cmdline_trunc: cmd.into(),
        boot_id: "b".into(),
        session_id: session.into(),
        instance_id: None,
        provider: "tool-a".into(),
        account_id: Some("acct-work".into()),
        project_id: None,
        machine_id: "m".into(),
        root_pid: Some(100),
        parent_pid: Some(100),
        depth: 1,
        role: role.into(),
        state: state.into(),
        listens_on: None,
        cwd: "/x".into(),
        peak_rss: Some(1_000),
        peak_cpu: None,
        exit_kind: None,
        reaped_by_us: None,
        escaped_group: false,
        down_period: false,
        first_seen: 0,
        last_seen: 0,
    }
}

fn live(pid: u32, parent: u32, name: &str) -> Live {
    Live {
        pid,
        start_time: i64::from(pid) * 10,
        parent_pid: Some(parent),
        name: name.into(),
        cpu_pct: Some(0.0),
        rss_bytes: 50_000_000,
        cpu_time_ms: 1_000,
        zombie: false,
    }
}

fn paused() -> PausedInfo {
    PausedInfo {
        at_ms: Some(NOW - 37 * HOUR),
        window: Some("weekly".into()),
        resets_at_ms: Some(NOW + 20 * HOUR),
    }
}

/// An AI Juggler session that ended and left a dev server running (its
/// parent gone: launchd took it), with what is known of its end.
fn ended_ours(inputs: &mut Inputs, id: &str, pid: u32, end: Option<SessionEnd>) {
    inputs.live.insert(pid, live(pid, 1, "node"));
    inputs.ours.push(OursInput {
        session_id: id.into(),
        tool: "tool-a".into(),
        title: id.into(),
        finished: true,
        marked_ended: true,
        rows: vec![ledger(id, pid, "helper", "orphaned", "node vite")],
        ..OursInput::default()
    });
    if let Some(end) = end {
        inputs.ends.insert(format!("s:ours:{id}"), end);
    }
}

/// Another app's ended session's leftover tree: `top`'s parent is
/// `parent`, and each next one's the one before.
fn leftover(inputs: &mut Inputs, session: &str, pids: &[(u32, &str)], parent: u32) {
    let mut up = parent;
    for (pid, name) in pids {
        inputs.leftovers.push(LeftoverInput {
            sighting: Sighting {
                pid: *pid,
                start_time: i64::from(*pid) * 10,
                boot_id: "b".into(),
                exe_name: (*name).into(),
                cmd_hash: "x".into(),
                tool: "tool-a".into(),
                session_id: session.into(),
                app: Some("An App".into()),
                session_root: false,
                parent_pid: Some(up),
                first_seen: 0,
                last_seen: NOW,
            },
            live: live(*pid, up, name),
        });
        up = *pid;
    }
}

fn session<'a>(graph: &'a model::Graph, key: &str) -> &'a model::SessionNode {
    graph
        .apps
        .iter()
        .flat_map(|app| app.sessions.iter())
        .find(|session| session.key == key)
        .unwrap_or_else(|| panic!("{key} in the graph"))
}

fn base() -> Inputs {
    Inputs {
        now_ms: NOW,
        own_pid: 7,
        ..Inputs::default()
    }
}

/// The maintainer's case: a conversation whose account ran out of usage
/// mid-work, its bash → pnpm → next (:47300) still running 37 hours on.
/// They are Paused (kept for its work): not "to clean up", no attention;
/// the paused session is counted, and its state carries the pause.
#[test]
fn a_session_paused_at_its_limit_keeps_its_live_processes() {
    let mut inputs = base();
    leftover(
        &mut inputs,
        "conv-paused",
        &[(900, "bash"), (901, "pnpm"), (902, "next-server")],
        1,
    );
    inputs.ports.insert(902, vec![47300]);
    inputs.ends.insert(
        "s:theirs:tool-a:conv-paused".into(),
        SessionEnd {
            paused: Some(paused()),
            how: None,
        },
    );
    let graph = model::build(&inputs);
    let node = session(&graph, "s:theirs:tool-a:conv-paused");
    assert_eq!(node.left, Some(LeftWhy::Paused));
    assert_eq!(node.paused, Some(paused()));
    assert_eq!(node.rollup.to_clean, 3, "its own Clean up stays offered");
    assert_eq!(node.rollup.paused, 3);
    assert!(node.processes.iter().all(|process| !process.attention));
    let counts = ProcessCountsInfo::of(&graph.counts);
    assert_eq!(
        (counts.to_clean, counts.paused, counts.paused_sessions),
        (0, 3, 1)
    );
    assert_eq!(counts.attention, 0, "amber only for what needs you");
    // Needs you's line opens Needs attention: the paused group is there,
    // its reason with it.
    let input = juggler_app::features::processes::dto::ProcessQueryInput {
        view: "attention".into(),
        ..Default::default()
    };
    let rows = juggler_app::features::processes::query::rows(&graph, &input);
    let head = rows
        .iter()
        .find(|row| row.key == "s:theirs:tool-a:conv-paused")
        .expect("the paused session in Needs attention");
    let info = head.session.as_ref().unwrap();
    assert_eq!(info.left_why.as_deref(), Some("paused"));
    assert_eq!(info.paused, Some(paused()));
    assert_eq!(
        rows.iter().filter(|row| row.kind == "process").count(),
        3,
        "its three processes listed"
    );
}

/// AI Juggler's session open at its limit (its tool waits): its
/// processes run, nothing is left behind, and it says it's paused.
#[test]
fn a_session_paused_while_its_tool_is_open_says_so() {
    let mut inputs = base();
    let rows = vec![
        ledger("s-open", 100, "root", "running", "claude"),
        ledger("s-open", 101, "helper", "running", "node vite"),
    ];
    inputs.live.insert(100, live(100, 50, "claude"));
    inputs.live.insert(101, live(101, 100, "node"));
    inputs.ours.push(OursInput {
        session_id: "s-open".into(),
        tool: "tool-a".into(),
        title: "Open at its limit".into(),
        rows,
        ..OursInput::default()
    });
    inputs.ends.insert(
        "s:ours:s-open".into(),
        SessionEnd {
            paused: Some(paused()),
            how: None,
        },
    );
    let graph = model::build(&inputs);
    let node = session(&graph, "s:ours:s-open");
    assert!(node.alive);
    assert_eq!(node.paused, Some(paused()));
    assert_eq!(node.left, None, "nothing was left behind");
    assert_eq!(graph.counts.paused_sessions, 0);
}

/// AI Juggler's own sessions: how each ended names why its dev server
/// still runs; one with nothing known whose parent is gone is orphaned.
#[test]
fn how_a_session_ended_names_why_its_processes_run() {
    let mut inputs = base();
    let how = |how| {
        Some(SessionEnd {
            paused: None,
            how: Some(how),
        })
    };
    ended_ours(&mut inputs, "s-stopped", 200, how(Ending::StoppedByYou));
    ended_ours(&mut inputs, "s-crashed", 210, how(Ending::Crashed));
    ended_ours(&mut inputs, "s-error", 220, how(Ending::Error));
    ended_ours(&mut inputs, "s-finished", 230, how(Ending::Finished));
    ended_ours(&mut inputs, "s-unknown", 240, None);
    ended_ours(
        &mut inputs,
        "s-paused",
        250,
        Some(SessionEnd {
            paused: Some(paused()),
            how: None,
        }),
    );
    let graph = model::build(&inputs);
    let why = |id: &str| session(&graph, &format!("s:ours:{id}")).left;
    assert_eq!(why("s-stopped"), Some(LeftWhy::StoppedByYou));
    assert_eq!(why("s-crashed"), Some(LeftWhy::Crashed));
    assert_eq!(why("s-error"), Some(LeftWhy::Crashed));
    assert_eq!(why("s-finished"), Some(LeftWhy::Ended));
    assert_eq!(why("s-unknown"), Some(LeftWhy::Orphaned));
    assert_eq!(why("s-paused"), Some(LeftWhy::Paused));
    // Five to clean up; the paused one's kept, and counted apart.
    assert_eq!(
        (
            graph.counts.to_clean,
            graph.counts.paused,
            graph.counts.paused_sessions
        ),
        (5, 1, 1)
    );
    // Each process still needs the user but the paused one's.
    let attention: Vec<bool> = [200, 210, 220, 230, 240, 250]
        .iter()
        .map(|pid| {
            graph
                .apps
                .iter()
                .flat_map(|app| app.sessions.iter())
                .flat_map(|session| session.processes.iter())
                .find(|node| node.pid == *pid)
                .unwrap()
                .attention
        })
        .collect();
    assert_eq!(attention, [true, true, true, true, true, false]);
}

/// Another app's ended session (its reader never says how): leftovers
/// whose parent is gone (launchd, pid 1) are orphaned; ones whose parent
/// still runs outside them (a shell the user keeps) ended without them.
#[test]
fn another_apps_leftovers_are_orphaned_or_ended_by_their_parent() {
    let mut inputs = base();
    leftover(
        &mut inputs,
        "conv-orphan",
        &[(700, "bash"), (701, "turbo")],
        1,
    );
    leftover(&mut inputs, "conv-held", &[(800, "postcss")], 650);
    let graph = model::build(&inputs);
    assert_eq!(
        session(&graph, "s:theirs:tool-a:conv-orphan").left,
        Some(LeftWhy::Orphaned)
    );
    assert_eq!(
        session(&graph, "s:theirs:tool-a:conv-held").left,
        Some(LeftWhy::Ended)
    );
    assert_eq!(graph.counts.to_clean, 3);
    assert_eq!(graph.counts.paused_sessions, 0);
}

/// The words the page and the notice read for each reason.
#[test]
fn each_reason_has_its_stable_word() {
    let words: Vec<&str> = [
        LeftWhy::Paused,
        LeftWhy::StoppedByYou,
        LeftWhy::Crashed,
        LeftWhy::Orphaned,
        LeftWhy::Ended,
    ]
    .iter()
    .map(|why| why.word())
    .collect();
    assert_eq!(words, ["paused", "stopped", "crashed", "orphaned", "ended"]);
    use juggler_app::features::notifications::needs::{left_behind_detail, left_behind_title};
    assert_eq!(left_behind_title(37), "37 processes left behind");
    assert_eq!(left_behind_title(1), "1 process left behind");
    assert_eq!(left_behind_detail(1), "1 paused session (out of usage)");
    assert_eq!(left_behind_detail(2), "2 paused sessions (out of usage)");
    assert_eq!(left_behind_detail(0), "after their sessions closed");
}
