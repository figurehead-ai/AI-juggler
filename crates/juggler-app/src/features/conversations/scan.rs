//! AJ-E2101: the live view's refresher. Which sessions are open, where,
//! and in what state, from the tools' own per-session files joined with
//! the process table (never an environment, D-37).
//!
//! Cheap by construction, off the main thread (the app's live thread):
//! - the small per-session files are listed when a file event says one of
//!   their folders changed (AJ-E2101 R5: the folders holding them are
//!   watched), or every [`LIST_FALLBACK`] since events are hints; only a
//!   file whose size or time changed is read again. Without events (the
//!   tests' scanner) they're listed every [`TICK`];
//! - a session's pid counts only while its recorded start time matches
//!   the process's own (pids are reused); known pids are checked every
//!   [`ALIVE_EVERY`], and a new pid's parent chain is read pid by pid;
//! - the whole process table is read at most every [`FULL_EVERY`];
//! - the files an app's session server holds open are asked for every
//!   [`HELD_EVERY`].
//!
//! A file of another shape gives nothing: the session is then what the
//! pid files alone say, never an older value.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use juggler_adapter::SharedAdapter;
use juggler_adapter::live::{AppSession, LiveSession, LiveStatus, TurnOutcome, same_start};

use juggler_adapters::folder_wake::{Hand, Woke};

use super::places::{
    Host, HostRegistry, RunningApp, host_of, running_apps, running_instances, session_host,
};
use super::procs::{Proc, Table};
use super::still_running::StillRunning;

/// How often the per-session files are looked at.
pub const TICK: Duration = Duration::from_secs(2);
/// How often known pids are checked.
pub const ALIVE_EVERY: Duration = Duration::from_secs(5);
/// How often the whole process table is read, at most.
pub const FULL_EVERY: Duration = Duration::from_secs(60);
/// How often a session server's open files are asked for.
pub const HELD_EVERY: Duration = Duration::from_secs(15);
/// AJ-E2101 R5: with file events on, how often the session folders are
/// listed anyway (an event can be dropped or late; a profile with no
/// session yet has no folder to watch).
pub const LIST_FALLBACK: Duration = ALIVE_EVERY;

/// With file events on, how often the desktop apps' own session records
/// are listed again when no event named their folders (events are hints:
/// a dropped or late one only delays a change by this much). An idle Mac
/// lists nothing between. 30 s, not 60: a record says a turn asks you, and
/// on a Mac whose file events run a minute late (rc21, 2026-11-09) that
/// was a minute of a stale state.
pub const APP_LIST_FALLBACK: Duration = Duration::from_secs(30);
/// The most processes whose open files one pass asks for.
const HELD_MAX: usize = 8;

/// What the scan needs from the OS (a seam: the tests script it).
pub trait Os {
    /// Every process.
    fn table(&self) -> Table;
    /// Only these processes (a gone pid is absent).
    fn some(&self, pids: &[u32]) -> Table;
    /// 0.5.16: a table holding at least everything under `pids` (and them).
    /// The app's own is the one it read up to `recent` ago, never a read
    /// of its own while there is one.
    fn under(&self, pids: &[u32], recent: Duration) -> Table {
        let _ = (pids, recent);
        self.table()
    }
    /// The files a process holds open, when they can be listed.
    fn open_files(&self, pid: u32) -> Option<Vec<PathBuf>>;
    /// 0.5.11: whether a table it gave was no look at what runs (the real
    /// Mac's, without this app in it: the listing failed). A scripted
    /// table is what it says.
    fn blind(&self) -> bool {
        false
    }
}

/// The real OS: sysinfo for processes (no environments), `lsof` for a
/// process's open files.
#[derive(Clone, Copy, Debug, Default)]
pub struct RealOs;

impl Os for RealOs {
    fn table(&self) -> Table {
        super::procs::table()
    }

    fn some(&self, pids: &[u32]) -> Table {
        super::procs::some(pids)
    }

    fn under(&self, pids: &[u32], recent: Duration) -> Table {
        super::procs::under(pids, recent)
    }

    fn open_files(&self, pid: u32) -> Option<Vec<PathBuf>> {
        open_files(pid)
    }
}

/// The paths `pid` holds open, from `/usr/sbin/lsof` (names only), within
/// two seconds; `None` when it can't say.
pub(crate) fn open_files(pid: u32) -> Option<Vec<PathBuf>> {
    let mut lsof = juggler_adapter::process::helper("/usr/sbin/lsof");
    lsof.args(["-w", "-n", "-P", "-Fn", "-p", &pid.to_string()]);
    let (_, out) = crate::worktree::output_within(lsof, Duration::from_secs(2), u64::MAX)?;
    Some(
        out.lines()
            .filter_map(|line| line.strip_prefix('n'))
            .filter(|name| name.starts_with('/'))
            .map(PathBuf::from)
            .collect(),
    )
}

/// A folder whose per-session files are read: one tool's profile, and the
/// account it is, when it is one of the user's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    /// The tool (its adapter's id).
    pub tool: String,
    /// The folder, as the OS resolves it.
    pub dir: PathBuf,
    /// The account it is.
    pub account_id: Option<String>,
}

/// One place a session is open: the process running it and its app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The process running it.
    pub pid: u32,
    /// Its start time.
    pub start: Option<i64>,
    /// The app it runs in, when its parent chain names one.
    pub host: Option<Host>,
    /// The profile folder it uses.
    pub profile: Option<PathBuf>,
    /// 0.4.1: the app's own id for the session (the Claude app's
    /// `local_<uuid>`), when the app's record of it was found in the
    /// instance it runs in: what the app's own session link takes.
    pub app_session: Option<String>,
}

/// A session's state, in E21's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// It waits on the user (a question, a permission).
    AsksYou,
    /// A turn is running.
    Working,
    /// 0.5.16: its turn ended, and something it started still runs
    /// ([`super::still_running::decide`], which alone says this).
    Background,
    /// Waiting for the next thing.
    Idle,
    /// It finished something to look at.
    DoneReview,
}

impl State {
    /// The word the UI reads.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::AsksYou => "asks_you",
            Self::Working => "working",
            Self::Background => super::still_running::WORD,
            Self::Idle => "idle",
            Self::DoneReview => "done_review",
        }
    }
}

/// The state from what the tool recorded: a session the tool says waits
/// on the user Asks you (AJ-E2107); a running turn is Working; otherwise
/// the app's last-turn word decides (blocked: Asks you; review ready:
/// Done, review it; completed: Idle); idle alone is Idle; nothing known is
/// nothing.
#[must_use]
pub fn state_of(status: LiveStatus, outcome: Option<TurnOutcome>) -> Option<State> {
    match (status, outcome) {
        (LiveStatus::Busy, _) => Some(State::Working),
        (LiveStatus::Waiting, _) | (_, Some(TurnOutcome::Blocked)) => Some(State::AsksYou),
        (_, Some(TurnOutcome::ReviewReady)) => Some(State::DoneReview),
        (_, Some(TurnOutcome::Completed)) | (LiveStatus::Idle, None) => Some(State::Idle),
        (LiveStatus::Unknown, None) => None,
    }
}

/// One open conversation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LiveEntry {
    /// Its tool.
    pub tool: String,
    /// The account whose profile it runs in, when known.
    pub account_id: Option<String>,
    /// The tool's id for it.
    pub session_id: String,
    /// Where it is open (two places: open in two apps).
    pub places: Vec<Place>,
    /// Its state, when known.
    pub state: Option<State>,
    /// AJ-E2107: the state was worked out from the transcript's tail, not
    /// recorded by the tool ("probably").
    pub probably: bool,
    /// When the user last had it in front in its app, epoch ms.
    pub viewed_ms: Option<i64>,
    /// Its title in its app's sidebar.
    pub app_title: Option<String>,
    /// A headless run, not an interactive session.
    pub background: bool,
    /// 0.5.16: what it started that still runs.
    pub still: super::still_running::StillRunning,
}

impl LiveEntry {
    /// Its state in the word every surface reads ([`State::word`]). One
    /// whose turn nobody knows says what still runs of it, when that is at
    /// work; no turn is told ended by it (`state` stays unknown).
    #[must_use]
    pub fn word(&self) -> Option<&'static str> {
        self.state
            .or_else(|| self.still.at_work().then_some(State::Background))
            .map(State::word)
    }

    /// 0.5.16: whether something of it runs now: a turn, or what it started
    /// in the background, whatever its state says first (a restart of its
    /// app ends either).
    #[must_use]
    pub fn at_work(&self) -> bool {
        self.state == Some(State::Working) || self.still.at_work()
    }
}

/// What is open now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LiveModel {
    /// Every open conversation, by tool, account and id.
    pub entries: Vec<LiveEntry>,
    /// Sessions in a running app's sidebar (not archived) that no process
    /// runs now: `(tool, id)`.
    pub inactive: Vec<(String, String)>,
    /// Each verified session pid's profile folder.
    pub pid_dirs: BTreeMap<u32, PathBuf>,
    /// 0.3.4: the sessions each session started, as a running app records
    /// them (the Claude app's `spawnedFrom`; archived ones left out, as
    /// its sidebar does).
    pub started: Vec<StartedLink>,
    /// rc7 walk: the sessions their app archived, running or closed:
    /// `(tool, id)`, sorted (a row says so; the app hides them).
    pub archived: Vec<(String, String)>,
}

/// One session another started, from its app's own record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartedLink {
    /// Its tool.
    pub tool: String,
    /// The conversation it was started from.
    pub parent: String,
    /// Its own conversation.
    pub session_id: String,
    /// Its title in the app's sidebar.
    pub title: Option<String>,
    /// Its last activity, epoch ms.
    pub last_activity_ms: Option<i64>,
}

/// Each app session started from another (both named by their app ids),
/// as conversation ids: the parent's and its own.
fn started_links(app_sessions: &[AppEntry]) -> Vec<StartedLink> {
    let by_host: HashMap<(&str, &str), &str> = app_sessions
        .iter()
        .filter_map(|(tool, _, app)| {
            Some((
                (tool.as_str(), app.host_session_id.as_str()),
                app.session_id.as_deref()?,
            ))
        })
        .collect();
    let mut links: Vec<StartedLink> = app_sessions
        .iter()
        .filter(|(_, _, app)| !app.archived)
        .filter_map(|(tool, _, app)| {
            let parent = by_host.get(&(tool.as_str(), app.spawned_from.as_deref()?))?;
            Some(StartedLink {
                tool: tool.clone(),
                parent: (*parent).to_owned(),
                session_id: app.session_id.clone()?,
                title: app.title.clone(),
                last_activity_ms: app.last_activity_ms,
            })
        })
        .collect();
    links.sort_by(|a, b| {
        b.last_activity_ms
            .cmp(&a.last_activity_ms)
            .then_with(|| a.session_id.cmp(&b.session_id))
    });
    links.dedup_by(|a, b| a.tool == b.tool && a.session_id == b.session_id);
    links
}

/// A file as last read.
struct Cached<T> {
    len: u64,
    modified: Option<SystemTime>,
    value: Option<T>,
}

/// Reads `path` through `read` unless its size and time are unchanged.
fn cached<T: Clone>(
    cache: &mut HashMap<PathBuf, Cached<T>>,
    path: &Path,
    read: impl FnOnce(&Path) -> Option<T>,
) -> Option<T> {
    let meta = std::fs::metadata(path).ok()?;
    let (len, modified) = (meta.len(), meta.modified().ok());
    if let Some(entry) = cache.get(path)
        && entry.len == len
        && entry.modified == modified
    {
        return entry.value.clone();
    }
    let value = read(path);
    cache.insert(
        path.to_path_buf(),
        Cached {
            len,
            modified,
            value: value.clone(),
        },
    );
    value
}

/// What one held process names: `(tool, profile, conversation id)`.
type HeldSession = (String, Option<PathBuf>, String);
/// What each held process names, by `(pid, start)`.
type Held = HashMap<(u32, Option<i64>), Vec<HeldSession>>;
/// An app's session, with its tool and instance folder.
type AppEntry = (String, PathBuf, AppSession);

/// Where `found` is open: its process, its app, its profile, and the
/// app's own id for it when the app's record (`app`) was found.
fn place_of(found: Found, host: Option<Host>, app: Option<&AppEntry>) -> Place {
    Place {
        pid: found.pid,
        start: found.start,
        host,
        profile: Some(found.profile.dir),
        app_session: app.map(|(_, _, app)| app.host_session_id.clone()),
    }
}

/// The refresher's memory between ticks.
#[derive(Default)]
pub struct Scanner {
    hosts: Option<HostRegistry>,
    table: Table,
    full_at: Option<Instant>,
    /// Until when every tick reads the whole process table: an app or
    /// profile AI Juggler just started is seen within a tick, not at the
    /// next minute's full read (the go sitting's rerun: its page said
    /// Start for a minute after it was up).
    full_until: Option<Instant>,
    /// 0.5.11: the next tick looks at everything afresh (a guard's look,
    /// `sessions::open_now`): the whole table, every folder listed.
    fresh: bool,
    alive_at: Option<Instant>,
    held_at: Option<Instant>,
    pid_files: HashMap<PathBuf, Cached<LiveSession>>,
    app_files: HashMap<PathBuf, Cached<AppSession>>,
    /// What each session server or unexplained session process held:
    /// `(pid, start)` → `(tool, profile, id)`.
    held: Held,
    /// 0.3.3: the desktop apps the last full scan found, until taken.
    apps: Option<Vec<RunningApp>>,
    /// AJ-E2101 R5: file events on the session folders, once turned on.
    events: Option<Events>,
    /// The same for the desktop apps' own session records (the go
    /// sitting's steady-state profile: listing them every tick was most of
    /// an idle AI Juggler's work).
    app_events: Option<AppEvents>,
    /// How many times the apps' records were listed (a quiet tick lists
    /// none: the tests read it).
    pub(crate) app_listings: u32,
    /// The user's Apps that are desktop profiles, running or not, by app
    /// id and instance folder: their records say who started whom even
    /// while the app is closed (rc5 walk: a family nested only while its
    /// profile ran).
    remembered: Vec<(String, PathBuf)>,
    remembered_files: HashMap<PathBuf, Cached<AppSession>>,
    /// 0.5.16: what each session between turns left running, by its
    /// process, until the next read ([`ALIVE_EVERY`]).
    still: HashMap<(u32, Option<i64>), StillRunning>,
    still_at: Option<Instant>,
    /// The processes answering on a port picked for them.
    listening: HashSet<u32>,
    /// The remembered records as last read, and at which listing.
    remembered_last: Option<(u32, Vec<AppEntry>)>,
}

/// The desktop apps' record folders watched, and what the last listing
/// found, reused until one changes, the running instances change, or
/// [`APP_LIST_FALLBACK`] passes.
struct AppEvents {
    wake: juggler_adapters::folder_wake::FolderWake,
    changed: Flag,
    listed_at: Option<Instant>,
    instances: Vec<(String, PathBuf)>,
    last: Vec<AppEntry>,
}

/// AJ-E2101 R5: the session folders watched, and what the last listing
/// found, reused until a folder changes.
struct Events {
    wake: juggler_adapters::folder_wake::FolderWake,
    changed: Flag,
    listed_at: Option<Instant>,
    profiles: Vec<Profile>,
    last: Vec<(Profile, LiveSession)>,
}

impl std::fmt::Debug for Scanner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Scanner")
            .field("processes", &self.table.len())
            .field("files", &(self.pid_files.len() + self.app_files.len()))
            .finish_non_exhaustive()
    }
}

/// Each due time: whether `at` is unset or `every` ago.
fn due(at: Option<Instant>, every: Duration, now: Instant) -> bool {
    at.is_none_or(|at| now.saturating_duration_since(at) >= every)
}

/// A verified pid-file session, before merging.
struct Found {
    profile: Profile,
    session: LiveSession,
    pid: u32,
    start: Option<i64>,
}

/// A raised-on-change flag (raised at first, so the first tick lists).
type Flag = std::sync::Arc<std::sync::atomic::AtomicBool>;
/// Makes a folder watch calling back the given closure.
type MakeWake =
    fn(Box<dyn Fn(Woke) + Send>) -> (juggler_adapters::folder_wake::FolderWake, Option<Hand>);

/// A folder watch that raises its flag on any wake-up (a rescan too), made
/// by `make`.
fn changed_wake(
    make: MakeWake,
) -> (
    juggler_adapters::folder_wake::FolderWake,
    Flag,
    Option<Hand>,
) {
    let changed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let flag = std::sync::Arc::clone(&changed);
    let (wake, hand) = make(Box::new(move |_| {
        flag.store(true, std::sync::atomic::Ordering::SeqCst);
    }));
    (wake, changed, hand)
}

impl Scanner {
    /// F-rc3g-4: these processes ended (AI Juggler saw them end): the next
    /// tick looks them up again before they count (a pid file left behind
    /// by a killed tool kept its process open for up to [`ALIVE_EVERY`]).
    pub fn forget(&mut self, pids: &std::collections::BTreeSet<u32>) {
        self.table.retain(|pid, _| !pids.contains(pid));
        self.held.retain(|(pid, _), _| !pids.contains(pid));
    }

    /// Reads the whole process table every tick for `window` from `now`
    /// (an app was just started).
    pub fn full_for(&mut self, now: Instant, window: Duration) {
        let until = now + window;
        if self.full_until.is_none_or(|was| was < until) {
            self.full_until = Some(until);
        }
    }

    /// 0.5.11: the next tick reads the whole process table and lists
    /// every session folder and app record, whatever their cadence says
    /// (a guard must not take an older look for "nothing open").
    pub fn look_fresh(&mut self) {
        self.fresh = true;
        for changed in [
            self.events.as_ref().map(|events| &events.changed),
            self.app_events.as_ref().map(|events| &events.changed),
        ]
        .into_iter()
        .flatten()
        {
            changed.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }

    /// 0.3.3: the desktop apps the last full scan found, once (the places
    /// remember them); `None` between full scans.
    pub fn take_apps(&mut self) -> Option<Vec<RunningApp>> {
        self.apps.take()
    }

    /// AJ-E2101 R5: from now on the session folders are watched with file
    /// events and listed when one changes (or every [`LIST_FALLBACK`]),
    /// not every tick. Once; a second call does nothing.
    pub fn use_file_events(&mut self) {
        self.use_wakes(|on_change| {
            (
                juggler_adapters::folder_wake::FolderWake::new(on_change),
                None,
            )
        });
    }

    /// The same with wake-ups only by hand (the tests: a change is seen at
    /// the fallback whether or not an event comes, and at once when one
    /// does): the session folders' hand, then the app records'.
    #[cfg(test)]
    pub(crate) fn use_file_events_by_hand(&mut self) -> (Hand, Hand) {
        let hands = self.use_wakes(|on_change| {
            let (wake, hand) = juggler_adapters::folder_wake::FolderWake::by_hand(on_change);
            (wake, Some(hand))
        });
        match hands {
            (Some(sessions), Some(apps)) => (sessions, apps),
            _ => unreachable!("a watch by hand has its hand"),
        }
    }

    /// Turns the folder watches on once, made by `make`; the hands made.
    fn use_wakes(&mut self, make: MakeWake) -> (Option<Hand>, Option<Hand>) {
        if self.events.is_some() {
            return (None, None);
        }
        let (wake, changed, sessions) = changed_wake(make);
        self.events = Some(Events {
            wake,
            changed,
            listed_at: None,
            profiles: Vec::new(),
            last: Vec::new(),
        });
        let (wake, changed, apps) = changed_wake(make);
        self.app_events = Some(AppEvents {
            wake,
            changed,
            listed_at: None,
            instances: Vec::new(),
            last: Vec::new(),
        });
        (sessions, apps)
    }

    /// Whether the session folders are listed on this tick (always without
    /// file events).
    #[must_use]
    pub fn lists_now(&self, profiles: &[Profile], now: Instant) -> bool {
        self.events.as_ref().is_none_or(|events| {
            events.changed.load(std::sync::atomic::Ordering::SeqCst)
                || events.profiles != profiles
                || due(events.listed_at, LIST_FALLBACK, now)
        })
    }

    /// One refresh: what is open now.
    pub fn tick(
        &mut self,
        os: &dyn Os,
        adapters: &[(String, SharedAdapter)],
        profiles: &[Profile],
        home: &Path,
        now: Instant,
    ) -> LiveModel {
        let hosts = self
            .hosts
            .get_or_insert_with(|| {
                HostRegistry::new(
                    adapters
                        .iter()
                        .flat_map(|(_, adapter)| adapter.host_apps())
                        .collect(),
                )
            })
            .clone();
        let full = std::mem::take(&mut self.fresh)
            || due(self.full_at, FULL_EVERY, now)
            || self.full_until.is_some_and(|until| now < until);
        if full {
            self.table = os.table();
            self.full_at = Some(now);
            self.alive_at = Some(now);
            self.apps = Some(running_apps(&self.table, &hosts, home));
        }
        let sessions = self.watched_session_files(adapters, profiles, now);
        self.refresh_pids(os, &sessions, now);
        // A pid counts only while its start time matches the file's.
        let found: Vec<Found> = sessions
            .into_iter()
            .filter_map(|(profile, session)| {
                let pid = session.pid?;
                let process = self.table.get(&pid)?;
                same_start(session.started_secs, process.start).then_some(Found {
                    start: process.start,
                    profile,
                    session,
                    pid,
                })
            })
            .collect();
        let explained: HashSet<u32> = found.iter().map(|found| found.pid).collect();
        if full || due(self.held_at, HELD_EVERY, now) {
            self.held_at = Some(now);
            self.held = held(os, &self.table, adapters, profiles, &explained);
        }
        // A held process that's gone (or reused) holds nothing.
        let table = &self.table;
        self.held.retain(|(pid, start), _| {
            table
                .get(pid)
                .is_some_and(|process| same_start(*start, process.start))
        });
        let app_sessions = self.app_sessions(adapters, &hosts, home, now);
        let mut model = build(&self.table, &hosts, home, found, &self.held, &app_sessions);
        let remembered = self.remembered_sessions(adapters);
        if !remembered.is_empty() {
            let every: Vec<AppEntry> = app_sessions.iter().cloned().chain(remembered).collect();
            model.started = started_links(&every);
            model.archived = archived_of(&every);
        }
        self.still_running(os, adapters, &mut model, now);
        model
    }

    /// 0.5.16: the processes answering on a port picked for them, by the
    /// resource collector's last look (a server is told by one).
    pub fn listening(&mut self, pids: HashSet<u32>) {
        self.listening = pids;
    }

    /// 0.5.16: what each open session between turns left running, read
    /// every [`ALIVE_EVERY`], and at once for one whose turn just ended (it
    /// never reads idle first). A process several sessions share (an app's
    /// server) says nothing of any one of them. Nothing is read while every
    /// session works or none is open.
    fn still_running(
        &mut self,
        os: &dyn Os,
        adapters: &[(String, SharedAdapter)],
        model: &mut LiveModel,
        now: Instant,
    ) {
        let mut sessions: HashMap<u32, usize> = HashMap::new();
        for place in model.entries.iter().flat_map(|entry| &entry.places) {
            *sessions.entry(place.pid).or_default() += 1;
        }
        let quiet = |entry: &LiveEntry| entry.state != Some(State::Working);
        let own: Vec<(u32, Option<i64>)> = model
            .entries
            .iter()
            .filter(|entry| quiet(entry))
            .flat_map(|entry| &entry.places)
            .filter(|place| sessions.get(&place.pid) == Some(&1))
            .map(|place| (place.pid, place.start))
            .collect();
        self.still.retain(|key, _| own.contains(key));
        if own.is_empty() {
            return;
        }
        // A turn that just ended can have started something since the table
        // was last read: that one look reads it again.
        let just_ended = own.iter().any(|key| !self.still.contains_key(key));
        if just_ended || due(self.still_at, ALIVE_EVERY, now) {
            let recent = if just_ended {
                Duration::ZERO
            } else {
                ALIVE_EVERY
            };
            self.still_at = Some(now);
            let pids: Vec<u32> = own.iter().map(|(pid, _)| *pid).collect();
            let table = os.under(&pids, recent);
            let others: HashSet<u32> = sessions.into_keys().collect();
            let now_secs = crate::commands::now_millis() / 1000;
            self.still.clear();
            for entry in model.entries.iter().filter(|entry| quiet(entry)) {
                let adapter = adapters.iter().find(|(id, _)| *id == entry.tool);
                for place in &entry.places {
                    let key = (place.pid, place.start);
                    if !own.contains(&key) {
                        continue;
                    }
                    // The table's process is the session's, not a reused pid.
                    let same = table
                        .get(&place.pid)
                        .is_some_and(|process| same_start(place.start, process.start));
                    let found = adapter
                        .filter(|_| same)
                        .map(|(_, adapter)| {
                            super::still_running::read(
                                &table,
                                place.pid,
                                adapter.as_ref(),
                                &others,
                                &self.listening,
                                now_secs,
                            )
                        })
                        .unwrap_or_default();
                    self.still.insert(key, found);
                }
            }
        }
        for entry in model.entries.iter_mut().filter(|entry| quiet(entry)) {
            for place in &entry.places {
                if let Some(found) = self.still.get(&(place.pid, place.start)) {
                    entry.still = entry.still.and(*found);
                }
            }
        }
    }

    /// The Apps the user has (desktop profiles, running or not) whose
    /// records are read for who started whom; a changed set reads again.
    pub fn remember(&mut self, places: Vec<(String, PathBuf)>) {
        if self.remembered != places {
            self.remembered = places;
            self.remembered_last = None;
        }
    }

    /// The remembered profiles' records, read again only when the running
    /// apps' records were (their folders' events, or the fallback), so a
    /// quiet tick reads nothing.
    fn remembered_sessions(&mut self, adapters: &[(String, SharedAdapter)]) -> Vec<AppEntry> {
        if let Some((at, last)) = &self.remembered_last
            && *at == self.app_listings
        {
            return last.clone();
        }
        let mut out = Vec::new();
        let mut listed: HashSet<PathBuf> = HashSet::new();
        for (app_id, instance) in &self.remembered {
            for (tool, adapter) in adapters {
                if !adapter.host_apps().iter().any(|app| app.id == *app_id) {
                    continue;
                }
                for path in adapter.app_session_files(instance) {
                    if let Some(session) = cached(&mut self.remembered_files, &path, |p| {
                        adapter.read_app_session(p)
                    }) {
                        out.push((tool.clone(), instance.clone(), session));
                    }
                    listed.insert(path);
                }
            }
        }
        self.remembered_files
            .retain(|path, _| listed.contains(path));
        self.remembered_last = Some((self.app_listings, out.clone()));
        out
    }

    /// AJ-E2101 R5: the per-session files, listed only when [`Self::lists_now`],
    /// else the last listing's; each listing watches the folders it found
    /// them in.
    fn watched_session_files(
        &mut self,
        adapters: &[(String, SharedAdapter)],
        profiles: &[Profile],
        now: Instant,
    ) -> Vec<(Profile, LiveSession)> {
        if !self.lists_now(profiles, now) {
            return self
                .events
                .as_ref()
                .map(|events| events.last.clone())
                .unwrap_or_default();
        }
        if let Some(events) = self.events.as_ref() {
            events
                .changed
                .store(false, std::sync::atomic::Ordering::SeqCst);
        }
        let sessions = self.session_files(adapters, profiles);
        let folders: std::collections::BTreeSet<PathBuf> = self
            .pid_files
            .keys()
            .filter_map(|path| path.parent())
            // The folder as the system names it (a watch on a path behind
            // a link, such as macOS's /var, hears nothing).
            .map(|folder| std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf()))
            .collect();
        if let Some(events) = self.events.as_mut() {
            events.wake.watch(&folders);
            events.listed_at = Some(now);
            events.profiles = profiles.to_vec();
            events.last.clone_from(&sessions);
        }
        sessions
    }

    /// The per-session files: listed, and read when changed.
    fn session_files(
        &mut self,
        adapters: &[(String, SharedAdapter)],
        profiles: &[Profile],
    ) -> Vec<(Profile, LiveSession)> {
        let mut sessions = Vec::new();
        let mut listed: HashSet<PathBuf> = HashSet::new();
        for profile in profiles {
            let Some((_, adapter)) = adapters.iter().find(|(id, _)| *id == profile.tool) else {
                continue;
            };
            for path in adapter.live_session_files(&profile.dir) {
                if let Some(session) =
                    cached(&mut self.pid_files, &path, |p| adapter.read_live_session(p))
                {
                    sessions.push((profile.clone(), session));
                }
                listed.insert(path);
            }
        }
        self.pid_files.retain(|path, _| listed.contains(path));
        sessions
    }

    /// New pids are read with their parent chains, pid by pid; known ones
    /// every few seconds (gone ones leave, reused ones change).
    fn refresh_pids(&mut self, os: &dyn Os, sessions: &[(Profile, LiveSession)], now: Instant) {
        let missing: Vec<u32> = sessions
            .iter()
            .filter_map(|(_, session)| session.pid)
            .filter(|pid| !self.table.contains_key(pid))
            .collect();
        for pid in missing {
            fill_chain(&mut self.table, pid, os);
        }
        if !due(self.alive_at, ALIVE_EVERY, now) {
            return;
        }
        self.alive_at = Some(now);
        let mut pids: Vec<u32> = sessions
            .iter()
            .filter_map(|(_, session)| session.pid)
            .collect();
        pids.extend(self.held.keys().map(|(pid, _)| *pid));
        pids.sort_unstable();
        pids.dedup();
        let fresh = os.some(&pids);
        for pid in pids {
            match fresh.get(&pid) {
                Some(process) => {
                    self.table.insert(pid, process.clone());
                }
                None => {
                    self.table.remove(&pid);
                }
            }
        }
    }

    /// The apps' own session state, for each running instance. With file
    /// events on, listed only when an event named one of their record
    /// folders, the running instances changed, or [`APP_LIST_FALLBACK`]
    /// passed; else the last listing's.
    fn app_sessions(
        &mut self,
        adapters: &[(String, SharedAdapter)],
        hosts: &HostRegistry,
        home: &Path,
        now: Instant,
    ) -> Vec<AppEntry> {
        let instances = running_instances(&self.table, hosts, home);
        if let Some(events) = self.app_events.as_ref()
            && !events.changed.load(std::sync::atomic::Ordering::SeqCst)
            && events.instances == instances
            && !due(events.listed_at, APP_LIST_FALLBACK, now)
        {
            return events.last.clone();
        }
        if let Some(events) = self.app_events.as_ref() {
            events
                .changed
                .store(false, std::sync::atomic::Ordering::SeqCst);
        }
        self.app_listings += 1;
        let mut out = Vec::new();
        let mut listed: HashSet<PathBuf> = HashSet::new();
        for (app_id, instance) in instances.clone() {
            for (tool, adapter) in adapters {
                if !adapter.host_apps().iter().any(|app| app.id == app_id) {
                    continue;
                }
                for path in adapter.app_session_files(&instance) {
                    if let Some(session) =
                        cached(&mut self.app_files, &path, |p| adapter.read_app_session(p))
                    {
                        out.push((tool.clone(), instance.clone(), session));
                    }
                    listed.insert(path);
                }
            }
        }
        self.app_files.retain(|path, _| listed.contains(path));
        if let Some(events) = self.app_events.as_mut() {
            // Each record's folder, and the two above it, so a new account
            // or organisation folder is heard too; and each instance's
            // records root (its adapter's), for its first.
            let mut folders: std::collections::BTreeSet<PathBuf> = listed
                .iter()
                .flat_map(|path| path.ancestors().skip(1).take(3))
                .map(Path::to_path_buf)
                .collect();
            folders.extend(
                instances
                    .iter()
                    .flat_map(|(app_id, instance)| {
                        adapters
                            .iter()
                            .filter(|(_, adapter)| {
                                adapter.host_apps().iter().any(|app| app.id == *app_id)
                            })
                            .filter_map(|(_, adapter)| adapter.app_session_root(instance))
                    })
                    .filter(|root| root.is_dir()),
            );
            let folders = folders
                .into_iter()
                .map(|folder| std::fs::canonicalize(&folder).unwrap_or(folder))
                .collect();
            events.wake.watch(&folders);
            events.listed_at = Some(now);
            events.instances = instances;
            events.last.clone_from(&out);
        }
        out
    }
}

/// Adds `pid` and its missing ancestors to `table`, one read each.
fn fill_chain(table: &mut Table, pid: u32, os: &dyn Os) {
    let mut next = Some(pid);
    for _ in 0..64 {
        let Some(at) = next else { break };
        if at <= 1 {
            break;
        }
        if let std::collections::hash_map::Entry::Vacant(slot) = table.entry(at) {
            let Some(found) = os.some(&[at]).remove(&at) else {
                break;
            };
            slot.insert(found);
        }
        next = table.get(&at).and_then(|process| process.ppid);
    }
}

/// What session servers (and session processes no pid file explains)
/// hold open, and which conversation an unexplained one resumes.
fn held(
    os: &dyn Os,
    table: &Table,
    adapters: &[(String, SharedAdapter)],
    profiles: &[Profile],
    explained: &HashSet<u32>,
) -> Held {
    let mut out = Held::new();
    let mut asked = 0;
    let mut candidates: Vec<&Proc> = table.values().collect();
    candidates.sort_by_key(|process| process.pid);
    for process in candidates {
        if explained.contains(&process.pid) {
            continue;
        }
        let exe = process.exe.as_deref();
        for (tool, adapter) in adapters {
            let server = adapter.is_session_server(exe, &process.args);
            let session = if server {
                None
            } else {
                match adapter.session_process(exe, &process.args) {
                    Some(session) => Some(session),
                    None => continue,
                }
            };
            // A session started by another of its tool's processes is that
            // one's (a launcher, a shim): only the outermost counts.
            if session.is_some()
                && process
                    .ppid
                    .and_then(|ppid| table.get(&ppid))
                    .is_some_and(|parent| {
                        adapter
                            .session_process(parent.exe.as_deref(), &parent.args)
                            .is_some()
                    })
            {
                break;
            }
            let mut ids: Vec<HeldSession> = Vec::new();
            if asked < HELD_MAX
                && let Some(open) = os.open_files(process.pid)
            {
                asked += 1;
                for profile in profiles.iter().filter(|profile| profile.tool == *tool) {
                    for id in adapter.held_sessions(&profile.dir, &open) {
                        ids.push((tool.clone(), Some(profile.dir.clone()), id));
                    }
                }
            }
            if ids.is_empty()
                && let Some(id) = session.and_then(|session| session.resumes)
            {
                ids.push((tool.clone(), None, id));
            }
            if !ids.is_empty() {
                out.entry((process.pid, process.start))
                    .or_default()
                    .extend(ids);
            }
            break;
        }
    }
    out
}

/// How much a recorded status says, to merge two places' statuses.
fn status_rank(status: LiveStatus) -> u8 {
    match status {
        LiveStatus::Waiting => 3,
        LiveStatus::Busy => 2,
        LiveStatus::Idle => 1,
        LiveStatus::Unknown => 0,
    }
}

/// The model from what was found.
fn build(
    table: &Table,
    hosts: &HostRegistry,
    home: &Path,
    found: Vec<Found>,
    held: &Held,
    app_sessions: &[AppEntry],
) -> LiveModel {
    type Key = (String, Option<String>, String);
    let mut entries: BTreeMap<Key, LiveEntry> = BTreeMap::new();
    let mut pid_dirs = BTreeMap::new();
    let mut status_of: HashMap<Key, LiveStatus> = HashMap::new();
    for found in found {
        pid_dirs.insert(found.pid, found.profile.dir.clone());
        let at = (found.profile.dir.as_path(), &found.session);
        let host = session_host(found.pid, at, table, hosts, home);
        // The app's own record of this session: in the instance the
        // process runs in, by the app's id for it.
        let app = found.session.host_session_id.as_ref().and_then(|host_id| {
            app_sessions.iter().find(|(tool, instance, app)| {
                *tool == found.profile.tool
                    && app.host_session_id == *host_id
                    && host
                        .as_ref()
                        .and_then(|host| host.instance_dir.as_ref())
                        .is_none_or(|dir| dir == instance)
            })
        });
        let key = (
            found.profile.tool.clone(),
            found.profile.account_id.clone(),
            found.session.session_id.clone(),
        );
        // Open in two places: the one that says most wins (waiting on the
        // user, then busy, then idle).
        let status = status_of.entry(key.clone()).or_default();
        if status_rank(found.session.status) > status_rank(*status) {
            *status = found.session.status;
        }
        let entry = entries.entry(key).or_insert_with(|| LiveEntry {
            tool: found.profile.tool.clone(),
            account_id: found.profile.account_id.clone(),
            session_id: found.session.session_id.clone(),
            places: Vec::new(),
            state: None,
            probably: false,
            viewed_ms: None,
            app_title: None,
            background: found.session.background,
            still: crate::features::conversations::still_running::StillRunning::default(),
        });
        entry.background &= found.session.background;
        if let Some((_, _, app)) = app {
            entry.viewed_ms = entry.viewed_ms.max(app.last_focused_ms);
            entry.app_title = entry.app_title.take().or_else(|| app.title.clone());
            entry.state = state_of(*status, app.outcome);
        } else if entry.state.is_none() || status_rank(*status) >= status_rank(LiveStatus::Busy) {
            entry.state = state_of(*status, None);
        }
        entry.places.push(place_of(found, host, app));
    }
    for ((pid, start), ids) in held {
        for (tool, profile, id) in ids {
            let key = (tool.clone(), None, id.clone());
            let entry = entries.entry(key).or_insert_with(|| LiveEntry {
                tool: tool.clone(),
                account_id: None,
                session_id: id.clone(),
                places: Vec::new(),
                state: None,
                ..LiveEntry::default()
            });
            if !entry.places.iter().any(|place| place.pid == *pid) {
                entry.places.push(Place {
                    pid: *pid,
                    start: *start,
                    host: host_of(*pid, table, hosts, home),
                    profile: profile.clone(),
                    app_session: None,
                });
            }
        }
    }
    let mut entries: Vec<LiveEntry> = entries.into_values().collect();
    for entry in &mut entries {
        entry.places.sort_by_key(|place| place.pid);
    }
    let open: HashSet<(&str, &str)> = entries
        .iter()
        .map(|entry| (entry.tool.as_str(), entry.session_id.as_str()))
        .collect();
    let mut inactive: Vec<(String, String)> = app_sessions
        .iter()
        .filter(|(_, _, app)| !app.archived)
        .filter_map(|(tool, _, app)| {
            let id = app.session_id.as_deref()?;
            (!open.contains(&(tool.as_str(), id))).then(|| (tool.clone(), id.to_owned()))
        })
        .collect();
    inactive.sort();
    inactive.dedup();
    LiveModel {
        entries,
        inactive,
        pid_dirs,
        started: started_links(app_sessions),
        archived: archived_of(app_sessions),
    }
}

/// The sessions their app archived, `(tool, id)`, sorted, each once.
fn archived_of(app_sessions: &[AppEntry]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = app_sessions
        .iter()
        .filter(|(_, _, app)| app.archived)
        .filter_map(|(tool, _, app)| Some((tool.clone(), app.session_id.clone()?)))
        .collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests;
