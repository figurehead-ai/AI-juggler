//! 0.5.6 finding 6: the processes no session's tree holds any more, picked
//! up again. A dev server a session started keeps running when the
//! session's own process ends (it is handed to `launchd`), and after AI
//! Juggler restarts nothing in a tree leads to it. Each tick, the ones
//! worth tracking are found again here and listed under "Outside a
//! session":
//! - **every outsized process** ([`super::outsized`]), whoever started it;
//! - **a port holder left on its own** (nothing above it but `launchd`: no
//!   app, no terminal, no `tmux`) that belongs to a session or project.
//!
//! Whose it is, in order of certainty:
//! 1. **Ancestry**: its parent chain reaches a process a session is known to
//!    have run (a spawn-ledger row, a sighting, a live session's own
//!    process). Certain; a process of another app's session is then
//!    sighted under that session, so the leftover rules (D-41b) and every
//!    later restart know it too.
//! 2. **Folder**: its working folder is under a known project's root (the
//!    deepest one); the session whose folder holds it most closely is
//!    named as the likely one. Never certain, and said so.
//! 3. Neither: listed (when outsized) as "No session AI Juggler knows".
//!
//! Reads: the tick's own process table (parents, names, start times), and,
//! once per process found, its working folder and whether it is this
//! user's. Never its environment (D-37), never its command line beyond the
//! table's.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use juggler_supervisor::ProcessFacts;

use super::model::Live;
use super::outsized::Outsized;

/// Whose a process is, as its parent chain says.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Owner {
    /// A session AI Juggler started.
    Ours {
        /// Its id.
        session_id: String,
    },
    /// A session another app runs.
    Theirs {
        /// Its tool.
        tool: String,
        /// The tool's id for it.
        session_id: String,
        /// The app it runs in, when known.
        app: Option<String>,
    },
}

impl Owner {
    /// The session's node key in the graph.
    #[must_use]
    pub fn key(&self) -> String {
        match self {
            Self::Ours { session_id } => format!("s:ours:{session_id}"),
            Self::Theirs {
                tool, session_id, ..
            } => format!("s:theirs:{tool}:{session_id}"),
        }
    }
}

/// How a process outside a session was tied to one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Likely {
    /// Its parent chain reaches the session's process: certain.
    Ancestry,
    /// It runs in the session's or project's folder: likely, not certain.
    Folder,
    /// Nothing ties it to a session.
    Unknown,
}

/// A session a process may belong to, with its folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionPlace {
    /// Its node key (`s:ours:<id>`, `s:theirs:<tool>:<id>`).
    pub key: String,
    /// Its id.
    pub session_id: String,
    /// Its tool.
    pub tool: String,
    /// AI Juggler started it.
    pub ours: bool,
    /// Its title.
    pub title: String,
    /// Its folder, when known.
    pub folder: Option<PathBuf>,
    /// Its project, when known.
    pub project_id: Option<String>,
    /// Its own process still runs.
    pub alive: bool,
}

/// A known project.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectPlace {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its root folder.
    pub root: PathBuf,
}

/// One process outside every session's tree, as the graph lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Stray {
    /// How it is now.
    pub live: Live,
    /// Its executable's path (else its name).
    pub exe: String,
    /// Its command line, when the table holds it (role words only).
    pub cmd: String,
    /// This user's (`None`: can't tell).
    pub owned: Option<bool>,
    /// How it was tied to a session.
    pub likely: Likely,
    /// The session its parent chain reaches, when it does.
    pub owner: Option<Owner>,
    /// The session it belongs to, or likely belongs to.
    pub session: Option<SessionPlace>,
    /// The project whose folder it runs in.
    pub project: Option<ProjectPlace>,
}

/// What the stop sheet checks a process outside a session against: the
/// graph's identity of it (in place of a sighting), and whether another
/// app's session it belongs to still runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutsideIdentity {
    /// Its pid.
    pub pid: u32,
    /// Its start time, epoch seconds.
    pub start_time: i64,
    /// Its program's name.
    pub exe_name: String,
    /// The session it is tied to, when it is (its tool's id for it).
    pub session_id: String,
    /// That session's tool.
    pub tool: String,
    /// Its parent when listed.
    pub parent_pid: Option<u32>,
    /// Another app's session its chain reaches still runs (D-41b: no stop).
    pub their_session_runs: bool,
}

impl OutsideIdentity {
    /// Of a process the graph lists outside every session.
    #[must_use]
    pub fn of(stray: &Stray) -> Self {
        Self {
            pid: stray.live.pid,
            start_time: stray.live.start_time,
            exe_name: super::roles::program_name(&stray.exe).to_owned(),
            session_id: stray
                .session
                .as_ref()
                .map(|session| session.session_id.clone())
                .unwrap_or_default(),
            tool: stray
                .session
                .as_ref()
                .map(|session| session.tool.clone())
                .unwrap_or_default(),
            parent_pid: stray.live.parent_pid,
            their_session_runs: matches!(stray.owner, Some(Owner::Theirs { .. }))
                && stray.session.as_ref().is_some_and(|session| session.alive),
        }
    }

    /// As a sighting, for the stop sheet's identity legs (this boot's;
    /// never stored).
    #[must_use]
    pub fn identity(&self, boot_id: &str) -> juggler_core::storage::Sighting {
        juggler_core::storage::Sighting {
            pid: self.pid,
            start_time: self.start_time,
            boot_id: boot_id.to_owned(),
            exe_name: self.exe_name.clone(),
            cmd_hash: String::new(),
            tool: self.tool.clone(),
            session_id: self.session_id.clone(),
            app: None,
            session_root: false,
            parent_pid: self.parent_pid,
            first_seen: 0,
            last_seen: 0,
        }
    }
}

/// Why a process outside a session isn't offered for stopping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// AI Juggler itself, or launchd.
    Own,
    /// A zombie.
    Zombie,
    /// Not this user's, or can't tell.
    NotMine,
    /// A program of macOS itself.
    System,
    /// Inside an app: quit the app.
    App,
    /// Its session (another app's) still runs: D-41b.
    SessionRuns,
}

impl Blocked {
    /// The Processes page's words (a row's "why not").
    #[must_use]
    pub const fn never(self) -> &'static str {
        use super::model::never;
        match self {
            Self::Own => never::OWN,
            Self::Zombie => never::ZOMBIE,
            Self::NotMine => never::NOT_MINE,
            Self::System => never::SYSTEM,
            Self::App => never::APP_ITSELF,
            Self::SessionRuns => never::SESSION_RUNS,
        }
    }

    /// The stop sheet's words.
    #[must_use]
    pub const fn refusal(self) -> &'static str {
        use super::stop::refusal;
        match self {
            Self::Own => refusal::OWN,
            Self::Zombie => refusal::ZOMBIE,
            Self::NotMine => refusal::NOT_MINE,
            Self::System => refusal::SYSTEM,
            Self::App => refusal::APP,
            Self::SessionRuns => refusal::SESSION_RUNS,
        }
    }
}

/// A program of macOS itself (never stopped, never counted).
#[must_use]
pub fn system_program(exe: &str) -> bool {
    [
        "/System/",
        "/usr/libexec/",
        "/usr/sbin/",
        "/usr/bin/",
        "/sbin/",
        "/bin/",
        "/Library/Apple/",
    ]
    .iter()
    .any(|prefix| exe.starts_with(prefix))
}

/// Inside an app's bundle (a framework's interpreter isn't one).
#[must_use]
pub fn in_app(exe: &str) -> bool {
    crate::features::conversations::places::outer_bundle(Path::new(exe)).is_some()
}

/// Whether a process outside a session may be stopped, and if not, why.
/// The same legs as the stop sheet's check, in its order.
#[must_use]
pub fn blocked(
    pid: u32,
    exe: &str,
    owned: Option<bool>,
    zombie: bool,
    their_session_runs: bool,
    own_pid: u32,
) -> Option<Blocked> {
    let program = super::roles::program_name(exe);
    if pid <= 1 || pid == own_pid || program == juggler_agentbridge::wire::PROGRAM {
        return Some(Blocked::Own);
    }
    if owned != Some(true) {
        return Some(Blocked::NotMine);
    }
    if system_program(exe) {
        return Some(Blocked::System);
    }
    if in_app(exe) {
        return Some(Blocked::App);
    }
    if zombie {
        return Some(Blocked::Zombie);
    }
    their_session_runs.then_some(Blocked::SessionRuns)
}

/// The session a process's parent chain reaches (itself first), when it
/// reaches one `known` holds by `(pid, start)`.
#[must_use]
pub(crate) fn ancestry(
    pid: u32,
    facts: &HashMap<u32, ProcessFacts>,
    known: &HashMap<(u32, i64), Owner>,
) -> Option<Owner> {
    let mut cursor = pid;
    for _ in 0..64 {
        let fact = facts.get(&cursor)?;
        if let Some(owner) = known.get(&(cursor, fact.start_time)) {
            return Some(owner.clone());
        }
        match fact.ppid {
            Some(parent) if parent > 1 => cursor = parent,
            _ => return None,
        }
    }
    None
}

/// Programs that keep processes running on purpose after their terminal
/// closes: what runs under them isn't left behind.
const KEEPERS: [&str; 5] = ["tmux", "screen", "zellij", "abduco", "dtach"];

/// Left on its own: nothing above it but `launchd` (no app, no terminal,
/// no `tmux`). A process under an app or a terminal that still runs is
/// that app's or that terminal's.
#[must_use]
pub(crate) fn on_its_own(pid: u32, facts: &HashMap<u32, ProcessFacts>) -> bool {
    let mut cursor = pid;
    for _ in 0..64 {
        let Some(fact) = facts.get(&cursor) else {
            return false;
        };
        let name = fact.name.to_lowercase();
        if KEEPERS
            .iter()
            .any(|keeper| name == *keeper || name.starts_with(&format!("{keeper}:")))
        {
            return false;
        }
        match fact.ppid {
            Some(parent) if parent > 1 => cursor = parent,
            // The top: a process `launchd` holds. An app's is the app's.
            _ => return !fact.exe.as_deref().is_some_and(in_app),
        }
    }
    false
}

/// The project whose root holds `cwd` most closely, and the session whose
/// folder does (live ones first, then by key: the same answer every tick).
#[must_use]
pub fn by_folder(
    cwd: &Path,
    projects: &[ProjectPlace],
    sessions: &[SessionPlace],
) -> (Option<ProjectPlace>, Option<SessionPlace>) {
    let project = projects
        .iter()
        .filter(|project| !project.root.as_os_str().is_empty() && cwd.starts_with(&project.root))
        .max_by_key(|project| project.root.components().count())
        .cloned();
    let session = sessions
        .iter()
        .filter(|session| {
            session
                .folder
                .as_ref()
                .is_some_and(|folder| !folder.as_os_str().is_empty() && cwd.starts_with(folder))
        })
        .max_by(|a, b| {
            let depth = |s: &SessionPlace| s.folder.as_ref().map_or(0, |f| f.components().count());
            depth(a)
                .cmp(&depth(b))
                .then(a.alive.cmp(&b.alive))
                .then(b.key.cmp(&a.key))
        })
        .cloned();
    // A session in another project's folder isn't this one's.
    let session = session.filter(|session| {
        project.as_ref().is_none_or(|project| {
            session.folder.as_ref().is_some_and(|folder| {
                folder.starts_with(&project.root) || project.root.starts_with(folder)
            })
        })
    });
    (project, session)
}

/// What is read once per process found (its identity, its folder and
/// whose it is), kept while it runs.
#[derive(Debug, Default)]
pub struct Probes {
    seen: HashMap<(u32, i64), (Option<PathBuf>, Option<bool>)>,
}

impl Probes {
    fn get(
        &mut self,
        identity: (u32, i64),
        want_cwd: bool,
        read_cwd: &dyn Fn(u32) -> Option<(i64, PathBuf)>,
        mine: &dyn Fn(u32) -> Option<bool>,
    ) -> (Option<PathBuf>, Option<bool>) {
        let entry = self.seen.entry(identity).or_insert_with(|| {
            let owned = mine(identity.0);
            let cwd = (want_cwd && owned == Some(true))
                .then(|| read_cwd(identity.0))
                .flatten()
                .filter(|(start, _)| *start == identity.1)
                .map(|(_, cwd)| cwd);
            (cwd, owned)
        });
        entry.clone()
    }

    /// How many processes it holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.seen.len()
    }

    /// None held.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.seen.is_empty()
    }
}

/// What the tick knows, for [`strays`].
pub struct World<'a> {
    /// Every process now, by pid (the tick's table).
    pub facts: &'a HashMap<u32, ProcessFacts>,
    /// The pids a session's tree (or a leftover) already lists.
    pub held: &'a HashSet<u32>,
    /// Listening ports by pid.
    pub ports: &'a HashMap<u32, Vec<u16>>,
    /// The outsized processes.
    pub outsized: &'a HashMap<(u32, i64), Outsized>,
    /// The processes sessions are known to have run, by `(pid, start)`.
    pub known: &'a HashMap<(u32, i64), Owner>,
    /// The sessions, with their folders.
    pub sessions: &'a [SessionPlace],
    /// The projects.
    pub projects: &'a [ProjectPlace],
    /// Program and command line by pid, when the table holds them.
    pub commands: &'a HashMap<u32, (String, String)>,
    /// AI Juggler's own pid.
    pub own_pid: u32,
}

/// The processes outside every session's tree worth listing (see the
/// module's words), each with whose it is. `probes` keeps each one's
/// folder and owner between ticks; `read_cwd` and `mine` read them.
#[must_use]
pub fn strays(
    world: &World<'_>,
    probes: &mut Probes,
    read_cwd: &dyn Fn(u32) -> Option<(i64, PathBuf)>,
    mine: &dyn Fn(u32) -> Option<bool>,
) -> Vec<Stray> {
    let mut candidates: Vec<u32> = world
        .outsized
        .keys()
        .map(|(pid, _)| *pid)
        .chain(world.ports.keys().copied())
        .filter(|pid| *pid > 1 && *pid != world.own_pid && !world.held.contains(pid))
        .collect();
    candidates.sort_unstable();
    candidates.dedup();
    let mut out = Vec::new();
    let mut kept: HashSet<(u32, i64)> = HashSet::new();
    for pid in candidates {
        let Some(fact) = world.facts.get(&pid) else {
            continue;
        };
        let identity = (pid, fact.start_time);
        let outsized = world.outsized.contains_key(&identity);
        let (exe, cmd) = world.commands.get(&pid).cloned().unwrap_or_else(|| {
            (
                fact.exe.clone().unwrap_or_else(|| fact.name.clone()),
                String::new(),
            )
        });
        let exe = fact.exe.clone().unwrap_or(exe);
        let owner = ancestry(pid, world.facts, world.known);
        // A port holder is picked up only when it is on its own (or its
        // chain names its session); an app's, a terminal's or a system
        // service's listener isn't a session's.
        if !outsized && owner.is_none() && (in_app(&exe) || !on_its_own(pid, world.facts)) {
            continue;
        }
        let want_cwd = owner.is_none() && !system_program(&exe) && !in_app(&exe);
        kept.insert(identity);
        let (folder, yours) = probes.get(identity, want_cwd, read_cwd, mine);
        let (project, likely_session) = folder
            .as_deref()
            .map(|cwd| by_folder(cwd, world.projects, world.sessions))
            .unwrap_or_default();
        let (likely, session) = match &owner {
            Some(owner) => (
                Likely::Ancestry,
                world
                    .sessions
                    .iter()
                    .find(|session| session.key == owner.key())
                    .cloned(),
            ),
            None if project.is_some() || likely_session.is_some() => {
                (Likely::Folder, likely_session)
            }
            None => (Likely::Unknown, None),
        };
        if !outsized && likely == Likely::Unknown {
            continue; // a port holder nothing ties to a session
        }
        let project = project.or_else(|| {
            let id = session.as_ref()?.project_id.as_ref()?;
            world
                .projects
                .iter()
                .find(|project| &project.id == id)
                .cloned()
        });
        out.push(Stray {
            live: Live {
                pid,
                start_time: fact.start_time,
                parent_pid: fact.ppid,
                name: fact.name.clone(),
                cpu_pct: None,
                rss_bytes: fact.rss_bytes,
                cpu_time_ms: fact.cpu_time_ms,
                zombie: fact.zombie,
            },
            exe,
            cmd,
            owned: yours,
            likely,
            owner,
            session,
            project,
        });
    }
    probes.seen.retain(|identity, _| kept.contains(identity));
    out
}

/// This user's process (`None` where the system can't say): the kernel
/// gives a process's task record only to its own user.
#[must_use]
pub fn mine(pid: u32) -> Option<bool> {
    if cfg!(target_os = "macos") {
        Some(juggler_proc_list::task(pid).is_some())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(ppid: u32, start: i64, name: &str, exe: Option<&str>) -> ProcessFacts {
        ProcessFacts {
            ppid: Some(ppid),
            name: name.into(),
            start_time: start,
            exe: exe.map(str::to_owned),
            ..ProcessFacts::default()
        }
    }

    /// A dev server four levels under a shell that `launchd` holds now
    /// (its session's process ended), as `next dev` under `turbo` leaves it.
    fn orphaned_chain() -> HashMap<u32, ProcessFacts> {
        HashMap::from([
            (1, fact(0, 1, "launchd", Some("/sbin/launchd"))),
            (500, fact(1, 100, "bash", Some("/bin/bash"))),
            (501, fact(500, 101, "node", Some("/opt/tools/node"))),
            (
                502,
                fact(501, 102, "turbo", Some("/work/web/node_modules/turbo")),
            ),
            (503, fact(502, 103, "next-server", Some("/opt/tools/node"))),
        ])
    }

    #[test]
    fn the_chain_reaches_a_sighted_process_of_a_session() {
        let facts = orphaned_chain();
        let owner = Owner::Theirs {
            tool: "tool-a".into(),
            session_id: "conv-1".into(),
            app: Some("An app".into()),
        };
        let known = HashMap::from([((500, 100), owner.clone())]);
        assert_eq!(ancestry(503, &facts, &known), Some(owner));
        // A reused pid (another start time) is not the sighted one.
        let reused = HashMap::from([(
            (500, 99),
            Owner::Ours {
                session_id: "s".into(),
            },
        )]);
        assert_eq!(ancestry(503, &facts, &reused), None);
        assert_eq!(ancestry(503, &facts, &HashMap::new()), None);
    }

    #[test]
    fn on_its_own_means_nothing_but_launchd_above_it() {
        let mut facts = orphaned_chain();
        assert!(on_its_own(503, &facts));
        // Under a terminal app: the terminal's.
        facts.insert(500, fact(400, 100, "zsh", Some("/bin/zsh")));
        facts.insert(
            400,
            fact(
                1,
                90,
                "Terminal",
                Some("/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal"),
            ),
        );
        assert!(!on_its_own(503, &facts));
        // Under tmux: kept running on purpose.
        facts.insert(400, fact(1, 90, "tmux", Some("/opt/tools/tmux")));
        assert!(!on_its_own(503, &facts));
    }

    fn project(id: &str, root: &str) -> ProjectPlace {
        ProjectPlace {
            id: id.into(),
            name: id.into(),
            root: root.into(),
        }
    }

    fn place(key: &str, folder: &str, alive: bool) -> SessionPlace {
        SessionPlace {
            key: key.into(),
            folder: Some(folder.into()),
            alive,
            ..SessionPlace::default()
        }
    }

    #[test]
    fn the_folder_names_the_deepest_project_and_closest_session() {
        let projects = [
            project("mono", "/work/mono"),
            project("web", "/work/mono/apps/web"),
            project("other", "/work/other"),
        ];
        let sessions = [
            place("s:ours:a", "/work/mono", false),
            place("s:theirs:t:b", "/work/mono", true),
            place("s:ours:c", "/work/other", true),
        ];
        let (found, session) =
            by_folder(Path::new("/work/mono/apps/web/.next"), &projects, &sessions);
        assert_eq!(found.map(|p| p.id), Some("web".into()));
        assert_eq!(
            session.map(|s| s.key),
            Some("s:theirs:t:b".into()),
            "the live one of two"
        );
        let (none, nobody) = by_folder(Path::new("/elsewhere"), &projects, &sessions);
        assert!(none.is_none() && nobody.is_none());
    }

    #[test]
    fn a_stop_is_blocked_on_every_unsafe_leg() {
        let ok = |exe: &str| blocked(4242, exe, Some(true), false, false, 99);
        assert_eq!(ok("/opt/tools/node"), None);
        assert_eq!(
            blocked(99, "/opt/tools/node", Some(true), false, false, 99),
            Some(Blocked::Own)
        );
        assert_eq!(
            blocked(1, "/sbin/launchd", Some(true), false, false, 99),
            Some(Blocked::Own)
        );
        assert_eq!(
            blocked(4242, "/opt/tools/node", Some(false), false, false, 99),
            Some(Blocked::NotMine)
        );
        assert_eq!(
            blocked(4242, "/opt/tools/node", None, false, false, 99),
            Some(Blocked::NotMine)
        );
        assert_eq!(
            ok(
                "/System/Library/Frameworks/Virtualization.framework/Versions/A/XPCServices/vm.xpc/Contents/MacOS/vm"
            ),
            Some(Blocked::System)
        );
        assert_eq!(
            ok("/Applications/A Browser.app/Contents/MacOS/helper"),
            Some(Blocked::App)
        );
        assert_eq!(
            blocked(4242, "/opt/tools/node", Some(true), true, false, 99),
            Some(Blocked::Zombie)
        );
        assert_eq!(
            blocked(4242, "/opt/tools/node", Some(true), false, true, 99),
            Some(Blocked::SessionRuns)
        );
    }

    #[test]
    fn strays_are_outsized_ones_and_port_holders_a_session_or_project_owns() {
        let mut facts = orphaned_chain();
        facts.get_mut(&503).unwrap().rss_bytes = 27 << 30;
        // A port holder under a terminal: the user's, not picked up.
        facts.insert(600, fact(601, 200, "node", Some("/opt/tools/node")));
        facts.insert(
            601,
            fact(
                1,
                199,
                "Terminal",
                Some("/Applications/T.app/Contents/MacOS/T"),
            ),
        );
        // A port holder on its own in no project: not picked up.
        facts.insert(700, fact(1, 300, "ollama", Some("/opt/tools/ollama")));
        // A port holder on its own in a project's folder: picked up.
        facts.insert(800, fact(1, 400, "node", Some("/opt/tools/node")));
        let outsized = HashMap::from([(
            (503, 103),
            Outsized {
                rss_bytes: 27 << 30,
                ..Outsized::default()
            },
        )]);
        let ports = HashMap::from([
            (503, vec![47300]),
            (600, vec![3000]),
            (700, vec![11434]),
            (800, vec![5173]),
        ]);
        let projects = [project("web", "/work/web")];
        let sessions = [place("s:theirs:t:conv-1", "/work/web", true)];
        let world = World {
            facts: &facts,
            held: &HashSet::new(),
            ports: &ports,
            outsized: &outsized,
            known: &HashMap::new(),
            sessions: &sessions,
            projects: &projects,
            commands: &HashMap::new(),
            own_pid: 99,
        };
        let cwd = |pid: u32| -> Option<(i64, PathBuf)> {
            match pid {
                503 => Some((103, "/work/web/apps/site".into())),
                700 => Some((300, "/".into())),
                800 => Some((400, "/work/web".into())),
                _ => None,
            }
        };
        let mut probes = Probes::default();
        let found = strays(&world, &mut probes, &cwd, &|_| Some(true));
        let pids: Vec<u32> = found.iter().map(|s| s.live.pid).collect();
        assert_eq!(pids, [503, 800]);
        assert_eq!(found[0].likely, Likely::Folder);
        assert_eq!(
            found[0].project.as_ref().map(|p| p.id.as_str()),
            Some("web")
        );
        assert_eq!(
            found[0].session.as_ref().map(|s| s.key.as_str()),
            Some("s:theirs:t:conv-1")
        );
        assert_eq!(
            probes.len(),
            3,
            "the folder and owner kept for the ones looked at"
        );
        // Held by a session's tree: not a stray.
        let held = HashSet::from([503, 800]);
        let world = World {
            held: &held,
            ..world
        };
        assert!(strays(&world, &mut probes, &cwd, &|_| Some(true)).is_empty());
    }
}
