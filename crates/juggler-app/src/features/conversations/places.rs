//! AJ-E2101/E2102 (ADR-0019): where a session runs, from its process's
//! parent chain: the first ancestor inside an app bundle is its host app,
//! that app's outermost process on the chain is the one Go to it brings
//! forward, and the app's instance comes from that process's arguments
//! (the Claude app's `--user-data-dir`). Never from an environment
//! variable (`TERM_PROGRAM` is inherited and lies).
//!
//! Host apps are data: the adapters describe their tools' own apps
//! ([`juggler_adapter::ToolDiscovery::host_apps`]) and `hosts.json` the
//! terminals and editors. An app in neither is still a place, named by its
//! bundle.

use std::path::{Path, PathBuf};

use juggler_adapter::live::{HostApp, HostKind, LiveSession};

use super::procs::{Table, ancestors};
use crate::features::ownership;

/// The terminals and editors a session can run in (data, not branches).
const BUILTIN: &str = include_str!("hosts.json");

/// Every host app known: the tools' own, then the terminals and editors;
/// and AI Juggler's own process, where every chain it is on ends.
#[derive(Clone, Debug, Default)]
pub struct HostRegistry {
    apps: Vec<HostApp>,
    /// F-rc3g-2: AI Juggler's own process, by its pid and start time
    /// ([`own_process`]). `None`: no chain ends early.
    own: Option<(u32, Option<i64>)>,
}

/// This process (AI Juggler's own): its pid and its start time, read once.
#[must_use]
pub fn own_process() -> (u32, Option<i64>) {
    static OWN: std::sync::OnceLock<(u32, Option<i64>)> = std::sync::OnceLock::new();
    *OWN.get_or_init(|| {
        let pid = std::process::id();
        let start = super::procs::some(&[pid])
            .remove(&pid)
            .and_then(|process| process.start);
        (pid, start)
    })
}

impl HostRegistry {
    /// The tools' apps (`tool_apps`, from the adapters), then (AJ-E1610)
    /// every AI desktop app of the shared table no adapter gave (a tool
    /// whose adapter isn't built yet: Cursor, Kiro, Antigravity), then the
    /// built-in terminals and editors; this process is AI Juggler's own.
    #[must_use]
    pub fn new(tool_apps: Vec<HostApp>) -> Self {
        let mut apps = tool_apps;
        for app in juggler_adapters::desktop_apps::all() {
            if !apps.iter().any(|known| known.id == app.id) {
                apps.push(app);
            }
        }
        // The list ships inside the app; a broken one is a build bug the
        // test below catches, never a crash here.
        apps.extend(serde_json::from_str::<Vec<HostApp>>(BUILTIN).unwrap_or_default());
        Self {
            apps,
            own: Some(own_process()),
        }
    }

    /// The same, with AI Juggler's own process `pid`, started at `start`
    /// (the tests' seam: a scripted table's AI Juggler); `None`, none.
    #[must_use]
    pub fn with_own(mut self, own: Option<(u32, i64)>) -> Self {
        self.own = own.map(|(pid, start)| (pid, Some(start)));
        self
    }

    /// Whether `process` is AI Juggler's own: its pid, started then (a
    /// start not read: the pid alone, which no other process holds while
    /// this one runs).
    fn is_own(&self, process: &super::procs::Proc) -> bool {
        self.own.is_some_and(|(pid, start)| {
            process.pid == pid && juggler_adapter::live::same_start(start, process.start)
        })
    }

    /// AJ-E1610: the app bundle `dir` is: by its folder's name, else by
    /// the bundle id its own `Info.plist` declares (an app the user
    /// renamed, a beta build).
    #[must_use]
    pub fn by_bundle_dir(&self, dir: &Path) -> Option<&HostApp> {
        let name = dir.file_name()?.to_str()?;
        self.by_bundle(name).or_else(|| {
            let id = bundle_id_of(dir)?;
            self.apps.iter().find(|app| app.has_bundle_id(&id))
        })
    }

    /// Every app it knows.
    #[must_use]
    pub fn apps(&self) -> &[HostApp] {
        &self.apps
    }

    /// The registry over every adapter in `registry`.
    #[must_use]
    pub fn of(registry: &juggler_adapter::AdapterRegistry) -> Self {
        let apps = registry
            .ids()
            .iter()
            .filter_map(|id| registry.get(id))
            .flat_map(|adapter| adapter.host_apps())
            .collect();
        Self::new(apps)
    }

    /// The shown name of `tool`'s host app `host_app_id` ("Codex" for the
    /// Codex app), as that tool's adapter declares it; none without an id
    /// or such a host.
    #[must_use]
    pub fn host_name(
        registry: &juggler_adapter::AdapterRegistry,
        tool: &str,
        host_app_id: Option<&str>,
    ) -> Option<String> {
        let id = host_app_id?;
        registry
            .get(&juggler_core::model::HarnessId::new(tool))?
            .host_apps()
            .into_iter()
            .find(|host| host.id == id)
            .map(|host| host.shown_name().to_owned())
    }

    /// The app whose bundle folder is `bundle` (`Terminal.app`).
    #[must_use]
    pub fn by_bundle(&self, bundle: &str) -> Option<&HostApp> {
        self.apps.iter().find(|app| app.bundle == bundle)
    }

    /// The app with id `id`.
    #[must_use]
    pub fn by_id(&self, id: &str) -> Option<&HostApp> {
        self.apps.iter().find(|app| app.id == id)
    }
}

/// Where a session runs: its host app's process and instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host {
    /// The registry's id for the app, when it is one it knows.
    pub app_id: Option<String>,
    /// The app's name (the Dock's, or its bundle's).
    pub name: String,
    /// D-62: its name on screen ("Claude app"); words only, `name` matches.
    pub shown: String,
    /// What kind of app, when known.
    pub kind: Option<HostKind>,
    /// The app's process on the chain (the one to bring forward).
    pub pid: u32,
    /// That process's start time.
    pub start: Option<i64>,
    /// The instance's data folder, for an app that runs several.
    pub instance_dir: Option<PathBuf>,
    /// The instance's name, when it isn't the app's default one.
    pub instance: Option<String>,
}

/// The outermost `.app` bundle an executable is inside, and its folder
/// name: `/Applications/Claude.app/Contents/Helpers/x` is
/// `/Applications/Claude.app`, `Claude.app`.
///
/// An `.app` inside a `.framework` that no app holds isn't an app the
/// user runs or quits: it is how a framework ships a program. Homebrew's
/// `python3` runs as `…/Python.framework/Versions/3.x/Resources/
/// Python.app/Contents/MacOS/Python`, a command-line program (processes
/// lab 2026-10-26, bug 3). So a `.framework` before any `.app` means none.
#[must_use]
pub fn outer_bundle(exe: &Path) -> Option<(PathBuf, String)> {
    let mut path = PathBuf::new();
    for part in exe.components() {
        path.push(part);
        let name = part.as_os_str().to_string_lossy();
        if name.ends_with(".framework") {
            return None;
        }
        if name.ends_with(".app") && name.len() > 4 {
            return Some((path, name.into_owned()));
        }
    }
    None
}

/// The bundle ids read so far, by bundle folder (each read once a run:
/// the list of processes is read every few seconds). Bounded: emptied when
/// full.
static BUNDLE_IDS: std::sync::Mutex<Option<std::collections::HashMap<PathBuf, Option<String>>>> =
    std::sync::Mutex::new(None);

/// At most this many bundle folders remembered.
const BUNDLE_IDS_MAX: usize = 512;

/// AJ-E1610: the bundle id app bundle `dir` declares, read once a run
/// (`juggler_platform::apps::bundle_identifier`: its `Info.plist` only).
#[must_use]
pub fn bundle_id_of(dir: &Path) -> Option<String> {
    let Ok(mut known) = BUNDLE_IDS.lock() else {
        return juggler_platform::apps::bundle_identifier(dir);
    };
    let known = known.get_or_insert_with(std::collections::HashMap::new);
    if let Some(id) = known.get(dir) {
        return id.clone();
    }
    if known.len() >= BUNDLE_IDS_MAX {
        known.clear();
    }
    let id = juggler_platform::apps::bundle_identifier(dir);
    known.insert(dir.to_path_buf(), id.clone());
    id
}

/// The host of the session running as `pid`: the first ancestor inside an
/// app bundle the registry knows (else the outermost app bundle on the
/// chain), then the outermost process of that bundle on the chain. `home` places
/// an app's default instance folder.
///
/// A known app wins over a nearer unknown bundle: a tool's own command
/// line can come as a bundle (the Claude app runs Claude Code from a
/// `claude.app` of its own), and a session it starts (Codex's server for
/// Claude Code's Codex plugin) runs in the app that runs that tool, never
/// in a place named after the tool. With no known app, the outermost
/// bundle is the app the user sees (a terminal, not a tool inside it).
///
/// F-rc3g-2: the chain ends at AI Juggler's own process (by its pid and
/// start time, the registry's). A session AI Juggler runs (one it drives,
/// its terminal's shell) runs in AI Juggler: what is above AI Juggler is
/// only where AI Juggler itself was started from. The 0.4.6 rc3g walk
/// started it from a shell in a Claude app profile's Code tab; the Claude
/// app, a known app, won over AI Juggler's own unknown bundle, and a
/// session it drove read "Window: Claude app · (that profile)" (Go to it
/// would have brought that window forward, and the profile's App recorded
/// the conversation as its own) until the shell ended and launchd took AI
/// Juggler over.
#[must_use]
pub fn host_of(pid: u32, table: &Table, hosts: &HostRegistry, home: &Path) -> Option<Host> {
    let mut chain = ancestors(table, pid);
    if let Some(at) = chain.iter().position(|process| hosts.is_own(process)) {
        chain.truncate(at + 1);
    }
    let bundled: Vec<(usize, PathBuf, String)> = chain
        .iter()
        .enumerate()
        .filter_map(|(at, process)| {
            let (dir, name) = outer_bundle(process.exe.as_deref()?)?;
            Some((at, dir, name))
        })
        .collect();
    let (at, bundle_dir, bundle) = bundled
        .iter()
        .find(|(_, dir, _)| hosts.by_bundle_dir(dir).is_some())
        .or_else(|| bundled.last())
        .cloned()?;
    // Up the chain while still inside the same bundle: the app's own
    // process, not a helper of it.
    let main = chain[at..]
        .iter()
        .take_while(|process| {
            process
                .exe
                .as_deref()
                .is_some_and(|exe| exe.starts_with(&bundle_dir))
        })
        .last()?;
    let app = hosts.by_bundle_dir(&bundle_dir);
    // AJ-E2315: the instance read strictly, else by the lock it holds; one
    // that can't be told is none (never a guess from a loose flag).
    let instance_dir = app.and_then(|app| ownership::instance_of(main, app, home).ok()?.dir);
    let default_dir = app
        .and_then(|app| app.default_instance.as_deref())
        .map(|dir| home.join(dir));
    let instance = instance_dir
        .as_ref()
        .filter(|dir| Some(*dir) != default_dir.as_ref())
        .and_then(|dir| dir.file_name())
        .map(|name| name.to_string_lossy().into_owned());
    // An app no adapter knows is named by its bundle.
    let unknown = || bundle.trim_end_matches(".app").to_owned();
    Some(Host {
        app_id: app.map(|app| app.id.clone()),
        name: app.map_or_else(unknown, |app| app.name.clone()),
        shown: app.map_or_else(unknown, |app| app.shown_name().to_owned()),
        kind: app.map(|app| app.kind),
        pid: main.pid,
        start: main.start,
        instance_dir,
        instance,
    })
}

/// E13 (the review's, an AJ-E2315 leftover): the host of `session`,
/// running as `pid` with its pid file in tool folder `folder`. The chain
/// rule ([`host_of`]) finds the app whose window it is in; but only a
/// session the app's instance started itself (its parents up to the
/// instance's main process all programs of the app's bundle, by the
/// shared ownership module's [`ownership::sessions`] rule) is that
/// instance's. A command line run from a shell inside the app (`claude`
/// typed in a Code-tab session's terminal: a nested CLI, which may use
/// any Account's folder) runs in the app's window only: Go to it brings
/// that process forward, but it claims neither the app nor its instance,
/// so its App and Account are its pid file folder's, never the profile's
/// (Open now and the profile's session list counted it under the
/// profile).
#[must_use]
pub fn session_host(
    pid: u32,
    (folder, session): (&Path, &LiveSession),
    table: &Table,
    hosts: &HostRegistry,
    home: &Path,
) -> Option<Host> {
    let host = host_of(pid, table, hosts, home)?;
    let (Some(app), Some(dir), Some(HostKind::Desktop)) = (
        host.app_id.as_deref().and_then(|id| hosts.by_id(id)),
        host.instance_dir.as_deref(),
        host.kind,
    ) else {
        return Some(host);
    };
    let Some((bundle, _)) = table
        .get(&host.pid)
        .and_then(|main| main.exe.as_deref())
        .and_then(outer_bundle)
    else {
        return Some(host);
    };
    let instance = ownership::InstanceKey::of(dir);
    let under = ownership::sessions::Under {
        app,
        bundle: &bundle,
        home,
        instance: &instance,
    };
    let folders = [(folder.to_path_buf(), vec![session.clone()])];
    if ownership::sessions::folder_of_sessions(table, &under, &folders).is_some() {
        return Some(host);
    }
    Some(Host {
        app_id: None,
        kind: None,
        instance_dir: None,
        instance: None,
        ..host
    })
}

/// A desktop app's main process running now (0.3.3): its bundle, and the
/// instance it runs as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunningApp {
    /// The registry's id for the app.
    pub app_id: String,
    /// The bundle folder (`/Applications/Claude.app`).
    pub bundle: PathBuf,
    /// Its main executable (inside `Contents/MacOS`).
    pub exe: PathBuf,
    /// The main process.
    pub pid: u32,
    /// Its start time.
    pub start: Option<i64>,
    /// The instance folder it was started with (`--user-data-dir`), when
    /// it was given one: what starting it again passes.
    pub given: Option<PathBuf>,
    /// Its instance folder: the one given, else the app's default one.
    /// `None` for an app that runs one instance.
    pub instance: Option<PathBuf>,
}

impl RunningApp {
    /// Whether it runs app `app_id`'s instance `instance` (`None`: an app
    /// that runs one), however either folder is spelled (AJ-E2315).
    #[must_use]
    pub fn runs(&self, app_id: &str, instance: Option<&Path>) -> bool {
        self.app_id == app_id && ownership::same_instance(self.instance.as_deref(), instance)
    }
}

/// The desktop apps the registry knows running now, by their main
/// process (an app's helpers carry its arguments too, as Chromium's do,
/// and never count): one per instance folder (however it is spelled), the
/// oldest process first. AJ-E2315: the instance flag is read strictly
/// ([`ownership::instance_of`]); a main process whose flag can't be
/// trusted is its instance only by the lock it holds, else it is left out
/// (no guess from a loose flag).
#[must_use]
pub fn running_apps(table: &Table, hosts: &HostRegistry, home: &Path) -> Vec<RunningApp> {
    let mut found: Vec<RunningApp> = Vec::new();
    let mut processes: Vec<&super::procs::Proc> = table.values().collect();
    processes.sort_by_key(|process| (process.start, process.pid));
    for process in processes {
        let Some(exe) = process.exe.as_deref() else {
            continue;
        };
        let Some((dir, _)) = outer_bundle(exe) else {
            continue;
        };
        // AJ-E1610: only an app's main executable (its helpers, and the
        // tools it runs, sit deeper), so a bundle id is read for those alone.
        if exe.parent() != Some(&dir.join("Contents/MacOS")) {
            continue;
        }
        // 0.5.6: the app's own program run as Node.js on a script (the
        // `ZCode` engine's `app-server`, as the app and AI Juggler start it)
        // is a tool's run, never the app.
        if runs_a_script(&process.args) {
            continue;
        }
        let Some(app) = hosts.by_bundle_dir(&dir) else {
            continue;
        };
        if !app.is_app() {
            continue;
        }
        let Ok(ownership::Instance {
            given,
            dir: instance,
        }) = ownership::instance_of(process, app, home)
        else {
            continue;
        };
        if found
            .iter()
            .any(|known| known.runs(&app.id, instance.as_deref()))
        {
            continue;
        }
        found.push(RunningApp {
            app_id: app.id.clone(),
            bundle: dir,
            exe: exe.to_path_buf(),
            pid: process.pid,
            start: process.start,
            given,
            instance,
        });
    }
    found.sort_by(|a, b| (&a.app_id, &a.instance).cmp(&(&b.app_id, &b.instance)));
    found
}

/// Whether a process given `args` (the program first) runs a JavaScript
/// script as its first argument (`ZCode <…>/zcode.cjs app-server`): an
/// app's own program running a script as Node.js, never the app itself.
/// Any app's: the rule names no tool.
#[must_use]
pub fn runs_a_script<S: AsRef<str>>(args: &[S]) -> bool {
    args.get(1).is_some_and(|first| {
        Path::new(first.as_ref())
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| matches!(ext, "js" | "cjs" | "mjs"))
    })
}

/// The instances of each app that runs several, from its running main
/// processes (`--user-data-dir`, else its default folder): each app id with
/// its instance folders, every folder once.
#[must_use]
pub fn running_instances(
    table: &Table,
    hosts: &HostRegistry,
    home: &Path,
) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    for app in running_apps(table, hosts, home) {
        let Some(instance) = app.instance else {
            continue;
        };
        if !out
            .iter()
            .any(|(_, known)| ownership::same_instance(Some(known), Some(&instance)))
        {
            out.push((app.app_id, instance));
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::super::procs::Proc;
    use super::*;

    const CLAUDE_APP: &str = "/Applications/Claude.app/Contents/MacOS/Claude";

    #[test]
    fn a_frameworks_program_is_no_app_but_an_apps_framework_is_the_apps() {
        assert_eq!(
            outer_bundle(Path::new(CLAUDE_APP)).map(|(_, name)| name),
            Some("Claude.app".to_owned())
        );
        // Homebrew's python3 (processes lab 2026-10-26, bug 3).
        let python = "/opt/homebrew/Cellar/python@3.14/3.14.0/Frameworks/Python.framework/Versions/3.14/Resources/Python.app/Contents/MacOS/Python";
        assert_eq!(outer_bundle(Path::new(python)), None);
        // A framework inside an app is still that app's.
        let helper = "/Applications/Claude.app/Contents/Frameworks/Electron Framework.framework/Helpers/chrome_crashpad_handler";
        assert_eq!(
            outer_bundle(Path::new(helper)).map(|(_, name)| name),
            Some("Claude.app".to_owned())
        );
        assert_eq!(outer_bundle(Path::new("/opt/homebrew/bin/node")), None);
    }

    use crate::features::conversations::procs::fixture as proc;

    /// launchd (1), the Claude app on profile `profile` (10) and its
    /// disclaimer helper (11), given `helper_args`.
    fn claude_on(profile: &str, helper_args: &[&str]) -> [(u32, Proc); 3] {
        [
            proc(1, 0, "/sbin/launchd", &[]),
            proc(
                10,
                1,
                CLAUDE_APP,
                &[CLAUDE_APP, &format!("--user-data-dir={profile}")],
            ),
            proc(
                11,
                10,
                "/Applications/Claude.app/Contents/Helpers/disclaimer",
                helper_args,
            ),
        ]
    }

    fn hosts() -> HostRegistry {
        HostRegistry::new(vec![crate::test_support::claude_app_host(Some(
            "com.anthropic.claudefordesktop",
        ))])
    }

    #[test]
    fn the_builtin_hosts_read() {
        let registry = HostRegistry::new(Vec::new());
        assert!(registry.by_bundle("Terminal.app").is_some());
        assert_eq!(
            registry
                .by_id("cursor")
                .and_then(|app| app.folder_link.clone())
                .as_deref(),
            Some("cursor://file/{folder}")
        );
    }

    /// E13: a `claude` typed in a Code-tab session's terminal (a nested
    /// command line, on another Account's folder) is in the profile's
    /// window, but not the profile's: its App is its pid file folder's CLI
    /// App. The Code tab's own session stays the profile's.
    #[test]
    fn a_nested_command_line_is_in_the_apps_window_but_never_its_profiles() {
        let home = Path::new("/Users/you");
        let profile = "/Users/you/Library/Application Support/ClaudeProfiles/work";
        let table: Table = claude_on(profile, &["disclaimer"])
            .into_iter()
            .chain([
                // The Code tab's own session, and a shell in it.
                proc(
                    12,
                    11,
                    &format!("{profile}/claude-code/2.1/claude"),
                    &["claude"],
                ),
                proc(13, 12, "/bin/zsh", &["-zsh"]),
                // `claude` typed there, on team-a's folder.
                proc(14, 13, "/Users/you/.local/bin/claude", &["claude"]),
            ])
            .collect();
        let session = |pid: u32| LiveSession {
            session_id: format!("s-{pid}"),
            pid: Some(pid),
            started_secs: Some(i64::from(pid) * 10),
            ..LiveSession::default()
        };
        let work = Path::new("/Users/you/.claude-profiles/work");
        let team = Path::new("/Users/you/.claude-profiles/team-a");
        let hosts = hosts();
        let own = session_host(12, (work, &session(12)), &table, &hosts, home).unwrap();
        assert_eq!(own.instance_dir.as_deref(), Some(Path::new(profile)));
        assert_eq!(own.app_id.as_deref(), Some("claude-app"));
        // The chain alone (before) took the nested one as the profile's.
        let chained = host_of(14, &table, &hosts, home).unwrap();
        assert_eq!(chained.instance_dir.as_deref(), Some(Path::new(profile)));
        let nested = session_host(14, (team, &session(14)), &table, &hosts, home).unwrap();
        assert_eq!(nested.pid, 10, "Go to it brings the app's window");
        assert_eq!(
            (
                nested.app_id,
                nested.kind,
                nested.instance_dir,
                nested.instance
            ),
            (None, None, None, None),
            "it claims neither the app nor its profile"
        );
        // Its App: its pid file folder's, never the profile's.
        let place = |host: Host, folder: &Path| super::super::scan::Place {
            pid: 14,
            start: Some(140),
            host: Some(host),
            profile: Some(folder.to_path_buf()),
            app_session: None,
        };
        let tools = ["claude-app".to_owned()];
        let owner = |host: Host| {
            crate::features::presence::live_owner(
                &tools,
                Some(&place(host, team)),
                "/Users/you/.claude-profiles/team-a",
            )
        };
        let nested = session_host(14, (team, &session(14)), &table, &hosts, home).unwrap();
        assert_eq!(
            owner(nested),
            juggler_core::storage::cli_app_id("/Users/you/.claude-profiles/team-a")
        );
        assert_ne!(
            owner(chained),
            juggler_core::storage::cli_app_id("/Users/you/.claude-profiles/team-a"),
            "the chain alone counted it under the profile"
        );
    }

    #[test]
    fn a_desktop_session_is_in_its_claude_instance_by_its_argument() {
        let home = Path::new("/Users/you");
        let profile = "/Users/you/Library/Application Support/ClaudeProfiles/b-work";
        let table: Table = claude_on(profile, &["disclaimer"])
            .into_iter()
            .chain([
                proc(
                    12,
                    11,
                    &format!("{profile}/claude-code/2.1/abc/claude.app/Contents/MacOS/claude"),
                    &["claude", "--resume=s-1"],
                ),
                proc(20, 1, CLAUDE_APP, &[CLAUDE_APP]),
                proc(
                    21,
                    20,
                    "/Applications/Claude.app/Contents/Helpers/disclaimer",
                    &[],
                ),
                proc(
                    22,
                    21,
                    "/Users/you/Library/Application Support/Claude/claude-code/c/claude",
                    &["claude"],
                ),
            ])
            .collect();
        let host = host_of(12, &table, &hosts(), home).unwrap();
        assert_eq!(host.app_id.as_deref(), Some("claude-app"));
        assert_eq!(host.name, "Claude");
        assert_eq!(host.pid, 10, "the instance's own process, not its helper");
        assert_eq!(host.start, Some(100));
        assert_eq!(host.instance.as_deref(), Some("b-work"));
        assert_eq!(host.instance_dir.as_deref(), Some(Path::new(profile)));
        // No argument: the default instance, named by the app alone.
        let default = host_of(22, &table, &hosts(), home).unwrap();
        assert_eq!(default.pid, 20);
        assert_eq!(default.instance, None);
        assert_eq!(
            default.instance_dir.as_deref(),
            Some(Path::new("/Users/you/Library/Application Support/Claude"))
        );
        let instances = running_instances(&table, &hosts(), home);
        assert_eq!(instances.len(), 2);
    }

    /// D-38: a Codex server that Claude Code's Codex plugin started under
    /// a Claude app session is in that Claude instance, never in a place
    /// named after Claude Code's own `claude.app` (which drew Claude
    /// Code's mark on a Codex session).
    /// AJ-E2315 (the review's E4): the instance flag is read strictly and
    /// folders compare in their real spelling. The old loose read took a
    /// flag after `--` or given twice as the instance, and counted one
    /// profile spelled two ways as two.
    #[test]
    fn an_instance_is_read_strictly_and_one_folder_spelled_two_ways_is_one() {
        let home = Path::new("/Users/you");
        let work = "/Users/you/Library/Application Support/ClaudeProfiles/work";
        let main = |pid: u32, args: &[&str]| {
            let mut all = vec![CLAUDE_APP];
            all.extend_from_slice(args);
            proc(pid, 1, CLAUDE_APP, &all)
        };
        let flag = format!("--user-data-dir={work}");
        let slash = format!("--user-data-dir={work}/");
        let team = "--user-data-dir=/Users/you/Library/Application Support/ClaudeProfiles/team-a";
        let table: Table = [
            main(10, &[&flag]),
            main(20, &[&slash]),
            main(30, &["--", &flag]),
            main(40, &[team, &flag]),
        ]
        .into_iter()
        .collect();
        let running = running_apps(&table, &hosts(), home);
        let pids: Vec<u32> = running.iter().map(|app| app.pid).collect();
        assert_eq!(pids, [10], "{running:?}");
        assert!(running[0].runs("claude-app", Some(Path::new(&format!("{work}/x/..")))));
        assert!(!running[0].runs("claude-app", Some(Path::new(team))));
        // A session under the untrusted one has its app, never a guessed
        // instance.
        let mut table = table;
        table.extend([proc(41, 40, "/usr/local/bin/claude", &["claude"])]);
        let host = host_of(41, &table, &hosts(), home).unwrap();
        assert_eq!((host.pid, host.instance_dir), (40, None));
    }

    /// 0.5.6: the `ZCode` app's main process is the app running; the same
    /// program run as Node.js on its engine (`zcode.cjs app-server`, as
    /// the app and AI Juggler start it) is not, whoever started it.
    #[test]
    fn an_apps_program_running_a_script_is_not_the_app() {
        let home = Path::new("/Users/you");
        let zcode = "/Applications/ZCode.app/Contents/MacOS/ZCode";
        let engine = "/Applications/ZCode.app/Contents/Resources/glm/zcode.cjs";
        let ours = "/Applications/AI Juggler.app/Contents/MacOS/juggler-app";
        let registry = HostRegistry::new(Vec::new());
        let only_runs: Table = [
            proc(1, 0, "/sbin/launchd", &[]),
            proc(30, 1, ours, &[ours]),
            proc(31, 30, zcode, &[zcode, engine, "app-server", "--stdio"]),
        ]
        .into_iter()
        .collect();
        assert!(
            running_apps(&only_runs, &registry, home).is_empty(),
            "AI Juggler's own ZCode run is not the app"
        );
        let mut with_app = only_runs;
        with_app.extend([
            proc(20, 1, zcode, &[zcode]),
            // The app's own engine, its child.
            proc(21, 20, zcode, &[zcode, engine, "app-server", "--stdio"]),
        ]);
        let running = running_apps(&with_app, &registry, home);
        let found: Vec<(&str, u32)> = running
            .iter()
            .map(|app| (app.app_id.as_str(), app.pid))
            .collect();
        assert_eq!(found, [("zcode-app", 20)], "{running:?}");
        assert!(runs_a_script(&["node", "/x/cli.mjs"]));
        assert!(runs_a_script(&["ZCode", "/x/zcode.js", "tui"]));
        assert!(!runs_a_script(&["ZCode", "--type=renderer"]));
        assert!(!runs_a_script::<&str>(&[]));
    }

    #[test]
    fn a_session_a_tool_starts_is_in_the_app_running_that_tool() {
        let home = Path::new("/Users/you");
        let profile = "/Users/you/Library/Application Support/ClaudeProfiles/b-work";
        let cli = format!("{profile}/claude-code/2.1/abc/claude.app/Contents/MacOS/claude");
        let table: Table = claude_on(profile, &["disclaimer"])
            .into_iter()
            .chain([
                proc(12, 11, &cli, &["claude", "--resume=s-1"]),
                proc(13, 12, "/opt/homebrew/bin/codex", &["codex", "app-server"]),
                // A terminal nobody knows still names its place, not the tool
                // bundled inside it.
                proc(20, 1, "/Applications/Some Term.app/Contents/MacOS/st", &[]),
                proc(21, 20, &cli, &["claude"]),
                proc(22, 21, "/opt/homebrew/bin/codex", &["codex"]),
            ])
            .collect();
        let host = host_of(13, &table, &hosts(), home).unwrap();
        assert_eq!(host.app_id.as_deref(), Some("claude-app"));
        assert_eq!(host.pid, 10);
        assert_eq!(host.instance.as_deref(), Some("b-work"));
        let unknown = host_of(22, &table, &hosts(), home).unwrap();
        assert_eq!(unknown.app_id, None);
        assert_eq!(
            unknown.name, "Some Term",
            "the outermost bundle, when none is known"
        );
        assert_eq!(unknown.pid, 20);
    }

    /// F-rc3g-2: AI Juggler started from a shell in a Claude app profile's
    /// Code tab (the rc3g walk's restart). What it runs is in AI Juggler,
    /// never in that profile's window: a session it drives, its terminal's
    /// shell, and a session of a Claude app profile it started itself (in
    /// that profile, below AI Juggler). A build in no bundle names no app.
    #[test]
    fn what_ai_juggler_runs_is_in_ai_juggler_whatever_started_it() {
        let home = Path::new("/Users/you");
        let profile = "/Users/you/Library/Application Support/ClaudeProfiles/b-work";
        let code_tab = format!("{profile}/claude-code/2.1/abc/claude.app/Contents/MacOS/claude");
        let ours = "/Users/you/Applications/AI Juggler Dev.app/Contents/MacOS/juggler-app";
        let other = "/Users/you/Library/Application Support/ClaudeProfiles/b-main";
        let table: Table = claude_on(profile, &[])
            .into_iter()
            .chain([
                proc(12, 11, &code_tab, &["claude"]),
                proc(13, 12, "/bin/zsh", &["/bin/zsh", "-c", "lab_env.sh"]),
                // AI Juggler, the shell's child until the shell ends.
                proc(70, 13, ours, &[ours]),
                // A session it drives, and one in its terminal.
                proc(
                    71,
                    70,
                    "/Users/you/.local/bin/claude",
                    &["claude", "-p", "--resume", "c-1"],
                ),
                proc(72, 70, "/bin/zsh", &["-zsh"]),
                proc(73, 72, "/Users/you/.local/bin/claude", &["claude"]),
                // A Claude app profile it started itself, and a session there.
                proc(
                    80,
                    70,
                    CLAUDE_APP,
                    &[CLAUDE_APP, &format!("--user-data-dir={other}")],
                ),
                proc(
                    81,
                    80,
                    "/Applications/Claude.app/Contents/Helpers/disclaimer",
                    &[],
                ),
                proc(
                    82,
                    81,
                    &format!("{other}/claude-code/2.1/abc/claude.app/Contents/MacOS/claude"),
                    &["claude"],
                ),
            ])
            .collect();
        let registry = hosts().with_own(Some((70, 700)));
        for session in [71, 73] {
            let host = host_of(session, &table, &registry, home).unwrap();
            assert_eq!(
                (host.app_id.as_deref(), host.name.as_str(), host.pid),
                (None, "AI Juggler Dev", 70),
                "{session}: in AI Juggler, not in the Claude app above it"
            );
            assert_eq!((host.instance, host.instance_dir), (None, None));
        }
        let started = host_of(82, &table, &registry, home).unwrap();
        assert_eq!(
            (started.app_id.as_deref(), started.pid),
            (Some("claude-app"), 80)
        );
        assert_eq!(started.instance.as_deref(), Some("b-main"));
        // The Code tab's own session is still that profile's.
        let tab = host_of(13, &table, &registry, home).unwrap();
        assert_eq!((tab.pid, tab.instance.as_deref()), (10, Some("b-work")));
        // A build in no bundle (a dev run): no app, never the one above.
        let mut bare = table.clone();
        bare.insert(
            70,
            proc(70, 13, "/Users/you/target/debug/juggler-app", &[]).1,
        );
        assert_eq!(host_of(71, &bare, &registry, home), None);
        // Without the cut (no own process, or another process on its pid),
        // the old answer: the Claude app profile that started AI Juggler.
        for registry in [hosts().with_own(None), hosts().with_own(Some((70, 9_000)))] {
            let before = host_of(71, &table, &registry, home).unwrap();
            assert_eq!(before.instance.as_deref(), Some("b-work"));
        }
    }

    #[test]
    fn a_terminal_session_is_in_its_terminal_and_an_unknown_app_by_its_name() {
        let home = Path::new("/Users/you");
        let terminal = "/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal";
        let code = "/Applications/Visual Studio Code.app/Contents/MacOS/Electron";
        let helper = "/Applications/Visual Studio Code.app/Contents/Frameworks/Code Helper (Plugin).app/Contents/MacOS/Code Helper (Plugin)";
        let table: Table = [
            proc(30, 1, terminal, &[]),
            proc(31, 30, "/usr/bin/login", &[]),
            proc(32, 31, "/bin/zsh", &[]),
            proc(33, 32, "/Users/you/.local/bin/claude", &["claude"]),
            proc(40, 1, code, &[]),
            proc(41, 40, helper, &[]),
            proc(42, 41, "/bin/zsh", &[]),
            proc(43, 42, "/Users/you/.local/bin/claude", &["claude"]),
            proc(50, 1, "/Applications/Some Term.app/Contents/MacOS/st", &[]),
            proc(51, 50, "/bin/zsh", &[]),
            proc(52, 51, "/Users/you/.local/bin/claude", &["claude"]),
            proc(60, 1, "/opt/homebrew/bin/tmux", &[]),
            proc(61, 60, "/Users/you/.local/bin/claude", &["claude"]),
        ]
        .into_iter()
        .collect();
        let registry = hosts();
        let in_terminal = host_of(33, &table, &registry, home).unwrap();
        assert_eq!(
            (in_terminal.name.as_str(), in_terminal.pid),
            ("Terminal", 30)
        );
        assert_eq!(in_terminal.kind, Some(HostKind::Terminal));
        let in_editor = host_of(43, &table, &registry, home).unwrap();
        assert_eq!(
            (in_editor.app_id.as_deref(), in_editor.pid),
            (Some("vscode"), 40),
            "the editor's own process, not its plugin helper"
        );
        let unknown = host_of(52, &table, &registry, home).unwrap();
        assert_eq!((unknown.name.as_str(), unknown.app_id), ("Some Term", None));
        assert_eq!(
            host_of(61, &table, &registry, home),
            None,
            "tmux names no app"
        );
    }
}
