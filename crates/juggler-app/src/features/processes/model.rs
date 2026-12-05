//! AJ-E2401: the process graph, built purely from what the 2 s tick
//! already holds (the ledger's rows, the collector's table and trees, the
//! live sessions, the sightings): app → session → process → subprocess,
//! each process in one vocabulary of states, with its facts and each
//! session's and app's totals. No OS call and no storage read happen here;
//! [`super::observe`] gathers the inputs.

use std::collections::{BTreeSet, HashMap, HashSet};

use juggler_core::storage::{LedgerRow, MarkKind, Sighting};

use super::adopt::{Likely, Stray};
pub use super::left_why::{LeftWhy, SessionEnd, left_why};
use super::order::tree_order;
pub use super::outsized::Outsized;
use super::roles::{Role, role_of, short_name};

/// A process's state, in the one vocabulary every surface uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ProcState {
    /// It didn't stop when asked (a failed stop, or a session marked
    /// ended whose own process still runs).
    DidntStop,
    /// Left behind: still running after its session closed.
    LeftBehind,
    /// Left behind while AI Juggler was closed.
    LeftBehindClosed,
    /// Finished, waiting for its parent to collect it (a zombie).
    Zombie,
    /// AI Juggler can't confirm it is the process it started: never touched.
    WontTouch,
    /// Running, picked up again after AI Juggler restarted.
    PickedUp,
    /// Running and busy.
    Working,
    /// Running and quiet.
    Idle,
    /// Ended (kept 7 days).
    Ended,
}

impl ProcState {
    /// The stable word the UI reads.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::DidntStop => "didnt_stop",
            Self::LeftBehind => "left_behind",
            Self::LeftBehindClosed => "left_behind_closed",
            Self::Zombie => "zombie",
            Self::WontTouch => "wont_touch",
            Self::PickedUp => "picked_up",
            Self::Working => "working",
            Self::Idle => "idle",
            Self::Ended => "ended",
        }
    }

    /// The state from its word.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        [
            Self::DidntStop,
            Self::LeftBehind,
            Self::LeftBehindClosed,
            Self::Zombie,
            Self::WontTouch,
            Self::PickedUp,
            Self::Working,
            Self::Idle,
            Self::Ended,
        ]
        .into_iter()
        .find(|state| state.word() == word)
    }

    /// Something to clean up: left behind, or didn't stop (what the top
    /// bar counts).
    #[must_use]
    pub const fn to_clean(self) -> bool {
        matches!(
            self,
            Self::DidntStop | Self::LeftBehind | Self::LeftBehindClosed
        )
    }

    /// Alive (everything but Ended).
    #[must_use]
    pub const fn alive(self) -> bool {
        !matches!(self, Self::Ended)
    }
}

/// Whose a session or process is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Origin {
    /// Started by AI Juggler (a ledger root and its children).
    Ours,
    /// In a session another app runs (read-only, D-41).
    Theirs,
}

/// How a process may be stopped, if at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StopPath {
    /// The ledger's verified stop (the kill sheet).
    Ours,
    /// D-41b: the user's verified stop of another app's leftover.
    Observed,
    /// Not offered, and why (in words).
    Never(&'static str),
}

/// Why a process isn't offered for stopping, in words.
pub mod never {
    /// A zombie.
    pub const ZOMBIE: &str = "Only its parent can clear it";
    /// The ledger can't confirm it.
    pub const UNVERIFIED: &str = "AI Juggler can't confirm it's the process it started";
    /// AI Juggler's own.
    pub const OWN: &str = "Part of AI Juggler";
    /// Another app's session still runs.
    pub const SESSION_RUNS: &str = "Its session is still running in its app";
    /// An AI app's own process (not a session's): quit in the app.
    pub const APP_ITSELF: &str = "Part of the app itself: quit the app to stop it";
    /// A session's own process in another app.
    pub const THEIR_TOOL: &str = "The session itself: stop it in its app";
    /// A live session's own process AI Juggler started: stopping a session
    /// is its page's Stop, with its own rules (0.1.5 took it out of Cleanup).
    pub const OUR_SESSION: &str = "The session itself: stop it from its page";
    /// Ended.
    pub const ENDED: &str = "It has ended";
    /// 0.5.6 finding 6: another user's process (or one whose owner can't be
    /// told).
    pub const NOT_MINE: &str = "Another user's process: AI Juggler won't touch it";
    /// 0.5.6 finding 6: a program of macOS itself.
    pub const SYSTEM: &str = "Part of macOS: AI Juggler won't stop it";
}

/// One process's live facts, from the collector's table or a tree's row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Live {
    /// Its pid.
    pub pid: u32,
    /// Its kernel start time, epoch seconds.
    pub start_time: i64,
    /// Its parent, when known.
    pub parent_pid: Option<u32>,
    /// Its name.
    pub name: String,
    /// CPU now, percent of one core, when measured.
    pub cpu_pct: Option<f64>,
    /// Memory now, bytes.
    pub rss_bytes: u64,
    /// CPU time used, ms.
    pub cpu_time_ms: u64,
    /// A zombie.
    pub zombie: bool,
}

/// A session AI Juggler started, as the tick holds it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OursInput {
    /// The supervisor's session id.
    pub session_id: String,
    /// Its tool (adapter id).
    pub tool: String,
    /// Its account.
    pub account_id: Option<String>,
    /// Its project.
    pub project_id: Option<String>,
    /// Its title, as best known (the conversation's, else its folder).
    pub title: String,
    /// Its folder, when known.
    pub folder: Option<std::path::PathBuf>,
    /// Its own process has ended (the supervisor saw it exit).
    pub finished: bool,
    /// Picked up again after AI Juggler restarted.
    pub adopted: bool,
    /// The session's stored status says it ended (stopped, finished, …).
    pub marked_ended: bool,
    /// Busy now (a turn running), when the session says.
    pub busy: Option<bool>,
    /// The tree's CPU samples, oldest first (the session's ring).
    pub ring: Vec<f32>,
    /// Its rows in the ledger that are alive (running, left behind,
    /// unverifiable).
    pub rows: Vec<LedgerRow>,
    /// Its live tree from the collector (processes the ledger may not
    /// hold yet).
    pub tree: Vec<Live>,
}

/// The app a session runs in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppRef {
    /// The registry's id for it, when known.
    pub app_id: Option<String>,
    /// Its name.
    pub name: String,
    /// Its main process.
    pub pid: Option<u32>,
    /// `desktop`, `terminal` or `editor`, when known (its icon's kind).
    pub kind: Option<String>,
}

/// A session another app runs, as the live view and the collector hold it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TheirsInput {
    /// Its tool (adapter id).
    pub tool: String,
    /// The tool's id for it.
    pub session_id: String,
    /// The user's account it runs on, when known.
    pub account_id: Option<String>,
    /// Its title, as best known.
    pub title: String,
    /// Its folder, when known.
    pub folder: Option<std::path::PathBuf>,
    /// Where it runs.
    pub app: AppRef,
    /// Its own process.
    pub root_pid: u32,
    /// That process's start time.
    pub root_start: i64,
    /// Busy now, when its files say.
    pub busy: Option<bool>,
    /// The tree's CPU samples, oldest first.
    pub ring: Vec<f32>,
    /// Its processes (root first), measured.
    pub tree: Vec<Live>,
}

/// An AI tool AI Juggler didn't start, as This Mac finds it (the Claude
/// app, `claude` in a terminal): its whole measured tree. The processes
/// no listed session holds are listed under its app as the app itself, so
/// Everything running covers what This Mac counts (D1 on rc29: the Claude
/// app at 15 GB on This Mac, "No sessions are running processes" here).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolTreeInput {
    /// Its tool (adapter id).
    pub tool: String,
    /// Its app (a terminal tool: its words as the app's name).
    pub app: AppRef,
    /// A desktop app's tree (else a tool in a terminal).
    pub desktop: bool,
    /// The tree's root.
    pub root_pid: u32,
    /// The tree's CPU samples, oldest first.
    pub ring: Vec<f32>,
    /// Its processes (root first), measured.
    pub tree: Vec<Live>,
}

/// A process of another app's session that outlived the session.
#[derive(Clone, Debug, PartialEq)]
pub struct LeftoverInput {
    /// What was seen of it.
    pub sighting: Sighting,
    /// How it is now.
    pub live: Live,
}

/// One program on the rest of this Mac (no AI session's, not AI
/// Juggler's): its name, how many run, their memory. Nothing else is kept
/// (no pid, command line or owner), and nothing offers to stop it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OtherProgram {
    /// The program's name.
    pub name: String,
    /// How many of its processes run.
    pub processes: u32,
    /// Their memory, bytes.
    pub rss_bytes: u64,
}

/// Everything the graph is built from.
#[derive(Clone, Debug, Default)]
pub struct Inputs {
    /// Now, epoch ms.
    pub now_ms: i64,
    /// Every process's live facts (the collector's table), by pid.
    pub live: HashMap<u32, Live>,
    /// The sessions AI Juggler started.
    pub ours: Vec<OursInput>,
    /// The sessions other apps run.
    pub theirs: Vec<TheirsInput>,
    /// Other apps' sessions' leftovers.
    pub leftovers: Vec<LeftoverInput>,
    /// Listening ports, by pid.
    pub ports: HashMap<u32, Vec<u16>>,
    /// Program and command line by pid (role words only; never kept).
    pub commands: HashMap<u32, (String, String)>,
    /// The user's marks, by `(pid, start)`.
    pub marks: HashMap<(u32, i64), (MarkKind, Option<i64>)>,
    /// What started a process, from the tool's own events, by session:
    /// `(when, words)` newest last ("Bash: npm run dev").
    pub labels: HashMap<String, Vec<(i64, String)>>,
    /// AJ-E1520 (0.3): the commands each session's subagents ran, by
    /// session (the subagents feature's, as its readers last listed
    /// them).
    pub subagents: HashMap<String, std::sync::Arc<Vec<crate::features::subagents::AgentCommand>>>,
    /// Pids whose last stop failed, with the outcome.
    pub failed_stops: HashMap<u32, String>,
    /// Heavy pids (the hog rules).
    pub heavy: HashSet<u32>,
    /// Each process's recent CPU, oldest first, by `(pid, start)`.
    pub sparks: HashMap<(u32, i64), Vec<f32>>,
    /// Each process's peak memory seen, by `(pid, start)`.
    pub peaks: HashMap<(u32, i64), u64>,
    /// When each zombie was first seen, by `(pid, start)`.
    pub zombie_since: HashMap<(u32, i64), i64>,
    /// AI Juggler's own pid (never shown).
    pub own_pid: u32,
    /// Other apps' sessions' titles, by `(tool, session id)`, for the
    /// ones that ended (their leftovers' sessions).
    pub titles: HashMap<(String, String), String>,
    /// Other apps' sessions' folders, by `(tool, session id)`.
    pub folders: HashMap<(String, String), std::path::PathBuf>,
    /// The rest of this Mac, by program (names and memory only).
    pub others: Vec<OtherProgram>,
    /// The AI tools AI Juggler didn't start, whole trees (This Mac's).
    pub tools: Vec<ToolTreeInput>,
    /// 0.5.5 J25: how each session stopped, by its node's key
    /// (`s:ours:<id>`, `s:theirs:<tool>:<id>`), when known.
    pub ends: HashMap<String, SessionEnd>,
    /// 0.5.6 finding 6: the outsized processes, by `(pid, start)`.
    pub outsized: HashMap<(u32, i64), Outsized>,
    /// 0.5.6 finding 6: the processes no session's tree holds that are
    /// listed anyway (outsized ones, port holders picked up again).
    pub strays: Vec<Stray>,
}

/// One process in the graph.
#[derive(Clone, Debug, PartialEq)]
pub struct ProcNode {
    /// `p:<pid>:<start>`.
    pub key: String,
    /// Its pid.
    pub pid: u32,
    /// Its start time, epoch seconds.
    pub start_time: i64,
    /// Its parent pid.
    pub parent_pid: Option<u32>,
    /// Indent under its session (0: directly under it).
    pub depth: u8,
    /// Its short name (`node (vite)`).
    pub name: String,
    /// Its role.
    pub role: Role,
    /// What started it, from the tool's own events, when known.
    pub label: Option<String>,
    /// AJ-E1520 (0.3): the subagent that probably started it (its id and
    /// task), matched from the commands it ran.
    pub subagent: Option<(String, String)>,
    /// Its state.
    pub state: ProcState,
    /// CPU now, percent of one core.
    pub cpu_pct: Option<f64>,
    /// Recent CPU, oldest first.
    pub spark: Vec<f32>,
    /// Memory now, bytes.
    pub rss_bytes: u64,
    /// The most memory seen, bytes.
    pub peak_rss: u64,
    /// Listening ports.
    pub ports: Vec<u16>,
    /// Age, ms.
    pub age_ms: i64,
    /// CPU time used, ms.
    pub cpu_time_ms: u64,
    /// Whose.
    pub origin: Origin,
    /// For a zombie: its parent's pid and name (only it can clear it).
    pub waits_for: Option<(u32, String)>,
    /// How it may be stopped.
    pub stop: StopPath,
    /// The user's mark: Keep, or Remind me later until a time.
    pub mark: Option<(MarkKind, Option<i64>)>,
    /// Heavy (the hog rules).
    pub heavy: bool,
    /// Why its last stop failed, when it did.
    pub failed: Option<String>,
    /// It needs the user (set when the graph is built).
    pub attention: bool,
}

impl ProcNode {
    /// Neither kept nor waiting on a reminder.
    #[must_use]
    pub fn unmarked(&self, now_ms: i64) -> bool {
        match self.mark {
            Some((MarkKind::Keep, _)) => false,
            Some((MarkKind::Snooze, until)) => until.is_some_and(|until| until <= now_ms),
            None => true,
        }
    }

    /// Needs the user: something to clean up, a lingering zombie, or heavy
    /// (not when marked Keep, or while a reminder is pending).
    #[must_use]
    pub fn needs_attention(&self, now_ms: i64, zombie_since: Option<i64>) -> bool {
        if self.role.ours_internal() || !self.unmarked(now_ms) {
            return false;
        }
        self.state.to_clean()
            || self.heavy
            || (self.state == ProcState::Zombie
                && zombie_since.is_some_and(|since| now_ms - since >= ZOMBIE_LINGER_MS))
    }
}

/// 0.5.6 finding 6: an outsized process counts as something to clean up
/// unless AI Juggler can't act on it at all (macOS's own, another user's).
#[must_use]
pub fn counts_outsized(node: &ProcNode) -> bool {
    !matches!(node.stop, StopPath::Never(never::SYSTEM | never::NOT_MINE))
}

/// A zombie needs the user once it has waited this long.
pub const ZOMBIE_LINGER_MS: i64 = 60_000;

/// A process counts as busy at or above this much CPU, percent of a core.
pub const BUSY_CPU_PCT: f64 = 2.0;

/// Totals over a session's or an app's processes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rollup {
    /// Processes (AI Juggler's own hidden ones excluded).
    pub processes: u32,
    /// Memory, bytes.
    pub rss_bytes: u64,
    /// CPU, percent of one core.
    pub cpu_pct: f64,
    /// Listening ports, each once.
    pub ports: BTreeSet<u16>,
    /// Processes that need the user.
    pub attention: u32,
    /// Processes to clean up (a paused session's included: its own
    /// Clean up stays offered).
    pub to_clean: u32,
    /// 0.5.5 J25: of those, the ones a session paused at its usage limit
    /// left (kept for its work: never counted as to clean up above it).
    pub paused: u32,
    /// 0.5.6 finding 6: of those, the ones counted only for being outsized
    /// (not left behind or failed to stop).
    pub outsized: u32,
    /// The most urgent state among them.
    pub worst: Option<ProcState>,
}

impl Rollup {
    fn add(&mut self, node: &ProcNode, attention: bool, now_ms: i64, paused: bool, outsized: bool) {
        if node.role.ours_internal() {
            return;
        }
        self.processes += 1;
        self.rss_bytes = self.rss_bytes.saturating_add(node.rss_bytes);
        self.cpu_pct += node.cpu_pct.unwrap_or(0.0);
        self.ports.extend(node.ports.iter().copied());
        if attention {
            self.attention += 1;
        }
        // 0.5.6 finding 6: an outsized one is to clean up whoever started
        // it (never one AI Juggler can't act on: macOS's, another user's),
        // and a paused session doesn't keep it.
        let outsized = outsized && counts_outsized(node);
        if (node.state.to_clean() || outsized) && node.unmarked(now_ms) {
            self.to_clean += 1;
            self.paused += u32::from(paused && !outsized);
            self.outsized += u32::from(!node.state.to_clean());
        }
        self.worst = Some(self.worst.map_or(node.state, |worst| worst.min(node.state)));
    }

    fn merge(&mut self, other: &Self) {
        self.processes += other.processes;
        self.rss_bytes = self.rss_bytes.saturating_add(other.rss_bytes);
        self.cpu_pct += other.cpu_pct;
        self.ports.extend(other.ports.iter().copied());
        self.attention += other.attention;
        self.to_clean += other.to_clean;
        self.paused += other.paused;
        self.outsized += other.outsized;
        self.worst = match (self.worst, other.worst) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
    }
}

/// A session in the graph.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionNode {
    /// `s:<origin>:<id>`.
    pub key: String,
    /// Whose.
    pub origin: Origin,
    /// The session's id (the supervisor's, or the tool's for theirs).
    pub session_id: String,
    /// Its tool.
    pub tool: String,
    /// Its account.
    pub account_id: Option<String>,
    /// Its project.
    pub project_id: Option<String>,
    /// Its title.
    pub title: String,
    /// Its folder, when known (Reveal folder opens it).
    pub folder: Option<std::path::PathBuf>,
    /// Its own process still runs.
    pub alive: bool,
    /// `working`, `idle` or `ended`.
    pub state: &'static str,
    /// Its processes in tree order.
    pub processes: Vec<ProcNode>,
    /// Its totals.
    pub rollup: Rollup,
    /// The tree's recent CPU, oldest first.
    pub spark: Vec<f32>,
    /// Its own process's pid, while it runs.
    pub root_pid: Option<u32>,
    /// Busy now (a turn running), when the session's files say.
    pub busy: Option<bool>,
    /// Not a session: the processes this many of the app's sessions share
    /// (a desktop app's own tree, which each of its sessions sits in),
    /// listed once under the app (the 0.2 walk, F5). 0 for a session.
    pub shared_by: u32,
    /// For the shared processes: the sessions that share them (their
    /// ids), so each one's Processes tab shows them too.
    pub sharers: Vec<String>,
    /// Not a session: the app's own processes (shared by its sessions, or
    /// an AI app's tree no listed session holds, D1 on rc29).
    pub app_itself: bool,
    /// 0.5.5 J25: paused at a usage limit (its processes alive or left
    /// behind): said "Paused: out of usage", never "Ended".
    pub paused: Option<crate::features::sessions::paused::PausedInfo>,
    /// 0.5.5 J25: why what it left behind is still running, when it left
    /// any.
    pub left: Option<LeftWhy>,
    /// 0.5.6 finding 6: not a session's tree: processes outside every
    /// session, grouped by the session (or project) they are tied to, and
    /// how sure that is.
    pub likely: Option<Likely>,
}

impl SessionNode {
    /// The app's own processes, not a session.
    #[must_use]
    pub const fn is_shared(&self) -> bool {
        self.shared_by > 0 || self.app_itself
    }
}

/// An app in the graph.
#[derive(Clone, Debug, PartialEq)]
pub struct AppNode {
    /// `a:<id or name>`.
    pub key: String,
    /// The registry's id, when known.
    pub app_id: Option<String>,
    /// Its name.
    pub name: String,
    /// Its main process, when known.
    pub pid: Option<u32>,
    /// AI Juggler itself (its sessions are ours).
    pub ours: bool,
    /// `own`, `desktop`, `terminal` or `editor`, when known.
    pub kind: Option<String>,
    /// Its sessions.
    pub sessions: Vec<SessionNode>,
    /// Its totals.
    pub rollup: Rollup,
}

/// Counts over the whole graph.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Processes shown (AI Juggler's own hidden ones excluded).
    pub processes: u32,
    /// Sessions.
    pub sessions: u32,
    /// Processes needing the user.
    pub attention: u32,
    /// Processes to clean up (the top bar's count): a paused session's
    /// left out (0.5.5 J25: kept for its work).
    pub to_clean: u32,
    /// 0.5.5 J25: processes left behind by sessions paused at a usage
    /// limit (not kept or snoozed).
    pub paused: u32,
    /// 0.5.5 J25: the sessions paused at a usage limit that left them.
    pub paused_sessions: u32,
    /// 0.5.6 finding 6: of `to_clean`, the ones counted only for being
    /// outsized (This Mac lists them on their own, not as left behind).
    pub outsized: u32,
    /// Left behind (ours and theirs).
    pub left_behind: u32,
    /// Zombies.
    pub zombies: u32,
    /// Didn't stop.
    pub didnt_stop: u32,
    /// Won't be touched.
    pub wont_touch: u32,
}

/// The whole graph.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graph {
    /// Apps, AI Juggler first, then by name.
    pub apps: Vec<AppNode>,
    /// The rest of this Mac, by program, most memory first (shown only
    /// when asked for).
    pub others: Vec<OtherProgram>,
    /// Counts.
    pub counts: Counts,
    /// Built at, epoch ms.
    pub built_ms: i64,
    /// 0.5.6 finding 6: why each outsized process is, by its node's key.
    pub outsized: HashMap<String, Outsized>,
}

/// A CPU figure as a sparkline sample (percent of a core: far inside
/// `f32`'s range; the precision lost is far below a pixel).
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub fn f32_of(value: f64) -> f32 {
    value.clamp(0.0, 1.0e6) as f32
}

/// The name AI Juggler's own app goes by.
pub const OUR_APP: &str = "AI Juggler";

fn key_of(pid: u32, start: i64) -> String {
    format!("p:{pid}:{start}")
}

/// The words of the newest label whose command this process runs.
use crate::features::subagents::attribute::started_by;

fn label_for(
    labels: Option<&Vec<(i64, String)>>,
    cmdline: &str,
    started_ms: i64,
) -> Option<String> {
    let labels = labels?;
    let line = cmdline.trim();
    if line.is_empty() {
        return None;
    }
    labels
        .iter()
        .rev()
        .filter(|(at, _)| *at <= started_ms + 2_000)
        .find(|(_, words)| {
            words
                .split_once(": ")
                .map(|(_, command)| command.trim())
                .is_some_and(|command| {
                    let head: String = command.chars().take(60).collect();
                    !head.is_empty() && line.contains(head.as_str())
                })
        })
        .map(|(_, words)| format!("Started by {words}"))
}

struct Ctx<'a> {
    inputs: &'a Inputs,
}

impl Ctx<'_> {
    fn spark(&self, pid: u32, start: i64) -> Vec<f32> {
        self.inputs
            .sparks
            .get(&(pid, start))
            .cloned()
            .unwrap_or_default()
    }

    fn peak(&self, pid: u32, start: i64, now: u64) -> u64 {
        self.inputs
            .peaks
            .get(&(pid, start))
            .copied()
            .unwrap_or(0)
            .max(now)
    }

    fn ports(&self, pid: u32) -> Vec<u16> {
        let mut ports = self.inputs.ports.get(&pid).cloned().unwrap_or_default();
        ports.sort_unstable();
        ports.dedup();
        ports
    }

    /// A zombie's parent, named from the table or its own tree.
    fn waits_for(&self, live: &Live, tree: &[Live]) -> Option<(u32, String)> {
        if !live.zombie {
            return None;
        }
        let parent = live.parent_pid?;
        let name = self
            .inputs
            .live
            .get(&parent)
            .or_else(|| tree.iter().find(|p| p.pid == parent))
            .map_or_else(
                || format!("process {parent}"),
                |p| short_name(&p.name, None),
            );
        Some((parent, name))
    }

    /// Heavy (the hog rules), or outsized: the higher tier.
    fn heavy(&self, pid: u32, start: i64) -> bool {
        self.inputs.heavy.contains(&pid) || self.inputs.outsized.contains_key(&(pid, start))
    }

    fn age(&self, start: i64) -> i64 {
        if start <= 0 {
            return 0;
        }
        (self.inputs.now_ms - start.saturating_mul(1000)).max(0)
    }
}

/// Live state from CPU alone.
fn busy_or_quiet(cpu: Option<f64>) -> ProcState {
    if cpu.is_some_and(|cpu| cpu >= BUSY_CPU_PCT) {
        ProcState::Working
    } else {
        ProcState::Idle
    }
}

#[allow(clippy::too_many_lines)] // one session's rows, the ledger's then the tree's
fn ours_session(ctx: &Ctx<'_>, session: &OursInput) -> SessionNode {
    let inputs = ctx.inputs;
    let labels = inputs.labels.get(&session.session_id);
    let subagents = inputs.subagents.get(&session.session_id);
    let root_row = session
        .rows
        .iter()
        .find(|row| row.role == juggler_core::storage::ROLE_ROOT);
    let root_pid = root_row.and_then(|row| row.pid);
    let mut nodes: Vec<ProcNode> = Vec::new();
    let mut listed: HashSet<u32> = HashSet::new();
    // One process, one row. Should the ledger hold two rows for one pid
    // (a database from before the upsert kept them apart), the one that
    // says more wins: left behind or unverifiable over running.
    let mut rows: Vec<&LedgerRow> = session.rows.iter().collect();
    rows.sort_by_key(|row| u8::from(row.state == juggler_core::storage::STATE_RUNNING));
    for row in rows {
        let Some(pid) = row.pid else { continue };
        if pid == inputs.own_pid || pid == 0 || listed.contains(&pid) {
            continue;
        }
        let start = row.started_at.unwrap_or_default();
        let live = inputs
            .live
            .get(&pid)
            .filter(|live| start == 0 || live.start_time == start);
        let is_root = row.role == juggler_core::storage::ROLE_ROOT;
        let state = match row.state.as_str() {
            "unverifiable" => ProcState::WontTouch,
            "orphaned" if row.down_period => ProcState::LeftBehindClosed,
            "orphaned" => ProcState::LeftBehind,
            _ => {
                // Running: a process the table no longer has has ended.
                let Some(live) = live else { continue };
                if live.zombie {
                    ProcState::Zombie
                } else if inputs.failed_stops.contains_key(&pid)
                    || (is_root && session.marked_ended)
                {
                    ProcState::DidntStop
                } else if session.adopted {
                    ProcState::PickedUp
                } else {
                    busy_or_quiet(live.cpu_pct)
                }
            }
        };
        let role = role_of(&row.exe_path, &row.cmdline_trunc, is_root);
        let stop = if role.ours_internal() {
            StopPath::Never(never::OWN)
        } else if is_root && !session.finished && !session.marked_ended {
            StopPath::Never(never::OUR_SESSION)
        } else {
            match state {
                ProcState::Zombie => StopPath::Never(never::ZOMBIE),
                ProcState::WontTouch => StopPath::Never(never::UNVERIFIED),
                _ => StopPath::Ours,
            }
        };
        let cpu = live.and_then(|live| live.cpu_pct);
        let rss = live.map_or_else(
            || row.peak_rss.map_or(0, i64::unsigned_abs),
            |live| live.rss_bytes,
        );
        let name = live.map_or_else(
            || super::roles::program_name(&row.exe_path).to_owned(),
            |live| live.name.clone(),
        );
        listed.insert(pid);
        nodes.push(ProcNode {
            key: key_of(pid, start),
            pid,
            start_time: start,
            parent_pid: row
                .parent_pid
                .or_else(|| live.and_then(|live| live.parent_pid)),
            depth: 0,
            name: short_name(&name, Some(&row.cmdline_trunc)),
            role,
            label: label_for(labels, &row.cmdline_trunc, start.saturating_mul(1000)),
            subagent: started_by(subagents, &row.cmdline_trunc, start.saturating_mul(1000)),
            state,
            cpu_pct: cpu,
            spark: ctx.spark(pid, start),
            rss_bytes: rss,
            peak_rss: ctx
                .peak(pid, start, rss)
                .max(row.peak_rss.map_or(0, i64::unsigned_abs)),
            ports: {
                let mut ports = ctx.ports(pid);
                if ports.is_empty() {
                    ports = row
                        .listens_on
                        .as_deref()
                        .map(|text| {
                            text.split(',')
                                .filter_map(|p| p.trim().parse().ok())
                                .collect()
                        })
                        .unwrap_or_default();
                }
                ports
            },
            age_ms: ctx.age(start),
            cpu_time_ms: live.map_or(0, |live| live.cpu_time_ms),
            origin: Origin::Ours,
            waits_for: live.and_then(|live| ctx.waits_for(live, &session.tree)),
            stop,
            mark: inputs.marks.get(&(pid, start)).copied(),
            heavy: ctx.heavy(pid, live.map_or(start, |live| live.start_time)),
            failed: inputs.failed_stops.get(&pid).cloned(),
            attention: false,
        });
    }
    // The collector's live tree: processes the ledger doesn't hold yet
    // (its upsert runs every 2 s), shown as the session's.
    if !session.finished {
        for live in &session.tree {
            if listed.contains(&live.pid) || live.pid == inputs.own_pid {
                continue;
            }
            let (exe, cmd) = inputs
                .commands
                .get(&live.pid)
                .cloned()
                .unwrap_or_else(|| (live.name.clone(), String::new()));
            let is_root = Some(live.pid) == root_pid;
            let role = role_of(&exe, &cmd, is_root);
            let state = if live.zombie {
                ProcState::Zombie
            } else if session.adopted {
                ProcState::PickedUp
            } else {
                busy_or_quiet(live.cpu_pct)
            };
            nodes.push(ProcNode {
                key: key_of(live.pid, live.start_time),
                pid: live.pid,
                start_time: live.start_time,
                parent_pid: live.parent_pid,
                depth: 0,
                name: short_name(&live.name, Some(&cmd)),
                role,
                label: label_for(labels, &cmd, live.start_time.saturating_mul(1000)),
                subagent: started_by(subagents, &cmd, live.start_time.saturating_mul(1000)),
                state,
                cpu_pct: live.cpu_pct,
                spark: ctx.spark(live.pid, live.start_time),
                rss_bytes: live.rss_bytes,
                peak_rss: ctx.peak(live.pid, live.start_time, live.rss_bytes),
                ports: ctx.ports(live.pid),
                age_ms: ctx.age(live.start_time),
                cpu_time_ms: live.cpu_time_ms,
                origin: Origin::Ours,
                waits_for: ctx.waits_for(live, &session.tree),
                stop: if role.ours_internal() {
                    StopPath::Never(never::OWN)
                } else if live.zombie {
                    StopPath::Never(never::ZOMBIE)
                } else if is_root {
                    // This loop runs only while the session is live.
                    StopPath::Never(never::OUR_SESSION)
                } else {
                    StopPath::Ours
                },
                mark: inputs.marks.get(&(live.pid, live.start_time)).copied(),
                heavy: ctx.heavy(live.pid, live.start_time),
                failed: None,
                attention: false,
            });
        }
    }
    let root_alive = root_pid.is_some_and(|root| {
        nodes
            .iter()
            .any(|node| node.pid == root && node.state.alive() && node.state != ProcState::Zombie)
    }) && !session.finished;
    let processes = tree_order(nodes, root_pid.filter(|_| root_alive));
    let state = if !root_alive {
        "ended"
    } else if session.busy.unwrap_or_else(|| {
        processes
            .iter()
            .any(|node| node.state == ProcState::Working)
    }) {
        "working"
    } else {
        "idle"
    };
    finish_session(
        SessionNode {
            key: format!("s:ours:{}", session.session_id),
            origin: Origin::Ours,
            session_id: session.session_id.clone(),
            tool: session.tool.clone(),
            account_id: session.account_id.clone(),
            project_id: session.project_id.clone(),
            title: session.title.clone(),
            folder: session.folder.clone(),
            alive: root_alive,
            state,
            processes,
            rollup: Rollup::default(),
            spark: session.ring.clone(),
            root_pid: root_pid.filter(|_| root_alive),
            busy: session.busy,
            shared_by: 0,
            sharers: Vec::new(),
            app_itself: false,
            paused: None,
            left: None,
            likely: None,
        },
        inputs,
    )
}

fn theirs_session(ctx: &Ctx<'_>, session: &TheirsInput) -> SessionNode {
    let inputs = ctx.inputs;
    let labels = inputs.labels.get(&session.session_id);
    let subagents = inputs.subagents.get(&session.session_id);
    let mut nodes = Vec::with_capacity(session.tree.len());
    for live in &session.tree {
        if live.pid == inputs.own_pid {
            continue;
        }
        let (exe, cmd) = inputs
            .commands
            .get(&live.pid)
            .cloned()
            .unwrap_or_else(|| (live.name.clone(), String::new()));
        let is_root = live.pid == session.root_pid;
        let role = role_of(&exe, &cmd, is_root);
        let state = if live.zombie {
            ProcState::Zombie
        } else {
            busy_or_quiet(live.cpu_pct)
        };
        let stop = if role.ours_internal() {
            StopPath::Never(never::OWN)
        } else if live.zombie {
            StopPath::Never(never::ZOMBIE)
        } else if is_root {
            StopPath::Never(never::THEIR_TOOL)
        } else {
            StopPath::Never(never::SESSION_RUNS)
        };
        nodes.push(ProcNode {
            key: key_of(live.pid, live.start_time),
            pid: live.pid,
            start_time: live.start_time,
            parent_pid: live.parent_pid,
            depth: 0,
            name: short_name(&live.name, Some(&cmd)),
            role,
            label: label_for(labels, &cmd, live.start_time.saturating_mul(1000)),
            subagent: started_by(subagents, &cmd, live.start_time.saturating_mul(1000)),
            state,
            cpu_pct: live.cpu_pct,
            spark: ctx.spark(live.pid, live.start_time),
            rss_bytes: live.rss_bytes,
            peak_rss: ctx.peak(live.pid, live.start_time, live.rss_bytes),
            ports: ctx.ports(live.pid),
            age_ms: ctx.age(live.start_time),
            cpu_time_ms: live.cpu_time_ms,
            origin: Origin::Theirs,
            waits_for: ctx.waits_for(live, &session.tree),
            stop,
            mark: inputs.marks.get(&(live.pid, live.start_time)).copied(),
            heavy: ctx.heavy(live.pid, live.start_time),
            failed: None,
            attention: false,
        });
    }
    let processes = tree_order(nodes, Some(session.root_pid));
    let state = live_state(session.busy, &processes);
    finish_session(
        SessionNode {
            key: format!("s:theirs:{}:{}", session.tool, session.session_id),
            origin: Origin::Theirs,
            session_id: session.session_id.clone(),
            tool: session.tool.clone(),
            account_id: session.account_id.clone(),
            project_id: None,
            title: session.title.clone(),
            folder: session.folder.clone(),
            alive: true,
            state,
            processes,
            rollup: Rollup::default(),
            spark: session.ring.clone(),
            root_pid: Some(session.root_pid),
            busy: session.busy,
            shared_by: 0,
            sharers: Vec::new(),
            app_itself: false,
            paused: None,
            left: None,
            likely: None,
        },
        inputs,
    )
}

/// A live session's state: working while a turn runs or any of its
/// processes is busy, idle otherwise (the 0.2 walk, F5: a session whose
/// files said idle showed "Idle" at 223 % CPU).
fn live_state(busy: Option<bool>, processes: &[ProcNode]) -> &'static str {
    if busy == Some(true)
        || processes
            .iter()
            .any(|node| node.state == ProcState::Working)
    {
        "working"
    } else {
        "idle"
    }
}

/// The processes several of an app's sessions hold (a desktop app's own
/// tree: each of its sessions' trees has it), taken out of each and listed
/// once, under the app, as shared by them (the 0.2 walk, F5: one desktop
/// app's 18 processes read as 90 across its 5 sessions). Each session keeps
/// what only it holds, and its state is worked out again from that.
fn share_app_processes(app: &mut AppNode, inputs: &Inputs) {
    if app.ours || app.sessions.len() < 2 {
        return;
    }
    let mut holders: HashMap<&str, u32> = HashMap::new();
    for session in &app.sessions {
        for node in &session.processes {
            *holders.entry(node.key.as_str()).or_default() += 1;
        }
    }
    let shared: HashSet<String> = holders
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|(key, _)| key.to_owned())
        .collect();
    if shared.is_empty() {
        return;
    }
    let mut nodes: Vec<ProcNode> = Vec::new();
    let mut listed: HashSet<String> = HashSet::new();
    let mut sharers: Vec<String> = Vec::new();
    let mut tool = String::new();
    for session in &mut app.sessions {
        let (theirs, own): (Vec<ProcNode>, Vec<ProcNode>) = std::mem::take(&mut session.processes)
            .into_iter()
            .partition(|node| shared.contains(&node.key));
        if theirs.is_empty() {
            session.processes = own;
            continue;
        }
        sharers.push(session.session_id.clone());
        session.tool.clone_into(&mut tool);
        for node in theirs {
            if listed.insert(node.key.clone()) {
                nodes.push(node);
            }
        }
        session.processes = tree_order(own, session.root_pid);
        if session.alive {
            session.state = live_state(session.busy, &session.processes);
        }
        let done = finish_session(session.clone(), inputs);
        *session = done;
    }
    let processes = tree_order(nodes, app.pid);
    let state = live_state(None, &processes);
    app.sessions.push(finish_session(
        SessionNode {
            key: format!("s:shared:{}", app.key),
            origin: Origin::Theirs,
            session_id: String::new(),
            tool,
            account_id: None,
            project_id: None,
            title: String::new(),
            folder: None,
            alive: true,
            state,
            processes,
            rollup: Rollup::default(),
            spark: Vec::new(),
            root_pid: None,
            busy: None,
            shared_by: u32::try_from(sharers.len()).unwrap_or(u32::MAX),
            sharers,
            app_itself: true,
            paused: None,
            left: None,
            likely: None,
        },
        inputs,
    ));
}

/// The AI tools' processes no session in the graph holds (a desktop app's
/// main process and helpers, a terminal tool no session file names), each
/// tool's as one "app itself" node under its app: Everything running lists
/// what This Mac counts. Never stoppable here (D-41: never the app).
fn add_tool_trees(ctx: &Ctx<'_>, ours: &[AppNode], theirs: &mut HashMap<String, AppNode>) {
    let mut held: HashSet<u32> = ours
        .iter()
        .chain(theirs.values())
        .flat_map(|app| app.sessions.iter())
        .flat_map(|session| session.processes.iter().map(|node| node.pid))
        .collect();
    for input in &ctx.inputs.tools {
        let tree: Vec<Live> = input
            .tree
            .iter()
            .filter(|live| !held.contains(&live.pid))
            .cloned()
            .collect();
        if tree.is_empty() {
            continue;
        }
        held.extend(tree.iter().map(|live| live.pid));
        let mut node = theirs_session(
            ctx,
            &TheirsInput {
                tool: input.tool.clone(),
                app: input.app.clone(),
                root_pid: input.root_pid,
                ring: input.ring.clone(),
                tree,
                ..TheirsInput::default()
            },
        );
        let key = format!(
            "a:{}",
            input
                .app
                .app_id
                .clone()
                .unwrap_or_else(|| input.app.name.to_lowercase())
        );
        node.key = format!("s:app:{key}:{}", input.root_pid);
        node.app_itself = true;
        // Not a session: This Mac counts the tree by its own row.
        node.root_pid = None;
        node.busy = None;
        if input.desktop {
            for process in &mut node.processes {
                if !matches!(process.stop, StopPath::Never(never::ZOMBIE | never::OWN)) {
                    process.stop = StopPath::Never(never::APP_ITSELF);
                }
            }
        } else {
            // A tool in a terminal is named by its words ("claude in a
            // terminal"), not "The app itself".
            node.title.clone_from(&input.app.name);
        }
        theirs
            .entry(key.clone())
            .or_insert_with(|| AppNode {
                key,
                app_id: input.app.app_id.clone(),
                name: input.app.name.clone(),
                pid: input.app.pid,
                ours: false,
                kind: input.app.kind.clone(),
                sessions: Vec::new(),
                rollup: Rollup::default(),
            })
            .sessions
            .push(node);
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
    let their_runs = alive && matches!(stray.owner, Some(super::adopt::Owner::Theirs { .. }));
    let stop = if role.ours_internal() {
        StopPath::Never(never::OWN)
    } else {
        super::adopt::blocked(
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
    let mut node = ProcNode {
        key: key_of(live.pid, live.start_time),
        pid: live.pid,
        start_time: live.start_time,
        parent_pid: live.parent_pid,
        depth: 0,
        name: short_name(&live.name, Some(&stray.cmd)),
        role,
        label: None,
        subagent: None,
        state,
        cpu_pct: live.cpu_pct,
        spark: ctx.spark(live.pid, live.start_time),
        rss_bytes: live.rss_bytes,
        peak_rss: ctx.peak(live.pid, live.start_time, live.rss_bytes),
        ports: ctx.ports(live.pid),
        age_ms: ctx.age(live.start_time),
        cpu_time_ms: live.cpu_time_ms,
        origin: if stray.session.as_ref().is_some_and(|session| session.ours) {
            Origin::Ours
        } else {
            Origin::Theirs
        },
        waits_for: ctx.waits_for(live, &[]),
        stop,
        mark: inputs.marks.get(&(live.pid, live.start_time)).copied(),
        heavy: ctx.heavy(live.pid, live.start_time),
        failed: inputs.failed_stops.get(&live.pid).cloned(),
        attention: false,
    };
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
    finish_session(
        SessionNode {
            key: format!("s:outside:{group}"),
            origin: if session.is_some_and(|session| session.ours) {
                Origin::Ours
            } else {
                Origin::Theirs
            },
            session_id: session
                .map(|session| session.session_id.clone())
                .unwrap_or_default(),
            tool: session
                .map(|session| session.tool.clone())
                .unwrap_or_default(),
            account_id: None,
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
                live_state(None, &processes)
            } else {
                "ended"
            },
            processes,
            rollup: Rollup::default(),
            spark: Vec::new(),
            root_pid: None,
            busy: None,
            shared_by: 0,
            sharers: Vec::new(),
            app_itself: false,
            paused: None,
            left: None,
            likely: Some(likely),
        },
        ctx.inputs,
    )
}

/// The processes outside every session's tree, one row per session (or
/// project) they are tied to, under [`OUTSIDE_NAME`]; `None` when there are
/// none. A process a session's tree already lists is never listed twice.
fn outside_app(
    ctx: &Ctx<'_>,
    ours: &[AppNode],
    theirs: &HashMap<String, AppNode>,
) -> Option<AppNode> {
    let inputs = ctx.inputs;
    if inputs.strays.is_empty() {
        return None;
    }
    let held: HashSet<u32> = ours
        .iter()
        .chain(theirs.values())
        .flat_map(|app| app.sessions.iter())
        .flat_map(|session| session.processes.iter().map(|node| node.pid))
        .collect();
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
#[allow(clippy::too_many_lines)] // one node per leftover, then one session each
fn leftover_sessions(ctx: &Ctx<'_>) -> Vec<(AppRef, SessionNode)> {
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
        let node = ProcNode {
            key: key_of(live.pid, live.start_time),
            pid: live.pid,
            start_time: live.start_time,
            parent_pid: live.parent_pid,
            depth: 0,
            name: short_name(&live.name, Some(&cmd)),
            role,
            label: None,
            subagent: None,
            state,
            cpu_pct: live.cpu_pct,
            spark: ctx.spark(live.pid, live.start_time),
            rss_bytes: live.rss_bytes,
            peak_rss: ctx.peak(live.pid, live.start_time, live.rss_bytes),
            ports: ctx.ports(live.pid),
            age_ms: ctx.age(live.start_time),
            cpu_time_ms: live.cpu_time_ms,
            origin: Origin::Theirs,
            waits_for: ctx.waits_for(live, &[]),
            stop,
            mark: inputs.marks.get(&(live.pid, live.start_time)).copied(),
            heavy: ctx.heavy(live.pid, live.start_time),
            failed: inputs.failed_stops.get(&live.pid).cloned(),
            attention: false,
        };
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
                    origin: Origin::Theirs,
                    session_id: session_id.clone(),
                    tool: tool.clone(),
                    account_id: None,
                    project_id: None,
                    title: inputs
                        .titles
                        .get(&(tool.clone(), session_id.clone()))
                        .cloned()
                        .unwrap_or_default(),
                    folder: inputs
                        .folders
                        .get(&(tool.clone(), session_id.clone()))
                        .cloned(),
                    alive: false,
                    state: "ended",
                    processes,
                    rollup: Rollup::default(),
                    spark: Vec::new(),
                    root_pid: None,
                    busy: None,
                    shared_by: 0,
                    sharers: Vec::new(),
                    app_itself: false,
                    paused: None,
                    left: None,
                    likely: None,
                },
                inputs,
            ),
        ));
    }
    out
}

fn finish_session(mut session: SessionNode, inputs: &Inputs) -> SessionNode {
    let end = (!session.is_shared())
        .then(|| inputs.ends.get(&session.key))
        .flatten();
    session.paused = end.and_then(|end| end.paused.clone());
    session.left = left_why(&session, end, inputs);
    // 0.5.5 J25: a paused session's leftovers are kept for its work: not
    // something to clean up, and no attention unless heavy.
    let kept = session.left == Some(LeftWhy::Paused);
    let mut rollup = Rollup::default();
    for node in &mut session.processes {
        node.attention = node.needs_attention(
            inputs.now_ms,
            inputs
                .zombie_since
                .get(&(node.pid, node.start_time))
                .copied(),
        ) && !(kept && node.state.to_clean() && !node.heavy);
        let outsized = inputs.outsized.contains_key(&(node.pid, node.start_time));
        rollup.add(node, node.attention, inputs.now_ms, kept, outsized);
    }
    session.rollup = rollup;
    session
}

/// The app's shared processes first, then attention, then working, then
/// by title.
fn session_rank(session: &SessionNode) -> (u8, u8, u8, String) {
    (
        u8::from(!session.is_shared()),
        u8::from(session.rollup.attention == 0),
        match session.state {
            "working" => 0,
            "idle" => 1,
            _ => 2,
        },
        session.title.to_lowercase(),
    )
}

/// Builds the graph.
#[must_use]
#[allow(clippy::too_many_lines)] // apps, then sessions, then the counts, in order
pub fn build(inputs: &Inputs) -> Graph {
    let ctx = Ctx { inputs };
    let mut apps: Vec<AppNode> = Vec::new();
    let mut ours_app = AppNode {
        key: "a:ai-juggler".into(),
        app_id: None,
        name: OUR_APP.into(),
        pid: Some(inputs.own_pid),
        ours: true,
        kind: Some("own".into()),
        sessions: Vec::new(),
        rollup: Rollup::default(),
    };
    for session in &inputs.ours {
        let node = ours_session(&ctx, session);
        if node.processes.is_empty() {
            continue;
        }
        ours_app.sessions.push(node);
    }
    if !ours_app.sessions.is_empty() {
        apps.push(ours_app);
    }
    let mut theirs: HashMap<String, AppNode> = HashMap::new();
    let app_key = |app: &AppRef| {
        format!(
            "a:{}",
            app.app_id
                .clone()
                .unwrap_or_else(|| app.name.to_lowercase())
        )
    };
    let mut seen_sessions: HashSet<String> = HashSet::new();
    for session in &inputs.theirs {
        let node = theirs_session(&ctx, session);
        seen_sessions.insert(node.key.clone());
        let key = app_key(&session.app);
        theirs
            .entry(key.clone())
            .or_insert_with(|| AppNode {
                key,
                app_id: session.app.app_id.clone(),
                name: session.app.name.clone(),
                pid: session.app.pid,
                ours: false,
                kind: session.app.kind.clone(),
                sessions: Vec::new(),
                rollup: Rollup::default(),
            })
            .sessions
            .push(node);
    }
    for (app, node) in leftover_sessions(&ctx) {
        // A session still listed live holds its own processes already.
        if seen_sessions.contains(&node.key) {
            continue;
        }
        let key = theirs
            .iter()
            .find(|(_, known)| known.name == app.name)
            .map_or_else(|| app_key(&app), |(key, _)| key.clone());
        theirs
            .entry(key.clone())
            .or_insert_with(|| AppNode {
                key,
                app_id: None,
                name: app.name.clone(),
                pid: None,
                ours: false,
                kind: app.kind.clone(),
                sessions: Vec::new(),
                rollup: Rollup::default(),
            })
            .sessions
            .push(node);
    }
    add_tool_trees(&ctx, &apps, &mut theirs);
    let outside = outside_app(&ctx, &apps, &theirs);
    let mut theirs: Vec<AppNode> = theirs.into_values().collect();
    for app in &mut theirs {
        share_app_processes(app, inputs);
    }
    theirs.sort_by_key(|app| app.name.to_lowercase());
    apps.extend(theirs);
    apps.extend(outside);
    let counts = tally(&mut apps);
    let outsized = apps
        .iter()
        .flat_map(|app| app.sessions.iter())
        .flat_map(|session| session.processes.iter())
        .filter_map(|node| {
            inputs
                .outsized
                .get(&(node.pid, node.start_time))
                .map(|why| (node.key.clone(), *why))
        })
        .collect();
    let mut others = inputs.others.clone();
    others.sort_by(|a, b| {
        b.rss_bytes
            .cmp(&a.rss_bytes)
            .then_with(|| a.name.cmp(&b.name))
    });
    Graph {
        apps,
        others,
        counts,
        built_ms: inputs.now_ms,
        outsized,
    }
}

/// R11 (lab safety): the graph as a lab's AI Juggler sees it: only the
/// processes `keep` says are the lab's, their sessions' and Apps' totals
/// and the counts over them alone; a session or App left with none goes,
/// and the rest of the Mac (`others`) isn't listed.
#[must_use]
pub fn scoped(mut graph: Graph, keep: &dyn Fn(u32) -> bool) -> Graph {
    let now = graph.built_ms;
    for app in &mut graph.apps {
        for session in &mut app.sessions {
            session.processes.retain(|node| keep(node.pid));
            let kept = session.left == Some(LeftWhy::Paused);
            let mut rollup = Rollup::default();
            for node in &session.processes {
                let outsized = graph.outsized.contains_key(&node.key);
                rollup.add(node, node.attention, now, kept, outsized);
            }
            session.rollup = rollup;
        }
        app.sessions.retain(|session| !session.processes.is_empty());
        if !app.ours && app.pid.is_some_and(|pid| !keep(pid)) {
            app.pid = None;
        }
    }
    graph.apps.retain(|app| !app.sessions.is_empty());
    graph.others.clear();
    graph.counts = tally(&mut graph.apps);
    graph
}

/// Each App's sessions in order and its totals, and the counts over all.
fn tally(apps: &mut [AppNode]) -> Counts {
    let mut counts = Counts::default();
    for app in apps.iter_mut() {
        app.sessions.sort_by_key(session_rank);
        let mut rollup = Rollup::default();
        for session in &app.sessions {
            rollup.merge(&session.rollup);
            counts.sessions += u32::from(!session.is_shared() && session.likely.is_none());
            counts.paused_sessions += u32::from(session.rollup.paused > 0);
            for node in &session.processes {
                if node.role.ours_internal() {
                    continue;
                }
                counts.processes += 1;
                match node.state {
                    ProcState::LeftBehind | ProcState::LeftBehindClosed => counts.left_behind += 1,
                    ProcState::Zombie => counts.zombies += 1,
                    ProcState::DidntStop => counts.didnt_stop += 1,
                    ProcState::WontTouch => counts.wont_touch += 1,
                    _ => {}
                }
            }
        }
        counts.attention += rollup.attention;
        counts.to_clean += rollup.to_clean - rollup.paused;
        counts.paused += rollup.paused;
        counts.outsized += rollup.outsized;
        app.rollup = rollup;
    }
    counts
}

/// Graph parts for tests.
#[cfg(test)]
pub mod tests_support {
    use super::{Origin, Rollup, SessionNode};

    /// Another app's session of `tool` titled `title`, its own process
    /// `root`: working while `alive`, else ended; no processes of its own.
    #[must_use]
    pub fn session(tool: &str, title: &str, root: u32, alive: bool) -> SessionNode {
        SessionNode {
            key: format!("s:theirs:{tool}:{root}"),
            origin: Origin::Theirs,
            session_id: format!("{root}"),
            tool: tool.into(),
            account_id: None,
            project_id: None,
            title: title.into(),
            folder: None,
            alive,
            state: if alive { "working" } else { "ended" },
            processes: Vec::new(),
            rollup: Rollup::default(),
            spark: Vec::new(),
            root_pid: Some(root),
            busy: None,
            shared_by: 0,
            sharers: Vec::new(),
            app_itself: false,
            paused: None,
            left: None,
            likely: None,
        }
    }
}
