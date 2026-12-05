//! 0.5.6 finding 6: the tick's part for what no session's tree holds: the
//! outsized processes ([`super::outsized`]) and the processes picked up
//! again ([`super::adopt`]), from what the tick already read (its table,
//! the sessions, the sightings) and, once per process found, its folder and
//! owner. A process whose chain reaches another app's session is sighted
//! under it here (written with the tick's other sightings).

use std::collections::{HashMap, HashSet};

use juggler_core::storage::Sighting;
use juggler_supervisor::ProcessTable;

use super::Inner;
use super::adopt::{self, Owner, ProjectPlace, SessionPlace, Stray, World};
use super::model::{Inputs, Outsized};
use super::outsized::{self, Limits};

/// What one tick found.
#[derive(Debug, Default)]
pub(super) struct Found {
    /// The outsized processes, by `(pid, start)`.
    pub outsized: HashMap<(u32, i64), Outsized>,
    /// The processes outside every session's tree to list.
    pub strays: Vec<Stray>,
    /// Sightings of processes picked up again under another app's session.
    pub writes: Vec<Sighting>,
}

/// The tick's own words for what it holds, for [`find`].
pub(super) struct Tick<'a> {
    /// The process table (`None`: not read yet).
    pub table: Option<&'a ProcessTable>,
    /// The graph's inputs as built so far (sessions, leftovers, tools).
    pub inputs: &'a Inputs,
    /// Program, command line and start by pid.
    pub commands: &'a HashMap<u32, (String, String, i64)>,
    /// This Mac's lines.
    pub limits: Limits,
    /// The command-line hash key, when there is one.
    pub salt: Option<&'a [u8]>,
    /// This boot.
    pub boot_id: &'a str,
    /// Now, epoch ms.
    pub now_ms: i64,
}

/// The pids a session's tree, a leftover or an AI tool's tree lists.
fn held(inputs: &Inputs) -> HashSet<u32> {
    let mut held: HashSet<u32> = HashSet::from([inputs.own_pid]);
    for session in &inputs.ours {
        held.extend(session.rows.iter().filter_map(|row| row.pid));
        held.extend(session.tree.iter().map(|live| live.pid));
    }
    for session in &inputs.theirs {
        held.extend(session.tree.iter().map(|live| live.pid));
    }
    held.extend(inputs.leftovers.iter().map(|leftover| leftover.live.pid));
    for tool in &inputs.tools {
        held.extend(tool.tree.iter().map(|live| live.pid));
    }
    held
}

/// The processes sessions are known to have run: the ledger's rows, the
/// sightings, the live sessions' own processes.
fn known(inputs: &Inputs, inner: &Inner) -> HashMap<(u32, i64), Owner> {
    let mut known = HashMap::new();
    for session in &inputs.ours {
        for row in &session.rows {
            if let (Some(pid), Some(start)) = (row.pid, row.started_at) {
                known.insert(
                    (pid, start),
                    Owner::Ours {
                        session_id: session.session_id.clone(),
                    },
                );
            }
        }
    }
    for sighting in inner.sightings.all() {
        known.insert(
            (sighting.pid, sighting.start_time),
            Owner::Theirs {
                tool: sighting.tool.clone(),
                session_id: sighting.session_id.clone(),
                app: sighting.app.clone(),
            },
        );
    }
    for session in &inputs.theirs {
        known.insert(
            (session.root_pid, session.root_start),
            Owner::Theirs {
                tool: session.tool.clone(),
                session_id: session.session_id.clone(),
                app: Some(session.app.name.clone()),
            },
        );
    }
    known
}

/// Every session a process may belong to, with its folder: AI Juggler's,
/// the ones other apps run, and the ended ones whose processes were seen.
fn places(inputs: &Inputs, inner: &Inner) -> Vec<SessionPlace> {
    let mut places: Vec<SessionPlace> = inputs
        .ours
        .iter()
        .map(|session| SessionPlace {
            key: format!("s:ours:{}", session.session_id),
            session_id: session.session_id.clone(),
            tool: session.tool.clone(),
            ours: true,
            title: session.title.clone(),
            folder: session.folder.clone(),
            project_id: session.project_id.clone(),
            alive: !session.finished && !session.marked_ended,
        })
        .collect();
    let mut live: HashSet<(String, String)> = HashSet::new();
    for session in &inputs.theirs {
        live.insert((session.tool.clone(), session.session_id.clone()));
        places.push(SessionPlace {
            key: format!("s:theirs:{}:{}", session.tool, session.session_id),
            session_id: session.session_id.clone(),
            tool: session.tool.clone(),
            ours: false,
            title: session.title.clone(),
            folder: session.folder.clone(),
            project_id: None,
            alive: true,
        });
    }
    for (tool, id) in inner.sightings.sessions() {
        if live.contains(&(tool.clone(), id.clone())) {
            continue;
        }
        let key = (tool.clone(), id.clone());
        places.push(SessionPlace {
            key: format!("s:theirs:{tool}:{id}"),
            title: inner.titles.get(&key).cloned().unwrap_or_default(),
            folder: inner.folders.get(&key).cloned(),
            session_id: id,
            tool,
            ours: false,
            project_id: None,
            alive: false,
        });
    }
    places
}

/// One tick's outsized processes and processes outside every session.
pub(super) fn find(inner: &mut Inner, tick: &Tick<'_>) -> Found {
    let Some(table) = tick.table else {
        return Found::default();
    };
    let inputs = tick.inputs;
    let outsized = outsized::find(
        &table.facts,
        &mut inner.cpu,
        tick.limits,
        inputs.own_pid,
        tick.now_ms,
    );
    let held = held(inputs);
    let known = known(inputs, inner);
    let sessions = places(inputs, inner);
    let projects: Vec<ProjectPlace> = inner.projects.clone();
    let commands: HashMap<u32, (String, String)> = tick
        .commands
        .iter()
        .filter(|(pid, (_, _, start))| {
            table
                .facts
                .get(pid)
                .is_some_and(|fact| fact.start_time == *start)
        })
        .map(|(pid, (exe, cmd, _))| (*pid, (exe.clone(), cmd.clone())))
        .collect();
    let world = World {
        facts: &table.facts,
        held: &held,
        ports: &inputs.ports,
        outsized: &outsized,
        known: &known,
        sessions: &sessions,
        projects: &projects,
        commands: &commands,
        own_pid: inputs.own_pid,
    };
    let mut strays = adopt::strays(
        &world,
        &mut inner.probes,
        &juggler_supervisor::tree::live_cwd,
        &adopt::mine,
    );
    let mut writes = Vec::new();
    for stray in &mut strays {
        stray.live.cpu_pct = inputs
            .live
            .get(&stray.live.pid)
            .and_then(|live| live.cpu_pct);
        // Its chain reaches another app's session: sighted under it.
        if let Some(Owner::Theirs {
            tool,
            session_id,
            app,
        }) = &stray.owner
        {
            let sighting = Sighting {
                pid: stray.live.pid,
                start_time: stray.live.start_time,
                boot_id: tick.boot_id.to_owned(),
                exe_name: super::roles::program_name(&stray.exe).to_owned(),
                cmd_hash: match (tick.salt, commands.get(&stray.live.pid)) {
                    (Some(key), Some((_, cmd))) => super::sightings::cmd_hash(key, cmd),
                    _ => String::new(),
                },
                tool: tool.clone(),
                session_id: session_id.clone(),
                app: app.clone(),
                session_root: false,
                parent_pid: stray.live.parent_pid,
                first_seen: tick.now_ms,
                last_seen: tick.now_ms,
            };
            if inner.sightings.adopt(sighting.clone(), tick.now_ms) {
                writes.push(sighting);
            }
        }
    }
    inner.outside = strays
        .iter()
        .map(|stray| {
            (
                (stray.live.pid, stray.live.start_time),
                adopt::OutsideIdentity::of(stray),
            )
        })
        .collect();
    Found {
        outsized,
        strays,
        writes,
    }
}
