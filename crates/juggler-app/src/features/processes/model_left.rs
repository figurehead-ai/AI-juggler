//! What no running session holds: other apps' ended sessions with
//! processes left (one node per leftover), and the processes outside every
//! session's tree (0.5.6 finding 6), grouped under "Outside a session".

#[allow(
    clippy::wildcard_imports,
    reason = "the graph's own module: its types and helpers"
)]
use super::*;

/// A live session's state: working while a turn runs or any of its
/// processes is busy, idle otherwise (the 0.2 walk, F5: a session whose
/// files said idle showed "Idle" at 223 % CPU).
pub(super) fn live_state(busy: Option<bool>, behind: bool, processes: &[ProcNode]) -> &'static str {
    if behind && busy != Some(true) {
        crate::features::conversations::still_running::WORD
    } else if busy == Some(true)
        || processes
            .iter()
            .any(|node| node.state == ProcState::Working)
    {
        "working"
    } else {
        "idle"
    }
}

/// 0.5.6 finding 6: the app row the processes outside every session are
/// listed under.
pub const OUTSIDE_NAME: &str = "Outside a session";
/// Its key.
pub const OUTSIDE_KEY: &str = "a:outside";

/// One process outside every session's tree ([`super::adopt`]).
fn stray_node(ctx: &Ctx<'_>, stray: &Stray) -> ProcNode {
    let inputs = ctx.inputs;
    let live = &stray.live;
    let role = role_of(&stray.exe, &stray.cmd, false);
    let alive = stray.session.as_ref().is_some_and(|session| session.alive);
    let state = if live.zombie {
        ProcState::Zombie
    } else if alive || stray.likely == Likely::Unknown {
        busy_or_quiet(live.cpu_pct)
    } else {
        // Its session (or the project's) ended without it.
        ProcState::LeftBehind
    };
    let their_runs =
        alive && matches!(stray.owner, Some(super::super::adopt::Owner::Theirs { .. }));
    let stop = if role.ours_internal() {
        StopPath::Never(never::OWN)
    } else {
        super::super::adopt::blocked(
            live.pid,
            &stray.exe,
            stray.owned,
            live.zombie,
            their_runs,
            inputs.own_pid,
        )
        .map_or(StopPath::Observed, |blocked| {
            StopPath::Never(blocked.never())
        })
    };
    let origin = if stray.session.as_ref().is_some_and(|session| session.ours) {
        Origin::Ours
    } else {
        Origin::Theirs
    };
    let mut node = ctx.node(live, &stray.cmd, role, (state, origin, stop));
    // Nothing AI Juggler can act on needs the user (macOS's, another
    // user's): listed, never counted.
    node.heavy &= counts_outsized(&node);
    node
}

/// How sure a group of processes outside a session is of its session.
const fn certainty(likely: Likely) -> u8 {
    match likely {
        Likely::Ancestry => 0,
        Likely::Folder => 1,
        Likely::Unknown => 2,
    }
}

/// The row a process outside a session is grouped under: its session's,
/// else its project's, else none.
fn stray_group(stray: &Stray) -> String {
    match (&stray.session, &stray.project) {
        (Some(session), _) => session.key.trim_start_matches("s:").to_owned(),
        (None, Some(project)) => format!("project:{}", project.id),
        (None, None) => "none".to_owned(),
    }
}

/// One group's row: the session (or project) its processes are tied to.
fn stray_session(ctx: &Ctx<'_>, group: &str, strays: &[&Stray]) -> SessionNode {
    let first = strays[0];
    let likely = strays
        .iter()
        .map(|stray| stray.likely)
        .min_by_key(|likely| certainty(*likely))
        .unwrap_or(Likely::Unknown);
    let nodes: Vec<ProcNode> = strays.iter().map(|stray| stray_node(ctx, stray)).collect();
    let processes = tree_order(nodes, None);
    let session = first.session.as_ref();
    let project = first.project.as_ref();
    let alive = session.is_some_and(|session| session.alive);
    let origin = if session.is_some_and(|session| session.ours) {
        Origin::Ours
    } else {
        Origin::Theirs
    };
    finish_session(
        SessionNode {
            key: format!("s:outside:{group}"),
            session_id: session
                .map(|session| session.session_id.clone())
                .unwrap_or_default(),
            tool: session
                .map(|session| session.tool.clone())
                .unwrap_or_default(),
            project_id: project
                .map(|project| project.id.clone())
                .or_else(|| session.and_then(|session| session.project_id.clone())),
            title: session
                .map(|session| session.title.clone())
                .filter(|title| !title.trim().is_empty())
                .or_else(|| project.map(|project| project.name.clone()))
                .unwrap_or_default(),
            folder: session
                .and_then(|session| session.folder.clone())
                .or_else(|| project.map(|project| project.root.clone())),
            alive: false,
            state: if alive || session.is_none() {
                live_state(None, false, &processes)
            } else {
                "ended"
            },
            processes,
            likely: Some(likely),
            ..SessionNode::blank(origin)
        },
        ctx.inputs,
    )
}

/// The processes outside every session's tree, one row per session (or
/// project) they are tied to, under [`OUTSIDE_NAME`]; `None` when there are
/// none. A process a session's tree already lists is never listed twice.
pub(super) fn outside_app(
    ctx: &Ctx<'_>,
    ours: &[AppNode],
    theirs: &HashMap<String, AppNode>,
) -> Option<AppNode> {
    let inputs = ctx.inputs;
    if inputs.strays.is_empty() {
        return None;
    }
    let held = held_pids(ours, theirs);
    let mut groups: std::collections::BTreeMap<String, Vec<&Stray>> =
        std::collections::BTreeMap::new();
    for stray in &inputs.strays {
        if held.contains(&stray.live.pid) || stray.live.pid == inputs.own_pid {
            continue;
        }
        groups.entry(stray_group(stray)).or_default().push(stray);
    }
    let sessions: Vec<SessionNode> = groups
        .iter()
        .map(|(group, strays)| stray_session(ctx, group, strays))
        .collect();
    (!sessions.is_empty()).then(|| AppNode {
        key: OUTSIDE_KEY.to_owned(),
        app_id: None,
        name: OUTSIDE_NAME.to_owned(),
        pid: None,
        ours: false,
        kind: Some("outside".to_owned()),
        sessions,
        rollup: Rollup::default(),
    })
}

/// Other apps' ended sessions, from their leftovers: one session node per
/// `(tool, session)`, with the app the sighting names.
#[allow(
    clippy::too_many_lines,
    reason = "one node per leftover, then one session each"
)]
pub(super) fn leftover_sessions(ctx: &Ctx<'_>) -> Vec<(AppRef, SessionNode)> {
    let inputs = ctx.inputs;
    let mut by_session: HashMap<(String, String), (AppRef, Vec<ProcNode>)> = HashMap::new();
    for leftover in &inputs.leftovers {
        let sighting = &leftover.sighting;
        let live = &leftover.live;
        if live.pid == inputs.own_pid {
            continue;
        }
        let (exe, cmd) = inputs
            .commands
            .get(&live.pid)
            .cloned()
            .unwrap_or_else(|| (sighting.exe_name.clone(), String::new()));
        let role = role_of(&exe, &cmd, sighting.session_root);
        let state = if live.zombie {
            ProcState::Zombie
        } else if sighting.session_root {
            // Its own process still runs: the session hasn't ended.
            busy_or_quiet(live.cpu_pct)
        } else {
            ProcState::LeftBehind
        };
        let stop = if role.ours_internal() {
            StopPath::Never(never::OWN)
        } else if live.zombie {
            StopPath::Never(never::ZOMBIE)
        } else if sighting.session_root {
            StopPath::Never(never::THEIR_TOOL)
        } else {
            StopPath::Observed
        };
        let node = ctx.node(live, &cmd, role, (state, Origin::Theirs, stop));
        let app = AppRef {
            app_id: None,
            name: sighting
                .app
                .clone()
                .unwrap_or_else(|| "Terminal".to_owned()),
            pid: None,
            kind: None,
        };
        by_session
            .entry((sighting.tool.clone(), sighting.session_id.clone()))
            .or_insert_with(|| (app, Vec::new()))
            .1
            .push(node);
    }
    let mut out = Vec::new();
    for ((tool, session_id), (app, nodes)) in by_session {
        let processes = tree_order(nodes, None);
        out.push((
            app,
            finish_session(
                SessionNode {
                    key: format!("s:theirs:{tool}:{session_id}"),
                    session_id: session_id.clone(),
                    tool: tool.clone(),
                    title: inputs
                        .titles
                        .get(&(tool.clone(), session_id.clone()))
                        .cloned()
                        .unwrap_or_default(),
                    folder: inputs
                        .folders
                        .get(&(tool.clone(), session_id.clone()))
                        .cloned(),
                    processes,
                    ..SessionNode::blank(Origin::Theirs)
                },
                inputs,
            ),
        ));
    }
    out
}

/// Every pid a session in `ours` or `theirs` already lists.
pub(super) fn held_pids(ours: &[AppNode], theirs: &HashMap<String, AppNode>) -> HashSet<u32> {
    ours.iter()
        .chain(theirs.values())
        .flat_map(|app| app.sessions.iter())
        .flat_map(|session| session.processes.iter().map(|node| node.pid))
        .collect()
}

impl Graph {
    /// Every process listed under a session, app by app.
    pub fn session_processes(&self) -> impl Iterator<Item = &ProcNode> {
        self.apps
            .iter()
            .flat_map(|app| app.sessions.iter())
            .flat_map(|session| session.processes.iter())
    }
}
