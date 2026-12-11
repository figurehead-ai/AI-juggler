//! 0.5.6 finding 6: outsized processes are listed and counted to clean up
//! whoever started them; the ones outside every session are grouped by the
//! session or project they are tied to; nothing AI Juggler can't act on is
//! counted; the extremes (60 GB, 3,000 processes) build and page.

use std::collections::HashMap;

use juggler_core::storage::MarkKind;

use super::adopt::{Likely, Owner, ProjectPlace, SessionPlace, Stray};
use super::dto::ProcessQueryInput;
use super::model::{
    Inputs, Live, OUTSIDE_KEY, Outsized, ProcState, StopPath, TheirsInput, build, never,
};

const NOW: i64 = 1_800_000_000_000;
const GIB: u64 = 1024 * 1024 * 1024;

fn live(pid: u32, parent: u32, name: &str, rss: u64) -> Live {
    Live {
        pid,
        start_time: i64::from(pid) * 10,
        parent_pid: Some(parent),
        name: name.into(),
        cpu_pct: Some(1.0),
        rss_bytes: rss,
        ..Live::default()
    }
}

fn base() -> Inputs {
    Inputs {
        now_ms: NOW,
        own_pid: 9,
        ..Inputs::default()
    }
}

fn outsized(rss: u64) -> Outsized {
    Outsized {
        rss_bytes: rss,
        ..Outsized::default()
    }
}

/// Another app's live session: its own process 100 and a dev server 101
/// at 27 GB.
fn live_session() -> Inputs {
    let mut inputs = base();
    inputs.theirs.push(TheirsInput {
        root_pid: 100,
        root_start: 1_000,
        ..super::sightings::tests::session(vec![
            live(100, 1, "tool", GIB / 4),
            live(101, 100, "next-server", 27 * GIB),
        ])
    });
    inputs.outsized.insert((101, 1_010), outsized(27 * GIB));
    inputs
}

fn stray(pid: u32, exe: &str, likely: Likely) -> Stray {
    Stray {
        live: live(pid, 1, "next-server", 27 * GIB),
        exe: exe.into(),
        cmd: String::new(),
        owned: Some(true),
        likely,
        owner: None,
        session: None,
        project: None,
    }
}

#[test]
fn an_outsized_process_in_a_running_session_counts_to_clean_up() {
    let mut inputs = live_session();
    let graph = build(&inputs);
    assert_eq!(graph.counts.to_clean, 1, "whoever started it");
    assert_eq!(graph.counts.outsized, 1);
    let node = graph
        .session_processes()
        .find(|node| node.pid == 101)
        .expect("listed in its session");
    assert!(node.heavy && node.attention, "under Needs attention too");
    assert_eq!(node.state, ProcState::Idle, "its state is its own");
    assert!(graph.outsized.contains_key(&node.key));
    // The user's Keep takes it out of the count.
    inputs.marks.insert((101, 1_010), (MarkKind::Keep, None));
    let kept = build(&inputs);
    assert_eq!(kept.counts.to_clean, 0);
    assert_eq!(kept.counts.outsized, 0);
}

#[test]
fn an_outsized_process_outside_every_session_is_listed_with_a_safe_stop() {
    let mut inputs = base();
    let unknown = stray(500, "/opt/tools/node", Likely::Unknown);
    inputs.outsized.insert((500, 5_000), outsized(27 * GIB));
    inputs.strays.push(unknown);
    let graph = build(&inputs);
    let app = graph
        .apps
        .iter()
        .find(|app| app.key == OUTSIDE_KEY)
        .expect("listed outside a session");
    let session = &app.sessions[0];
    assert_eq!(session.key, "s:outside:none");
    assert_eq!(session.likely, Some(Likely::Unknown));
    let node = &session.processes[0];
    assert_eq!(
        node.stop,
        StopPath::Observed,
        "the user's own stop, checked"
    );
    assert_eq!(graph.counts.to_clean, 1);
    assert_eq!(graph.counts.sessions, 0, "not a session");
    // The page says why and where.
    let rows = super::query::rows(
        &graph,
        &ProcessQueryInput {
            view: "attention".into(),
            ..ProcessQueryInput::default()
        },
    );
    let row = rows
        .iter()
        .find(|row| row.key == node.key)
        .expect("in Needs attention");
    assert_eq!(
        row.process.as_ref().and_then(|p| p.outsized.as_deref()),
        Some("Using 27 GB of memory")
    );
    assert_eq!(row.owner_words, super::query::OUTSIDE_OWNER);
    let group = rows
        .iter()
        .find(|row| row.key == session.key)
        .expect("its group");
    assert_eq!(
        group.session.as_ref().and_then(|s| s.likely.as_deref()),
        Some("No session AI Juggler knows started it")
    );
}

/// 0.5.8 (the RC's preflight): the qa scenarios' counts leave outsized
/// processes out as `to_clean - outsized` and the rows without an outsized
/// reason (PD4's stopped-leftover test: another project's idle 11 GB
/// process on the Mac counted as a second leftover). That holds only if an
/// outsized idle process outside every session adds exactly one to each
/// count and its row, alone, says it is outsized.
#[test]
fn an_outsized_idle_process_adds_one_to_clean_up_and_one_outsized_and_says_so() {
    let mut inputs = base();
    inputs
        .strays
        .push(stray(500, "/opt/tools/node", Likely::Unknown));
    // A second stray that isn't outsized: not counted, not in Needs attention.
    inputs.strays.push(Stray {
        live: live(501, 1, "node", GIB / 2),
        ..stray(501, "/opt/tools/node", Likely::Unknown)
    });
    let without = build(&inputs);
    assert_eq!((without.counts.to_clean, without.counts.outsized), (0, 0));
    inputs.outsized.insert((500, 5_000), outsized(11 * GIB));
    let graph = build(&inputs);
    let node = graph
        .apps
        .iter()
        .flat_map(|app| app.sessions.iter())
        .flat_map(|session| session.processes.iter())
        .find(|node| node.pid == 500)
        .expect("listed");
    assert_eq!(
        node.state,
        ProcState::Idle,
        "idle: never to clean by its state"
    );
    assert_eq!(
        graph.counts.to_clean, 1,
        "outsized: to clean up all the same"
    );
    assert_eq!(graph.counts.outsized, 1, "and counted as outsized");
    assert_eq!(graph.counts.to_clean - graph.counts.outsized, 0);
    let rows = super::query::rows(
        &graph,
        &ProcessQueryInput {
            view: "attention".into(),
            ..ProcessQueryInput::default()
        },
    );
    let processes: Vec<_> = rows.iter().filter(|row| row.kind == "process").collect();
    assert_eq!(processes.len(), 1, "only the outsized one is listed");
    assert_eq!(
        processes[0]
            .process
            .as_ref()
            .and_then(|p| p.outsized.as_deref()),
        Some("Using 11 GB of memory")
    );
    let without_outsized = processes
        .iter()
        .filter(|row| row.process.as_ref().is_none_or(|p| p.outsized.is_none()))
        .count();
    assert_eq!(without_outsized, 0);
}

#[test]
fn what_ai_juggler_cant_act_on_is_listed_but_never_counted() {
    let mut inputs = base();
    // The OS's own folder on the platform the tests run on (Linux has no /System).
    let vm = format!(
        "{}vm",
        juggler_adapter::system_tools::SYSTEM_PROGRAM_DIRS[0]
    );
    let system = stray(600, &vm, Likely::Unknown);
    let mut theirs = stray(601, "/opt/tools/node", Likely::Unknown);
    theirs.owned = Some(false);
    let mut unknown_owner = stray(602, "/opt/tools/node", Likely::Unknown);
    unknown_owner.owned = None;
    for pid in [600, 601, 602] {
        inputs
            .outsized
            .insert((pid, i64::from(pid) * 10), outsized(14 * GIB));
    }
    inputs.strays.extend([system, theirs, unknown_owner]);
    let graph = build(&inputs);
    assert_eq!(graph.counts.to_clean, 0);
    let stops: HashMap<u32, StopPath> = graph
        .session_processes()
        .map(|node| (node.pid, node.stop.clone()))
        .collect();
    assert_eq!(stops[&600], StopPath::Never(never::SYSTEM));
    assert_eq!(stops[&601], StopPath::Never(never::NOT_MINE));
    assert_eq!(stops[&602], StopPath::Never(never::NOT_MINE));
    assert_eq!(graph.outsized.len(), 3, "listed on This Mac all the same");
}

#[test]
fn a_port_holder_picked_up_by_its_folder_is_left_behind_under_its_session() {
    let mut inputs = base();
    let mut dev = stray(700, "/opt/tools/node", Likely::Folder);
    dev.live.rss_bytes = GIB / 2;
    dev.project = Some(ProjectPlace {
        id: "p-web".into(),
        name: "web".into(),
        root: "/work/web".into(),
    });
    dev.session = Some(SessionPlace {
        key: "s:theirs:tool-a:conv-9".into(),
        session_id: "conv-9".into(),
        tool: "tool-a".into(),
        title: "Ship the page".into(),
        folder: Some("/work/web".into()),
        alive: false,
        ..SessionPlace::default()
    });
    inputs.ports.insert(700, vec![47_300]);
    inputs.strays.push(dev);
    let graph = build(&inputs);
    let session = graph
        .apps
        .iter()
        .flat_map(|app| app.sessions.iter())
        .find(|session| session.key == "s:outside:theirs:tool-a:conv-9")
        .expect("grouped under its likely session");
    assert_eq!(session.title, "Ship the page");
    assert_eq!(session.project_id.as_deref(), Some("p-web"));
    assert_eq!(session.processes[0].state, ProcState::LeftBehind);
    assert_eq!(session.processes[0].stop, StopPath::Observed);
    assert_eq!(graph.counts.to_clean, 1, "left behind");
    assert_eq!(graph.counts.outsized, 0, "not outsized");
    assert_eq!(
        super::query::likely_words(session),
        Some("Probably this session's: it runs in its folder")
    );
}

#[test]
fn a_process_whose_chain_reaches_a_running_session_of_another_app_waits_for_it() {
    let mut inputs = base();
    let mut child = stray(800, "/opt/tools/node", Likely::Ancestry);
    child.owner = Some(Owner::Theirs {
        tool: "tool-a".into(),
        session_id: "conv-2".into(),
        app: None,
    });
    child.session = Some(SessionPlace {
        key: "s:theirs:tool-a:conv-2".into(),
        session_id: "conv-2".into(),
        alive: true,
        ..SessionPlace::default()
    });
    inputs.outsized.insert((800, 8_000), outsized(27 * GIB));
    inputs.strays.push(child);
    let graph = build(&inputs);
    let node = graph
        .session_processes()
        .find(|node| node.pid == 800)
        .unwrap();
    assert_eq!(node.stop, StopPath::Never(never::SESSION_RUNS), "D-41b");
    assert_eq!(
        graph.counts.to_clean, 1,
        "counted all the same: its app can stop it"
    );
}

#[test]
fn this_mac_lists_outsized_ones_apart_from_left_behind() {
    let mut inputs = live_session();
    let mut big = stray(500, "/opt/tools/node", Likely::Unknown);
    big.live.rss_bytes = 40 * GIB;
    inputs.strays.push(big);
    inputs.outsized.insert((500, 5_000), outsized(40 * GIB));
    let processes = super::Processes::default();
    processes.set_graph_for_test(build(&inputs));
    assert_eq!(processes.leftovers(), Some((0, 0)), "none left behind");
    let (list, total) = processes.outsized(1);
    assert_eq!(total, 2);
    assert_eq!(list.len(), 1, "biggest first, at most the limit");
    assert_eq!(list[0].pid, 500);
    assert!(list[0].counted);
    assert_eq!(list[0].why, "Using 40 GB of memory");
    assert_eq!(list[0].place, "No session AI Juggler knows started it");
    let (all, _) = processes.outsized(10);
    assert_eq!(all[1].place, "Fix the login · An app");
}

/// Extreme values: 3,000 processes outside every session at 60 GB each
/// build, sum without overflow and page.
#[test]
fn three_thousand_processes_at_sixty_gb_build_and_page() {
    let mut inputs = base();
    for n in 0..3_000_u32 {
        let pid = 10_000 + n;
        let mut one = stray(pid, "/opt/tools/node", Likely::Unknown);
        one.live.rss_bytes = 60 * GIB;
        inputs
            .outsized
            .insert((pid, i64::from(pid) * 10), outsized(60 * GIB));
        inputs.strays.push(one);
    }
    let graph = build(&inputs);
    assert_eq!(graph.counts.to_clean, 3_000);
    assert_eq!(graph.counts.processes, 3_000);
    let app = graph
        .apps
        .iter()
        .find(|app| app.key == OUTSIDE_KEY)
        .unwrap();
    assert_eq!(app.rollup.rss_bytes, 3_000 * 60 * GIB, "no overflow");
    let rows = super::query::rows(
        &graph,
        &ProcessQueryInput {
            view: "attention".into(),
            ..ProcessQueryInput::default()
        },
    );
    assert_eq!(rows.len(), 3_002, "the app, its row and every process");
    let (page, next, total) = super::query::page(rows, None, Some(200));
    assert_eq!((page.len(), total), (200, 3_002));
    assert!(next.is_some());
}
