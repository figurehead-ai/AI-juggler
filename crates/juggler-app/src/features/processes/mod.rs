//! AJ-E2401..E2406 (D-41, ADR-0019): the Processes view's one model of
//! every app, session, process and subprocess on this Mac that is in the
//! spawn ledger or seen in any session.
//!
//! - **One source of truth.** The graph is built on the existing 2 s tick
//!   from what the tick already holds ([`observe`]): the spawn ledger, the
//!   collector's table, trees and rings, the live view's sessions and the
//!   sightings. No scan loop of its own. Cleanup, a session's Processes tab
//!   and This Mac read it, so they agree.
//! - **One vocabulary** of states ([`model::ProcState`]): Working, Idle,
//!   Left behind (also while AI Juggler was closed), Picked up after
//!   restart, Finished and waiting for its parent (a zombie), Didn't stop,
//!   Won't be touched, Ended (7 days).
//! - **Live.** A change is published as [`EVENT_CHANGED`] with the new
//!   version and counts; the page reads the rows it shows again
//!   ([`query`], paged by cursor).
//! - **Every session alike.** A session in the user's own Desktop or CLI
//!   app is observed, never in the ledger; a leftover of a closed one is
//!   stopped through the identity check against its sighting ([`stop`],
//!   D-41b): by the user's click, or by Tier 1 when its Account opted in
//!   and the session closed between turns
//!   ([`crate::features::cleanup::observed`]). Its leftovers are told as
//!   every session's ([`left_told`]).

pub mod adopt;
pub mod commands;
pub mod dto;
pub mod ended;
pub mod instance;
pub mod lab_scope;
pub mod left_told;
pub mod left_why;
pub mod model;
pub mod observe;
mod order;
mod outside;
pub mod outsized;
#[cfg(test)]
mod outsized_tests;
pub mod query;
pub mod roles;
pub mod rules;
pub mod running_model;
pub mod sightings;
pub mod stop;
pub mod tick;

use crate::events::AppEvent;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use juggler_core::model::{MachineId, SessionId};
use juggler_core::storage::MarkKind;

use model::{Graph, Inputs};
use observe::OursMeta;

use crate::state::AppState;

/// Emitted when the graph changed: `{version, counts}`. The page reads the
/// rows it shows again.
pub const EVENT_CHANGED: &str = AppEvent::ProcessesChanged.name();

/// Samples kept per process for its sparkline (1 minute at 2 s).
const SPARK_SAMPLES: usize = 30;
/// Stored titles and statuses, hog facts and failed stops are read again
/// every this many ticks (10 s).
const SLOW_EVERY: u64 = 5;
/// A label from the tool's events is kept this long.
const LABEL_KEEP_MS: i64 = 3_600_000;
/// Labels kept per session.
const LABELS_PER_SESSION: usize = 40;
/// Leftovers a session left are told in one notification after this long
/// (the reconciler confirms them one by one).
const NOTIFY_AFTER_MS: i64 = 10_000;

/// What the graph remembers between ticks.
#[derive(Debug, Default)]
struct Inner {
    ticks: u64,
    machine: Option<MachineId>,
    boot_id: String,
    salt: Option<Vec<u8>>,
    sparks: HashMap<(u32, i64), VecDeque<f32>>,
    session_sparks: HashMap<String, VecDeque<f32>>,
    peaks: HashMap<(u32, i64), u64>,
    zombie_since: HashMap<(u32, i64), i64>,
    labels: HashMap<String, VecDeque<(i64, String)>>,
    sightings: sightings::Memory,
    marks: HashMap<(u32, i64), (MarkKind, Option<i64>)>,
    marks_loaded: bool,
    failed: HashMap<u32, String>,
    heavy: HashSet<u32>,
    meta: HashMap<String, OursMeta>,
    titles: HashMap<(String, String), String>,
    folders: HashMap<(String, String), std::path::PathBuf>,
    fingerprint: u64,
    /// Leftovers to tell, by notification key ([`left_told`]), with when
    /// first seen: the reconciler's helpers, and every closed session's.
    orphaned: HashMap<String, (i64, u32)>,
    /// The keys whose leftovers were told (or wait to be), kept while the
    /// session still leaves them: one notification per key.
    left_told: HashSet<String>,
    /// How each session in the user's own apps last closed, by `(tool,
    /// id)`: between turns or not, and when (memory only; unknown after a
    /// restart, which tidies nothing).
    closes: HashMap<(String, String), (bool, i64)>,
    /// 0.5.5 J25: other apps' sessions paused at a usage limit, by
    /// `(tool, id)` (their transcripts' own record, read every 10 s).
    pauses: HashMap<(String, String), crate::features::sessions::paused::PausedInfo>,
    /// 0.5.6 finding 6: each process's CPU over time (the outsized tier).
    cpu: outsized::CpuWatch,
    /// 0.5.6 finding 6: each process outside a session's folder and owner,
    /// read once.
    probes: adopt::Probes,
    /// 0.5.6 finding 6: the known projects (read every 10 s).
    projects: Vec<adopt::ProjectPlace>,
    /// 0.5.6 finding 6: the processes the graph lists outside every
    /// session, for the stop sheet's check.
    outside: HashMap<(u32, i64), adopt::OutsideIdentity>,
}

/// The Processes view's state, held by [`AppState`].
#[derive(Debug, Default)]
pub struct Processes {
    inner: Mutex<Inner>,
    graph: RwLock<Arc<Graph>>,
    version: AtomicU64,
    /// The top bar's count as last told ([`Processes::counts_moved`]).
    told: Mutex<Option<u32>>,
}

/// What changed, for the page (the [`EVENT_CHANGED`] payload).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ProcessGraphChangedInfo {
    /// The graph's version now.
    #[ts(type = "number")]
    pub version: u64,
    /// The counts now.
    pub counts: dto::ProcessCountsInfo,
}

impl Processes {
    /// Whether the top bar's count (`to_clean`) differs from the one last
    /// told this way (and remembers it). AJ-E805: the graph changes on
    /// nearly every 2 s tick while sessions work (their processes' CPU);
    /// the top bar's count follows `processes://counts`, so with the
    /// Processes page closed nothing listens to the graph's event. AJ-E812:
    /// the top bar is that event's only reader and reads `to_clean` alone;
    /// told whenever any count moved, the window ran 11–15 scripts a minute
    /// with ten sessions at work (their processes come and go) and drew
    /// nothing for them. The Processes page reads its counts on the
    /// graph's event.
    pub fn counts_moved(&self, counts: &dto::ProcessCountsInfo) -> bool {
        let Ok(mut told) = self.told.lock() else {
            return true;
        };
        if *told == Some(counts.to_clean) {
            return false;
        }
        *told = Some(counts.to_clean);
        true
    }

    /// The graph as last built (empty before the first tick).
    #[must_use]
    pub fn graph(&self) -> Arc<Graph> {
        self.graph
            .read()
            .map(|graph| Arc::clone(&graph))
            .unwrap_or_default()
    }

    /// What to clean up, and how many of those hold a port, once the graph
    /// has been built (This Mac and the top bar show the same count).
    #[must_use]
    pub fn leftovers(&self) -> Option<(u32, u32)> {
        let graph = self.graph();
        if graph.built_ms == 0 {
            return None;
        }
        let now = graph.built_ms;
        let ports = graph
            .apps
            .iter()
            .flat_map(|app| app.sessions.iter())
            .filter(|session| session.left != Some(model::LeftWhy::Paused))
            .flat_map(|session| session.processes.iter())
            .filter(|node| {
                node.state.to_clean()
                    && node.unmarked(now)
                    && !node.role.ours_internal()
                    && !node.ports.is_empty()
            })
            .count();
        // 0.5.6 finding 6: the outsized ones are counted to clean up but
        // listed on their own ([`Processes::outsized`]), not as left behind.
        Some((
            graph.counts.to_clean.saturating_sub(graph.counts.outsized),
            u32::try_from(ports).unwrap_or(u32::MAX),
        ))
    }

    /// 0.5.6 finding 6: the outsized processes, biggest first, at most
    /// `limit` of them, and how many there are in all.
    #[must_use]
    pub fn outsized(&self, limit: usize) -> (Vec<dto::OutsizedInfo>, u32) {
        let graph = self.graph();
        let now = graph.built_ms;
        let mut rows: Vec<dto::OutsizedInfo> = Vec::new();
        for app in &graph.apps {
            for session in &app.sessions {
                for node in &session.processes {
                    let Some(why) = graph.outsized.get(&node.key) else {
                        continue;
                    };
                    rows.push(dto::OutsizedInfo {
                        key: node.key.clone(),
                        pid: node.pid,
                        start_time: node.start_time,
                        name: node.name.clone(),
                        rss_bytes: node.rss_bytes,
                        cpu_pct: node.cpu_pct,
                        why: why.words(now),
                        place: outsized_place(app, session),
                        project_id: session.project_id.clone(),
                        counted: model::counts_outsized(node)
                            && node.unmarked(now)
                            && !node.role.ours_internal(),
                        stop_reason: match &node.stop {
                            model::StopPath::Never(why) => Some((*why).to_owned()),
                            _ => None,
                        },
                    });
                }
            }
        }
        rows.sort_by(|a, b| b.rss_bytes.cmp(&a.rss_bytes).then(a.pid.cmp(&b.pid)));
        let total = u32::try_from(rows.len()).unwrap_or(u32::MAX);
        rows.truncate(limit);
        (rows, total)
    }

    /// 0.5.5 J25: what was left behind, once the graph has been built:
    /// every process to clean up and those a paused session keeps (not
    /// kept or snoozed), and how many paused sessions keep theirs.
    #[must_use]
    pub fn left_behind(&self) -> Option<(u32, u32)> {
        let graph = self.graph();
        (graph.built_ms != 0).then(|| {
            (
                graph.counts.to_clean + graph.counts.paused,
                graph.counts.paused_sessions,
            )
        })
    }

    /// The graph's version (moves on with every change).
    #[must_use]
    pub fn version(&self) -> u64 {
        self.version.load(Ordering::Acquire)
    }

    /// The boot the graph's identities are of.
    #[must_use]
    pub fn boot_id(&self) -> String {
        self.inner
            .lock()
            .map(|inner| inner.boot_id.clone())
            .unwrap_or_default()
    }

    /// The sighting of one process of another app's session, when held.
    #[must_use]
    pub fn sighting(&self, pid: u32, start: i64) -> Option<juggler_core::storage::Sighting> {
        self.inner
            .lock()
            .ok()
            .and_then(|inner| inner.sightings.get(pid, start).cloned())
    }

    /// 0.5.6 finding 6: a process the graph lists outside every session,
    /// when it does (the stop sheet's identity of it).
    #[must_use]
    pub fn outside(&self, pid: u32, start: i64) -> Option<adopt::OutsideIdentity> {
        self.inner
            .lock()
            .ok()
            .and_then(|inner| inner.outside.get(&(pid, start)).cloned())
    }

    /// A conversation's title, when one was read (by `(tool, id)`).
    #[must_use]
    pub fn title_of(&self, tool: &str, id: &str) -> Option<String> {
        self.inner.lock().ok().and_then(|inner| {
            inner
                .titles
                .get(&(tool.to_owned(), id.to_owned()))
                .filter(|title| !title.trim().is_empty())
                .cloned()
        })
    }

    /// The install's command-line hash key: none before the first tick,
    /// or for a run that had no randomness to make one.
    #[must_use]
    pub fn salt(&self) -> Option<Vec<u8>> {
        self.inner.lock().ok().and_then(|inner| inner.salt.clone())
    }

    /// The user's mark on a process, as held (Keep, Remind me later).
    pub fn set_mark(&self, pid: u32, start: i64, mark: Option<(MarkKind, Option<i64>)>) {
        if let Ok(mut inner) = self.inner.lock() {
            match mark {
                Some(mark) => {
                    inner.marks.insert((pid, start), mark);
                }
                None => {
                    inner.marks.remove(&(pid, start));
                }
            }
            inner.fingerprint = 0; // shows at the next tick
        }
    }

    /// Whether the user said Keep for this process.
    #[must_use]
    pub fn is_kept(&self, pid: u32, start: i64) -> bool {
        self.inner
            .lock()
            .is_ok_and(|inner| matches!(inner.marks.get(&(pid, start)), Some((MarkKind::Keep, _))))
    }

    /// AJ-E2401: what started a process, from the tool's own events (a
    /// Claude hook's command, a Codex command item): "Bash: npm run dev".
    /// Held in memory for an hour; never stored.
    pub fn note_label(&self, session: &str, words: &str, now_ms: i64) {
        let words: String = words.trim().chars().take(120).collect();
        if words.is_empty() {
            return;
        }
        if let Ok(mut inner) = self.inner.lock() {
            let labels = inner.labels.entry(session.to_owned()).or_default();
            labels.push_back((now_ms, words));
            while labels.len() > LABELS_PER_SESSION
                || labels
                    .front()
                    .is_some_and(|(at, _)| now_ms - at > LABEL_KEEP_MS)
            {
                labels.pop_front();
            }
        }
    }

    /// A test's graph, as a tick would build it.
    #[cfg(test)]
    pub(crate) fn set_graph_for_test(&self, graph: model::Graph) {
        if let Ok(mut kept) = self.graph.write() {
            *kept = Arc::new(graph);
        }
    }

    /// The labels held for `session`, oldest first (tests).
    #[cfg(test)]
    pub(crate) fn labels_of(&self, session: &str) -> Vec<String> {
        self.inner.lock().map_or_else(
            |_| Vec::new(),
            |inner| {
                inner.labels.get(session).map_or_else(Vec::new, |labels| {
                    labels.iter().map(|(_, words)| words.clone()).collect()
                })
            },
        )
    }

    /// AJ-E2405: the reconciler found a helper of `session` left behind
    /// (`HelperOrphaned`, no longer dropped): the graph shows it at once
    /// and the user hears of it once per session (not again while the
    /// session's leftovers were told already).
    pub fn helper_orphaned(&self, session: &SessionId, pid: u32, now_ms: i64) {
        if let Ok(mut inner) = self.inner.lock() {
            let _ = pid;
            inner.fingerprint = 0;
            if inner.left_told.contains(session.as_str()) {
                return;
            }
            let entry = inner
                .orphaned
                .entry(session.as_str().to_owned())
                .or_insert((now_ms, 0));
            entry.1 = entry.1.saturating_add(1);
        }
    }

    /// A session in the user's own apps closed (the live look no longer
    /// finds it open): whether the look before saw it between turns, and
    /// when. Tier 1 tidies only what a session left that closed between
    /// turns; a close during a turn is listed only.
    pub fn closed(&self, tool: &str, id: &str, between_turns: bool, at_ms: i64) {
        const CLOSES_MAX: usize = 2048;
        if let Ok(mut inner) = self.inner.lock() {
            if inner.closes.len() >= CLOSES_MAX {
                let cutoff = at_ms - juggler_core::storage::SIGHTING_KEEP_MS;
                inner.closes.retain(|_, (_, at)| *at >= cutoff);
                if inner.closes.len() >= CLOSES_MAX {
                    inner.closes.clear();
                }
            }
            inner
                .closes
                .insert((tool.to_owned(), id.to_owned()), (between_turns, at_ms));
        }
    }

    /// How a session in the user's own apps last closed: between turns or
    /// not, and when; `None` when no close was seen this run.
    #[must_use]
    pub fn close_of(&self, tool: &str, id: &str) -> Option<(bool, i64)> {
        self.inner
            .lock()
            .ok()
            .and_then(|inner| inner.closes.get(&(tool.to_owned(), id.to_owned())).copied())
    }

    /// When the session's own process was last seen running, from its
    /// sightings held in memory; `None` when none is held.
    #[must_use]
    pub fn session_last_seen(&self, tool: &str, id: &str) -> Option<i64> {
        self.inner.lock().ok().and_then(|inner| {
            inner
                .sightings
                .all()
                .filter(|s| s.session_root && s.tool == tool && s.session_id == id)
                .map(|s| s.last_seen)
                .max()
        })
    }
}

/// 0.5.6 finding 6: where an outsized process runs, in words: its
/// session's title and app ("Fix the login · Claude"), the app's own
/// ("The app itself · Claude"), or, outside every session, the session or
/// project it is tied to and how sure that is.
fn outsized_place(app: &model::AppNode, session: &model::SessionNode) -> String {
    if let Some(likely) = query::likely_words(session) {
        return if session.title.trim().is_empty() {
            likely.to_owned()
        } else {
            format!("{} · {likely}", session.title)
        };
    }
    let title = if session.is_shared() {
        "The app itself"
    } else if session.title.trim().is_empty() {
        "A session with no title yet"
    } else {
        session.title.as_str()
    };
    format!("{title} · {}", app.name)
}

/// Keeps the last [`SPARK_SAMPLES`] of a series.
fn push_sample(series: &mut VecDeque<f32>, value: f32) {
    series.push_back(value);
    while series.len() > SPARK_SAMPLES {
        series.pop_front();
    }
}

/// The parts of the graph a change is about: states, processes and ports,
/// CPU to the whole percent and memory to 16 MB.
fn fingerprint(graph: &Graph) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for app in &graph.apps {
        app.key.hash(&mut hasher);
        for session in &app.sessions {
            session.key.hash(&mut hasher);
            session.state.hash(&mut hasher);
            session.title.hash(&mut hasher);
            // 0.5.5 J25: why it left them, and its pause (a reset found).
            session.left.hash(&mut hasher);
            session.paused.hash(&mut hasher);
            for node in &session.processes {
                node.key.hash(&mut hasher);
                node.state.hash(&mut hasher);
                node.ports.hash(&mut hasher);
                node.mark
                    .map(|(kind, until)| (kind.as_str(), until))
                    .hash(&mut hasher);
                node.cpu_pct
                    .map(|cpu| (cpu * 10.0).round().to_bits())
                    .hash(&mut hasher);
                (node.rss_bytes >> 24).hash(&mut hasher);
            }
        }
    }
    // 0.5.6 finding 6: a process turning outsized (its CPU, ten minutes
    // on) moves the count with no other change.
    graph.counts.to_clean.hash(&mut hasher);
    graph.counts.outsized.hash(&mut hasher);
    for program in &graph.others {
        program.name.hash(&mut hasher);
        program.processes.hash(&mut hasher);
        (program.rss_bytes >> 26).hash(&mut hasher);
    }
    hasher.finish().max(1)
}

/// The failed stops of the last day still worth showing: the audit's
/// outcomes that weren't a success, by pid.
fn failed_stops(state: &Arc<AppState>, now_ms: i64) -> HashMap<u32, String> {
    let since = now_ms - 24 * 3_600_000;
    let mut out = HashMap::new();
    let Ok(rows) = state.audit.history(since) else {
        return out;
    };
    // Newest first: a later success clears an earlier failure.
    let mut decided: HashSet<u32> = HashSet::new();
    for row in rows {
        if !decided.insert(row.pid) {
            continue;
        }
        if row.outcome.contains("refused") {
            out.insert(row.pid, row.outcome.clone());
        }
    }
    out
}

/// One tick of the graph (on the 2 s tick, after the collector's): reads
/// what the tick holds, notes sightings, rebuilds the graph and returns
/// what changed, if anything.
#[allow(clippy::too_many_lines)] // one pass in the tick's order; each step named
pub fn tick(state: &Arc<AppState>) -> Option<ProcessGraphChangedInfo> {
    let now = crate::commands::now_millis();
    let (ticks, machine, first) = {
        let mut inner = state.processes.inner.lock().ok()?;
        inner.ticks = inner.ticks.wrapping_add(1);
        (inner.ticks, inner.machine.clone(), inner.ticks == 1)
    };
    let machine = machine.unwrap_or_else(|| crate::commands::local_machine_id(state));
    let slow = first || ticks.is_multiple_of(SLOW_EVERY);
    let boot_id = state.ledger.boot_id().to_owned();
    // The ledger's live rows and the supervisor's roots.
    let rows = state.ledger.live_rows(&machine).unwrap_or_default();
    let roots = state.supervisor.live_roots();
    let adopted: HashSet<String> = state
        .supervisor
        .alive_adopted_sessions()
        .into_iter()
        .map(|session| session.as_str().to_owned())
        .collect();
    let mut sessions: Vec<SessionId> = roots
        .iter()
        .map(|(session, _, _)| session.clone())
        .collect();
    sessions.sort();
    sessions.dedup();
    let ledger_pids: HashSet<u32> = rows.iter().filter_map(|row| row.pid).collect();
    let model_now = state.conversations.live_model();
    // 0.5.16: the sessions at work in the background, as decided.
    let behind: HashSet<(String, String)> = state
        .conversations
        .live_entries()
        .into_iter()
        .filter(|entry| entry.still.at_work())
        .map(|entry| (entry.tool, entry.session_id))
        .collect();
    // What the stored rows, the hog rules and the audit say (every 10 s).
    let slow_reads = slow.then(|| {
        let mut ids: Vec<String> = rows.iter().map(|row| row.session_id.clone()).collect();
        ids.extend(sessions.iter().map(|session| session.as_str().to_owned()));
        ids.sort();
        ids.dedup();
        let meta = observe::ours_meta(state, &ids);
        let projects: Vec<adopt::ProjectPlace> = state
            .storage
            .lock()
            .ok()
            .and_then(|storage| storage.projects().list().ok())
            .unwrap_or_default()
            .into_iter()
            .map(|project| adopt::ProjectPlace {
                id: project.id.as_str().to_owned(),
                name: project.name,
                root: project.root,
            })
            .collect();
        let heavy: HashSet<u32> = crate::features::port::hog_facts(state, now)
            .into_iter()
            .filter(|hog| hog.pid != 0)
            .map(|hog| hog.pid)
            .collect();
        (meta, heavy, failed_stops(state, now), projects)
    });
    // Leftover pids of other apps' sessions are read from the table too.
    let leftover_pids: Vec<(u32, i64)> = state
        .processes
        .inner
        .lock()
        .map(|inner| {
            let mut pids = inner.sightings_pids();
            pids.extend(inner.outside.keys().copied());
            pids
        })
        .unwrap_or_default();
    let mut wanted: HashSet<u32> = ledger_pids.clone();
    wanted.extend(leftover_pids.iter().map(|(pid, _)| *pid));
    let view = observe::collector_view(state, &sessions, &wanted);
    // This Mac's AI tools, read on their own (before the view's lock).
    let (tools, limits) = state.machine.lock().map_or_else(
        |_| (Vec::new(), outsized::Limits::of(0, 0)),
        |watch| {
            let snapshot = watch.sampler.snapshot();
            (
                watch.tools().to_vec(),
                outsized::Limits::of(
                    snapshot.latest.map_or(0, |latest| latest.memory_total),
                    snapshot.cores,
                ),
            )
        },
    );
    let tool_trees = observe::tool_trees(&tools, &view);
    let mut ours_pids: HashSet<u32> = ledger_pids;
    for (tree, _) in view.trees.values() {
        ours_pids.extend(tree.iter().map(|live| live.pid));
    }
    let table = state.supervisor.snapshot_table();
    let alive = |pid: u32, start: i64| -> Option<model::Live> {
        let facts = table.as_ref()?.facts.get(&pid)?;
        (facts.start_time == start).then(|| {
            view.live.get(&pid).cloned().unwrap_or_else(|| model::Live {
                pid,
                start_time: facts.start_time,
                parent_pid: facts.ppid,
                name: facts.name.clone(),
                cpu_pct: None,
                rss_bytes: facts.rss_bytes,
                cpu_time_ms: facts.cpu_time_ms,
                zombie: facts.zombie,
            })
        })
    };
    // First tick: the stored sightings and marks of this boot, the key.
    let stored = first.then(|| {
        state.storage.lock().ok().map(|storage| {
            let since = now - juggler_core::storage::SIGHTING_KEEP_MS;
            (
                storage
                    .sightings()
                    .seen_since(&boot_id, since)
                    .unwrap_or_default(),
                storage.sightings().marks(&boot_id, now).unwrap_or_default(),
                sightings::salt(&storage),
            )
        })
    });
    let mut titles_wanted: HashSet<(String, String)> = model_now
        .entries
        .iter()
        .filter(|entry| {
            entry
                .app_title
                .as_deref()
                .is_none_or(|title| title.trim().is_empty())
        })
        .map(|entry| (entry.tool.clone(), entry.session_id.clone()))
        .collect();
    if let Some((meta, _, _, _)) = slow_reads.as_ref() {
        for row in &rows {
            if let Some(conversation) = meta
                .get(&row.session_id)
                .and_then(|meta| meta.conversation.clone())
            {
                titles_wanted.insert((row.provider.clone(), conversation));
            }
        }
    }
    if let Ok(inner) = state.processes.inner.lock() {
        titles_wanted.extend(inner.sightings.sessions());
    }
    let fresh_titles = slow.then(|| {
        state
            .conversations
            .titles_of(&titles_wanted)
            .into_iter()
            .map(|(key, (title, folder))| {
                let words = title.filter(|t| !t.trim().is_empty()).or_else(|| {
                    folder
                        .as_ref()
                        .and_then(|f| f.file_name().map(|n| n.to_string_lossy().into_owned()))
                });
                (key, (words.unwrap_or_default(), folder))
            })
            .collect::<HashMap<_, _>>()
    });
    // 0.5.5 J25: which of other apps' sessions (open, or ended with
    // leftovers) stopped at a usage limit, from their transcripts (every
    // 10 s; a file is read again only when it changed).
    let fresh_pauses = slow.then(|| {
        let mut wanted: HashSet<(String, String)> = model_now
            .entries
            .iter()
            .map(|entry| (entry.tool.clone(), entry.session_id.clone()))
            .collect();
        if let Ok(inner) = state.processes.inner.lock() {
            wanted.extend(inner.sightings.sessions());
        }
        state
            .conversations
            .files_of(&wanted)
            .into_iter()
            .filter_map(|((tool, id), (account, path))| {
                crate::features::sessions::paused::conversation_pause(state, &tool, &account, &path)
                    .map(|pause| ((tool, id), pause))
            })
            .collect::<HashMap<_, _>>()
    });
    let (graph, writes, extra, prune) = {
        let mut inner = state.processes.inner.lock().ok()?;
        if let Some(pauses) = fresh_pauses {
            inner.pauses = pauses;
        }
        inner.machine = Some(machine);
        inner.boot_id.clone_from(&boot_id);
        if let Some(Some((sighted, marks, salt))) = stored {
            inner.sightings.load(sighted, now);
            for mark in marks {
                inner
                    .marks
                    .insert((mark.pid, mark.start_time), (mark.kind, mark.until_ms));
            }
            inner.marks_loaded = true;
            inner.salt = salt;
        }
        if let Some((meta, heavy, failed, projects)) = slow_reads {
            inner.meta = meta;
            inner.heavy = heavy;
            inner.failed = failed;
            inner.projects = projects;
        }
        if let Some(titles) = fresh_titles {
            for (key, (title, folder)) in titles {
                if let Some(folder) = folder {
                    inner.folders.insert(key.clone(), folder);
                }
                inner.titles.insert(key, title);
            }
        }
        let (theirs, mut extra) = observe::theirs_sessions(
            &model_now,
            &ours_pids,
            &view,
            &inner.titles,
            &inner.folders,
            &behind,
        );
        let live_keys: HashSet<(String, String)> = model_now
            .entries
            .iter()
            .map(|entry| (entry.tool.clone(), entry.session_id.clone()))
            .collect();
        let salt = inner.salt.clone();
        let noted = inner.sightings.note(
            &theirs,
            &view.commands,
            &alive,
            &live_keys,
            salt.as_deref(),
            &boot_id,
            now,
        );
        // Leftovers are measured from the listing: their top processes.
        let leftover_set: HashSet<u32> = noted.leftovers.iter().map(|l| l.live.pid).collect();
        for leftover in &noted.leftovers {
            let top = leftover
                .live
                .parent_pid
                .is_none_or(|parent| !leftover_set.contains(&parent));
            if top {
                extra.push(juggler_supervisor::ObservedRoot {
                    pid: leftover.live.pid,
                    start_time: Some(leftover.live.start_time),
                });
            }
        }
        // Leftovers' CPU and children from their measured trees.
        let mut leftovers = noted.leftovers;
        for leftover in &mut leftovers {
            if let Some(row) = view
                .extra
                .values()
                .flat_map(|tree| tree.rows.iter())
                .find(|row| {
                    row.pid == leftover.live.pid && row.start_time == leftover.live.start_time
                })
            {
                leftover.live = observe::live_of(row);
            }
        }
        let ours = observe::ours_sessions(
            rows,
            &roots,
            &adopted,
            &inner.meta,
            &inner.titles,
            &view,
            &behind,
        );
        let labels: HashMap<String, Vec<(i64, String)>> = inner
            .labels
            .iter()
            .map(|(session, labels)| (session.clone(), labels.iter().cloned().collect()))
            .collect();
        let mut live = view.live.clone();
        for leftover in &leftovers {
            live.entry(leftover.live.pid)
                .or_insert_with(|| leftover.live.clone());
        }
        let commands: HashMap<u32, (String, String)> = view
            .commands
            .iter()
            .map(|(pid, (exe, cmd, _))| (*pid, (exe.clone(), cmd.clone())))
            .collect();
        let mut inputs = Inputs {
            now_ms: now,
            live,
            ours,
            theirs,
            leftovers,
            ports: view.ports.clone(),
            commands,
            marks: inner.marks.clone(),
            labels,
            failed_stops: inner.failed.clone(),
            heavy: inner.heavy.clone(),
            sparks: HashMap::new(),
            peaks: inner.peaks.clone(),
            zombie_since: inner.zombie_since.clone(),
            own_pid: std::process::id(),
            titles: inner.titles.clone(),
            folders: inner.folders.clone(),
            others: view.others.clone(),
            subagents: HashMap::new(),
            tools: tool_trees,
            ends: HashMap::new(),
            outsized: HashMap::new(),
            strays: Vec::new(),
        };
        inputs.ends = session_ends(&inner.meta, &inner.pauses);
        // AJ-E1520 (0.3): what each session's subagents ran, for "started
        // by subagent" (only sessions whose readers are kept: no read).
        let mut subagents = HashMap::new();
        for session in &inputs.ours {
            let conversation = inner
                .meta
                .get(&session.session_id)
                .and_then(|meta| meta.conversation.as_deref());
            if let (Some(account), Some(conversation)) =
                (session.account_id.as_deref(), conversation)
            {
                let commands = state.subagents.commands_of(account, conversation);
                if !commands.is_empty() {
                    subagents.insert(session.session_id.clone(), commands);
                }
            }
        }
        for session in &inputs.theirs {
            if let Some(account) = session.account_id.as_deref() {
                let commands = state.subagents.commands_of(account, &session.session_id);
                if !commands.is_empty() {
                    subagents.insert(session.session_id.clone(), commands);
                }
            }
        }
        inputs.subagents = subagents;
        // 0.5.6 finding 6: the outsized processes and the ones outside
        // every session's tree (picked up again after a restart too).
        let found = outside::find(
            &mut inner,
            &outside::Tick {
                table: table.as_deref(),
                inputs: &inputs,
                commands: &view.commands,
                limits,
                salt: salt.as_deref(),
                boot_id: &boot_id,
                now_ms: now,
            },
        );
        inputs.outsized = found.outsized;
        inputs.strays = found.strays;
        let mut writes = noted.writes;
        writes.extend(found.writes);
        // Each process's CPU now joins its sparkline before the build.
        let mut seen: HashSet<(u32, i64)> = HashSet::new();
        let mut note = |pid: u32, start: i64, cpu: Option<f64>, rss: u64, zombie: bool| {
            seen.insert((pid, start));
            push_sample(
                inner.sparks.entry((pid, start)).or_default(),
                model::f32_of(cpu.unwrap_or(0.0)),
            );
            let peak = inner.peaks.entry((pid, start)).or_insert(0);
            *peak = (*peak).max(rss);
            if zombie {
                inner.zombie_since.entry((pid, start)).or_insert(now);
            }
        };
        for session in &inputs.ours {
            for live in &session.tree {
                note(
                    live.pid,
                    live.start_time,
                    live.cpu_pct,
                    live.rss_bytes,
                    live.zombie,
                );
            }
            for row in &session.rows {
                if let Some(pid) = row.pid
                    && let Some(live) = inputs.live.get(&pid)
                    && !session.tree.iter().any(|l| l.pid == pid)
                {
                    note(
                        pid,
                        live.start_time,
                        live.cpu_pct,
                        live.rss_bytes,
                        live.zombie,
                    );
                }
            }
        }
        for session in &inputs.theirs {
            for live in &session.tree {
                note(
                    live.pid,
                    live.start_time,
                    live.cpu_pct,
                    live.rss_bytes,
                    live.zombie,
                );
            }
        }
        for live in inputs.strays.iter().map(|stray| &stray.live) {
            note(
                live.pid,
                live.start_time,
                live.cpu_pct,
                live.rss_bytes,
                live.zombie,
            );
        }
        for leftover in &inputs.leftovers {
            let live = &leftover.live;
            note(
                live.pid,
                live.start_time,
                live.cpu_pct,
                live.rss_bytes,
                live.zombie,
            );
        }
        inner.sparks.retain(|identity, _| seen.contains(identity));
        inner.peaks.retain(|identity, _| seen.contains(identity));
        inner
            .zombie_since
            .retain(|identity, _| seen.contains(identity));
        inputs.sparks = inner
            .sparks
            .iter()
            .map(|(identity, series)| (*identity, series.iter().copied().collect()))
            .collect();
        inputs.peaks.clone_from(&inner.peaks);
        inputs.zombie_since.clone_from(&inner.zombie_since);
        let mut graph = model::build(&inputs);
        // R11: a lab's AI Juggler lists only the lab's own processes.
        if let Some(home) = lab_scope::home() {
            let pids: Vec<u32> = graph
                .apps
                .iter()
                .flat_map(|app| {
                    app.sessions
                        .iter()
                        .flat_map(|session| session.processes.iter().map(|node| node.pid))
                        .chain(app.pid)
                })
                .collect();
            let lab = lab_scope::keep(home, pids);
            graph = model::scoped(graph, &|pid| lab.get(&pid).copied().unwrap_or(false));
        }
        // A session's sparkline: its tree's ring, else the graph's own.
        let mut keep_sessions: HashSet<String> = HashSet::new();
        for app in &mut graph.apps {
            for session in &mut app.sessions {
                keep_sessions.insert(session.key.clone());
                let series = inner.session_sparks.entry(session.key.clone()).or_default();
                push_sample(series, model::f32_of(session.rollup.cpu_pct));
                if session.spark.is_empty() {
                    session.spark = series.iter().copied().collect();
                }
            }
        }
        inner
            .session_sparks
            .retain(|key, _| keep_sessions.contains(key));
        let prune = now - inner.sightings.pruned_ms >= sightings::PRUNE_EVERY_MS;
        if prune {
            inner.sightings.pruned_ms = now;
        }
        (graph, writes, extra, prune)
    };
    if (!writes.is_empty() || prune)
        && let Ok(storage) = state.storage.lock()
    {
        let repo = storage.sightings();
        let _ = repo.record(&writes);
        if prune {
            let _ = repo.prune(now - juggler_core::storage::SIGHTING_KEEP_MS, now);
        }
    }
    if let Ok(mut collector) = state.resources.lock() {
        collector.set_observed_extra(extra);
    }
    // Leftovers told once per session, of every session alike.
    left_told::tell(state, &graph, now);
    let print = fingerprint(&graph);
    let counts = dto::ProcessCountsInfo::of(&graph.counts);
    let changed = {
        let mut inner = state.processes.inner.lock().ok()?;
        let changed = inner.fingerprint != print;
        inner.fingerprint = print;
        changed
    };
    if let Ok(mut slot) = state.processes.graph.write() {
        *slot = Arc::new(graph);
    }
    if !changed {
        return None;
    }
    let version = state.processes.version.fetch_add(1, Ordering::AcqRel) + 1;
    Some(ProcessGraphChangedInfo { version, counts })
}

/// What follows a graph change on its own tick (SK48-14): when the top
/// bar's count moved, Needs you (the rail, the bell, Home) is worked out
/// again from this graph at once, so a stopped leftover leaves every count
/// together. `true` when the top bar's count moved (its event is due).
pub fn after_change(state: &Arc<AppState>, change: &ProcessGraphChangedInfo) -> bool {
    let moved = state.processes.counts_moved(&change.counts);
    if moved {
        crate::features::notifications::needs::refresh(state);
    }
    moved
}

/// AJ-E2405/E2407: the reconciler found `pid` of `session` left behind
/// (`HelperOrphaned`): counted for usage statistics (its category only,
/// when the user shares them), shown at once, told once per session.
pub fn helper_orphaned(state: &Arc<AppState>, session: &SessionId, pid: u32) {
    use juggler_supervisor::tree::LedgerStore as _;
    let row = state
        .ledger
        .session_rows(session)
        .ok()
        .and_then(|rows| rows.into_iter().find(|row| row.pid == Some(pid)));
    let (exe, cmdline) = row.map_or((String::new(), String::new()), |row| {
        (row.exe_path, row.cmdline_trunc)
    });
    crate::usage_stats::count(
        "leftover.detected",
        &[(
            "category",
            crate::usage_stats::leftover_category(&exe, &cmdline),
        )],
    );
    state
        .processes
        .helper_orphaned(session, pid, crate::commands::now_millis());
}

/// 0.5.5 J25: how each session stopped, by its node's key: AI Juggler's
/// own from their stored marks and endings, other apps' from their
/// transcripts' limit stops.
fn session_ends(
    meta: &HashMap<String, OursMeta>,
    pauses: &HashMap<(String, String), crate::features::sessions::paused::PausedInfo>,
) -> HashMap<String, model::SessionEnd> {
    let ours = meta
        .iter()
        .filter(|(_, meta)| meta.paused.is_some() || meta.how.is_some())
        .map(|(id, meta)| {
            (
                format!("s:ours:{id}"),
                model::SessionEnd {
                    paused: meta.paused.clone(),
                    how: meta.how,
                },
            )
        });
    let theirs = pauses.iter().map(|((tool, id), pause)| {
        (
            format!("s:theirs:{tool}:{id}"),
            model::SessionEnd {
                paused: Some(pause.clone()),
                how: None,
            },
        )
    });
    ours.chain(theirs).collect()
}

impl Inner {
    /// The identities of the held sightings whose process may still run.
    fn sightings_pids(&self) -> Vec<(u32, i64)> {
        self.sightings.identities()
    }
}
