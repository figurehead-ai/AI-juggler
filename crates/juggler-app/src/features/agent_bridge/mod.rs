//! AJ-E1704 (ADR-0020, D-28, D-30, D-33): the agent bridge's app side.
//!
//! - **Identity.** Each launch AI Juggler starts with the bridge on gets
//!   a fresh random key (32 bytes), in the launch's environment only
//!   ([`prepare`]); a switch or a resume is a new launch, so a new key.
//!   The app keeps only each key's SHA-256 and its session (in memory,
//!   and in a `0600` file in its own `0700` folder so sessions that
//!   outlive a restart keep their tools). It never reads another
//!   process's environment (D-37): it wrote the key into the launch.
//! - **Injection** (D-30). On only after the user said yes once, and not
//!   for a project or profile they switched off ([`settings`]). What a
//!   tool takes is its adapter's ([`juggler_adapter::ToolConfig::agent_bridge`]);
//!   the files go in AI Juggler's overlay folder, never the user's setup.
//! - **Calls** ([`calls`]): over a `0600` socket in a `0700` folder of AI
//!   Juggler's own ([`server`]), only from this user, each through
//!   `allowed(pool, action)` and so audited; read-only, plus the agent's
//!   own status line.
//!
//! Nothing here starts, stops or types into a session.

pub mod attest;
#[cfg(test)]
mod attest_cli_tests;
#[cfg(test)]
mod attest_tests;
pub mod calls;
pub mod commands;
pub mod desktop;
pub mod dto;
#[cfg(test)]
mod flood_tests;
pub mod server;
pub mod settings;

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use juggler_adapter::{BridgeLaunch, HarnessAdapter, LaunchSpec};
use juggler_agentbridge::wire;
use juggler_core::model::SessionId;
use sha2::{Digest, Sha256};

use crate::state::AppState;

/// The bridge's folder in the app's data folder: the socket and the
/// keys' hashes (`0700`).
pub const DIR: &str = "agent";
/// The socket's name in [`DIR`].
pub const SOCKET: &str = "bridge.sock";
/// The keys' hashes, by session.
const EPOCHS: &str = "epochs.json";
/// Each launch's files: `overlays/agent/<session>/` (ADR-0018's folder).
pub const OVERLAY: &str = "agent";
/// A key younger than this is kept even before its session is recorded
/// (the record is written just after the spawn).
const YOUNG_MS: i64 = 60_000;

/// A status line an agent set, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    /// The line (one line, at most 140 characters).
    pub text: String,
    /// When, epoch ms.
    pub at: i64,
}

/// One key's session.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Epoch {
    session: String,
    minted_at: i64,
    /// What the key may do: empty for the agent tools, [`REPORTS`] for a
    /// tool's hooks reporting its session's state (AJ-E2306). A key of one
    /// never works for the other.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    scope: String,
}

/// Why the bridge program can't run (AJ-E3013: the window says which).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unavailable {
    /// Nothing runnable beside AI Juggler.
    Missing,
    /// It's there, but this folder (or file) on its way belongs to another
    /// user or others can write it, so it's never run.
    UnsafeLocation(PathBuf),
}

impl Unavailable {
    /// Its word on the wire (`missing`, `unsafe_location`).
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::UnsafeLocation(_) => "unsafe_location",
        }
    }

    /// The folder that failed the check, the home folder written `~`.
    #[must_use]
    pub fn shown_folder(&self, home: Option<&Path>) -> Option<String> {
        match self {
            Self::Missing => None,
            Self::UnsafeLocation(entry) => Some(home.map_or_else(
                || entry.display().to_string(),
                |home| crate::features::places::profiles::shown(entry, home),
            )),
        }
    }
}

/// The scope of a report key (AJ-E2306).
pub const REPORTS: &str = "reports";

/// The bridge's state in the app: the keys' hashes, the agents' status
/// lines, the call counts, and the socket once it's served.
#[derive(Debug, Default)]
pub struct Bridge {
    /// SHA-256 of each key (hex) → its session. `None` until first read.
    epochs: Mutex<Option<HashMap<String, Epoch>>>,
    /// Each member's status line, by member (`work:…` or `session:…`).
    statuses: Mutex<HashMap<String, Said>>,
    /// Each session's recent calls (the rate limit).
    pub(crate) calls: Mutex<HashMap<String, VecDeque<Instant>>>,
    /// The socket, once served.
    pub(crate) serving: Mutex<Option<PathBuf>>,
    /// The program, when set (tests); else beside AI Juggler's own.
    program: Mutex<Option<PathBuf>>,
    /// AJ-E3013 (H3): each attested desktop session kept now, by its id:
    /// its App and what its tool's registry named, re-checked on every
    /// attested call and the live view's tick ([`attest::sweep`]).
    pub(crate) desktop: Mutex<HashMap<String, (String, juggler_adapter::peer::AttestedSession)>>,
    /// Run 3: a kept desktop session went (its process ended) since the
    /// live view's last tick told the window ([`attest::sweep_now`]).
    pub(crate) desktop_went: std::sync::atomic::AtomicBool,
    /// D-119 (M2): the connectors' wake waits held now.
    pub(crate) waits: desktop::Waits,
    /// The review's global-cap finding: each process attested recently,
    /// by pid: its pid version, when ([`calls::ATTESTED_FOR`]), and the
    /// session it's charged to (the fifth finding).
    pub(crate) attested_peers: Mutex<HashMap<u32, calls::Kept>>,
}

/// The socket for the app's data folder (per edition: each edition has
/// its own), or `None` when the path wouldn't fit a socket address.
#[must_use]
pub fn socket_path(data_dir: &Path) -> Option<PathBuf> {
    let path = data_dir.join(DIR).join(SOCKET);
    juggler_platform::local_ipc::fits(&path).then_some(path)
}

/// Bytes as lowercase hex.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

/// The SHA-256 of a key, hex.
#[must_use]
pub fn key_hash(token: &str) -> String {
    hex(&Sha256::digest(token.as_bytes()))
}

impl Bridge {
    /// Uses `program` as the bridge (tests; `None` goes back to the one
    /// beside AI Juggler).
    pub fn set_program(&self, program: Option<PathBuf>) {
        if let Ok(mut slot) = self.program.lock() {
            *slot = program;
        }
    }

    /// The bridge program: beside AI Juggler's own executable, when it's
    /// there and safe to run (ours or root's, and no one else can write it
    /// or a folder above it). `None` where the system can't say who we
    /// are: nothing is trusted then.
    #[must_use]
    pub fn program(&self) -> Option<PathBuf> {
        self.program_or_why().ok()
    }

    /// [`Self::program`], or why there's none to run: nothing there (or
    /// not a program), or (AJ-E3013) the folder on its way that another
    /// user owns or can write, the one that failed the check.
    ///
    /// # Errors
    ///
    /// [`Unavailable`].
    pub fn program_or_why(&self) -> Result<PathBuf, Unavailable> {
        let chosen = self.program.lock().ok().and_then(|slot| slot.clone());
        let path = chosen
            .or_else(|| {
                std::env::current_exe()
                    .ok()?
                    .parent()
                    .map(|dir| dir.join(wire::PROGRAM))
            })
            .ok_or(Unavailable::Missing)?;
        let me = juggler_platform::user::current().map_err(|_| Unavailable::Missing)?;
        juggler_platform::file_trust::executable_trust(&path, me).map_err(|why| match why {
            juggler_platform::file_trust::Untrusted::Missing
            | juggler_platform::file_trust::Untrusted::NotRunnable => Unavailable::Missing,
            juggler_platform::file_trust::Untrusted::Owner(entry)
            | juggler_platform::file_trust::Untrusted::Writable(entry) => {
                Unavailable::UnsafeLocation(entry)
            }
        })
    }

    /// The status line a member set, if it did.
    #[must_use]
    pub fn status_of(&self, member: &str) -> Option<Said> {
        self.statuses.lock().ok()?.get(member).cloned()
    }

    /// Keeps a member's status line (empty clears it).
    pub(crate) fn set_status(&self, member: String, said: Option<Said>) {
        if let Ok(mut statuses) = self.statuses.lock() {
            match said {
                Some(said) => statuses.insert(member, said),
                None => statuses.remove(&member),
            };
        }
    }

    /// The session an agent tools' key stands for, if it is current.
    #[must_use]
    pub fn session_of(&self, data_dir: &Path, token: &str) -> Option<SessionId> {
        self.session_of_scope(data_dir, token, "")
    }

    /// The session a report key stands for, if it is current (AJ-E2306).
    #[must_use]
    pub fn session_of_reports(&self, data_dir: &Path, token: &str) -> Option<SessionId> {
        self.session_of_scope(data_dir, token, REPORTS)
    }

    fn session_of_scope(&self, data_dir: &Path, token: &str, scope: &str) -> Option<SessionId> {
        let mut epochs = self.epochs.lock().ok()?;
        let epochs = epochs.get_or_insert_with(|| load_epochs(data_dir));
        epochs
            .get(&key_hash(token))
            .filter(|epoch| epoch.scope == scope)
            .map(|epoch| SessionId::new(epoch.session.as_str()))
    }

    /// A new key for `session`: every older key of that session stops
    /// working, and so does every key of a session `ended` says is over
    /// (unless it is too young to have been recorded yet).
    fn mint(
        &self,
        data_dir: &Path,
        session: &SessionId,
        ended: &dyn Fn(&str) -> bool,
    ) -> Option<String> {
        self.mint_scoped(data_dir, session, ended, "")
    }

    /// A new report key for `session` (AJ-E2306): as [`Self::mint`], for
    /// the report scope only.
    pub(crate) fn mint_reports(
        &self,
        data_dir: &Path,
        session: &SessionId,
        ended: &dyn Fn(&str) -> bool,
    ) -> Option<String> {
        self.mint_scoped(data_dir, session, ended, REPORTS)
    }

    fn mint_scoped(
        &self,
        data_dir: &Path,
        session: &SessionId,
        ended: &dyn Fn(&str) -> bool,
        scope: &str,
    ) -> Option<String> {
        let mut bytes = [0_u8; 32];
        getrandom::fill(&mut bytes).ok()?;
        let token = hex(&bytes);
        let now = juggler_core::model::Timestamp::now().millis();
        let mut epochs = self.epochs.lock().ok()?;
        let epochs = epochs.get_or_insert_with(|| load_epochs(data_dir));
        epochs.retain(|_, epoch| {
            !(epoch.session == session.as_str() && epoch.scope == scope)
                && (now - epoch.minted_at < YOUNG_MS || !ended(&epoch.session))
        });
        epochs.insert(
            key_hash(&token),
            Epoch {
                session: session.as_str().to_owned(),
                minted_at: now,
                scope: scope.to_owned(),
            },
        );
        save_epochs(data_dir, epochs).ok()?;
        Some(token)
    }

    /// Whether `session` holds a key for the agent tools now (E18: only
    /// then is it told about its messages). AJ-E3013: an attested desktop
    /// session (`desktop:…`) has the tools by its attestation, which is the
    /// only way such an id reaches the app.
    #[must_use]
    pub fn has_tools_key(&self, data_dir: &Path, session: &str) -> bool {
        if juggler_core::storage::attested::is_attested_id(session) {
            return true;
        }
        let Ok(mut epochs) = self.epochs.lock() else {
            return false;
        };
        let epochs = epochs.get_or_insert_with(|| load_epochs(data_dir));
        epochs
            .values()
            .any(|epoch| epoch.session == session && epoch.scope.is_empty())
    }

    /// The sessions that hold a key now.
    #[must_use]
    pub fn sessions(&self, data_dir: &Path) -> Vec<String> {
        let Ok(mut epochs) = self.epochs.lock() else {
            return Vec::new();
        };
        let epochs = epochs.get_or_insert_with(|| load_epochs(data_dir));
        epochs.values().map(|epoch| epoch.session.clone()).collect()
    }
}

/// The bridge's own folder: closed to everyone else (`0700` on Unix); an
/// existing one must be ours and closed (never chmod'ed into shape).
///
/// # Errors
///
/// When it can't be made, is someone else's or open, or owner-only
/// folders aren't available on this system.
pub fn own_dir(dir: &Path) -> std::io::Result<()> {
    juggler_platform::private_fs::ensure_own_private_dir(dir)
}

/// Writes `contents` to `path`, readable by this user only.
///
/// # Errors
///
/// The write's error, or owner-only files aren't available on this system.
pub(crate) fn write_private(path: &Path, contents: &str) -> std::io::Result<()> {
    juggler_platform::private_fs::write_private(path, contents.as_bytes())
}

fn load_epochs(data_dir: &Path) -> HashMap<String, Epoch> {
    std::fs::read_to_string(data_dir.join(DIR).join(EPOCHS))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save_epochs(data_dir: &Path, epochs: &HashMap<String, Epoch>) -> std::io::Result<()> {
    let dir = data_dir.join(DIR);
    own_dir(&dir)?;
    let text = serde_json::to_string(epochs).map_err(std::io::Error::other)?;
    write_private(&dir.join(EPOCHS), &text)
}

/// What [`prepare`] did to a launch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Prepared {
    /// The tool gets the MCP server, pre-allowed, and the command line.
    Added,
    /// The tool can't take an MCP server for this launch (its adapter
    /// says why): it gets the command line (the key, the socket and the
    /// program in its environment).
    CommandLine(String),
    /// Nothing added, and why.
    Not(&'static str),
}

impl Prepared {
    /// For the debug log: the launch step it was, and why the launch went
    /// without the tools as an MCP server; `None` when it got them. Words
    /// from the app or the tool's adapter, never a tool's own branch.
    #[must_use]
    pub fn why_not(&self) -> Option<(&'static str, &str)> {
        match self {
            Self::Added => None,
            Self::CommandLine(why) => Some(("agent_tools_command_line_only", why)),
            Self::Not(why) => Some(("no_agent_tools", why)),
        }
    }
}

/// D-72: whether a launch for `project` on `account` would get the agent
/// tools ([`prepare`]'s checks short of serving the socket), so a task's
/// first prompt can point at them.
#[must_use]
pub fn tools_offered(state: &Arc<AppState>, project: Option<&str>, account: &str) -> bool {
    settings::enabled_for(state, project, account).is_ok()
        && juggler_platform::local_ipc::SUPPORTED
        && state.agent_bridge.program().is_some()
        && crate::commands::find_account_arc(state, account)
            .is_ok_and(|found| tools_why_not(state, &found).is_none())
}

/// AJ-E3002 R3: why launches of `account` get no agent tools as an MCP
/// server, in its adapter's words (nothing launched or written); `None`
/// when they do. What a pool member's "Shell only" label says.
#[must_use]
pub fn tools_why_not(state: &AppState, account: &juggler_core::model::Account) -> Option<String> {
    match state.registry.get(&account.harness) {
        Some(adapter) => adapter.agent_tools_for(&account.state_dir).err(),
        None => Some(juggler_adapter::agent_bridge::NO_SERVER_AT_LAUNCH.to_owned()),
    }
}

/// P7 step 3: a launch whose session is in a sealed pool gets its tool's
/// own way out of the tool's channel between sessions (Claude Code's
/// cross-session messages), last, whether or not the agent tools are on.
/// Never blocks a launch: a seal that can't be written is logged.
pub fn prepare_seal(
    state: &Arc<AppState>,
    adapter: &dyn HarnessAdapter,
    spec: &mut LaunchSpec,
    session: &SessionId,
) -> bool {
    if !in_a_sealed_pool(state, session) {
        return false;
    }
    let root = state.overlays_dir().join(SEALED);
    let dir = root.join(session.as_str());
    let Some(injection) = adapter.sealed_launch(&dir, &spec.args) else {
        return false;
    };
    if let Err(error) = write_launch_files(&root, &dir, &injection.files) {
        tracing::warn!("a sealed session's launch settings weren't written: {error}");
        return false;
    }
    spec.args = injection.applied(&spec.args);
    true
}

/// Writes a launch's files into its own folder `dir` under `root` (both
/// readable by this user only); a file name with a folder in it, or a
/// hidden one, is refused.
pub(crate) fn write_launch_files(
    root: &Path,
    dir: &Path,
    files: &[juggler_adapter::BridgeFile],
) -> std::io::Result<()> {
    own_dir(root)?;
    own_dir(dir)?;
    files.iter().try_for_each(|file| {
        if file.name.contains(['/', '\\']) || file.name.starts_with('.') {
            return Err(std::io::Error::other("a file name with a folder"));
        }
        write_private(&dir.join(&file.name), &file.contents)
    })
}

/// The bridge's variables into a launch: its key (under `key_env`), the
/// app's socket and the bridge program, by their names.
pub(crate) fn put_bridge_env(
    spec: &mut LaunchSpec,
    key_env: &str,
    token: String,
    socket: &Path,
    program: &Path,
) {
    spec.env.insert(key_env.to_owned(), token);
    spec.env.insert(
        wire::SOCKET_ENV.to_owned(),
        socket.to_string_lossy().into_owned(),
    );
    spec.env.insert(
        wire::PROGRAM_ENV.to_owned(),
        program.to_string_lossy().into_owned(),
    );
}

/// Sealed launches' folders, in AI Juggler's overlay folder.
const SEALED: &str = "sealed";

/// Whether `session` is in a sealed pool now (its row is stored before
/// its launch, so its project, App and Account resolve).
fn in_a_sealed_pool(state: &Arc<AppState>, session: &SessionId) -> bool {
    let Ok(storage) = crate::commands::lock_storage_arc(state) else {
        return false;
    };
    let Ok(Some(facts)) = storage.sessions().pool_facts_of(session) else {
        return false;
    };
    storage.memberships().is_ok_and(|memberships| {
        memberships
            .resolve(&facts)
            .placements
            .iter()
            .any(|place| place.sealed)
    })
}

/// Adds the bridge to a launch AI Juggler is about to start, when the
/// user has it on for this project and profile: a new key in the
/// launch's environment (never its arguments), the socket served, and
/// the tool's own options and files from its adapter. Never blocks a
/// launch: anything that fails leaves it as it was, except that a launch
/// that doesn't get the tools as an MCP server leaves them out by its
/// adapter's own options (`leave_out`), so a server its tool keeps in
/// its home neither offers them nor asks.
pub fn prepare(
    state: &Arc<AppState>,
    adapter: &dyn HarnessAdapter,
    spec: &mut LaunchSpec,
    session: &SessionId,
    project: Option<&str>,
    account: &str,
) -> Prepared {
    let prepared = add(state, adapter, spec, session, project, account);
    if let Some((_, why)) = prepared.why_not() {
        leave_out(state, adapter, spec, account, why);
    }
    prepared
}

/// AJ-E3002 R3 (the rc18 walk, E3002-R3 step 12): a launch without the
/// tools gets what its adapter adds to leave them out
/// ([`juggler_adapter::ToolConfig::without_agent_tools`]): options and
/// variables only, nothing written.
fn leave_out(
    state: &Arc<AppState>,
    adapter: &dyn HarnessAdapter,
    spec: &mut LaunchSpec,
    account: &str,
    why: &str,
) {
    let off = juggler_adapter::BridgeOff {
        server: wire::SERVER_NAME.to_owned(),
        tools: wire::TOOLS.iter().map(|tool| (*tool).to_owned()).collect(),
        state_dir: account_folder(state, account),
        why: why.to_owned(),
    };
    if let Some(injection) = adapter.without_agent_tools(&off, spec) {
        injection.apply(spec);
    }
}

fn add(
    state: &Arc<AppState>,
    adapter: &dyn HarnessAdapter,
    spec: &mut LaunchSpec,
    session: &SessionId,
    project: Option<&str>,
    account: &str,
) -> Prepared {
    if let Err(why) = settings::enabled_for(state, project, account) {
        return Prepared::Not(why);
    }
    if !juggler_platform::local_ipc::SUPPORTED {
        return Prepared::Not("the agent tools aren't available on this system yet");
    }
    let Some(program) = state.agent_bridge.program() else {
        return Prepared::Not("the agent tools aren't in this build");
    };
    let Ok(socket) = server::ensure_serving(state) else {
        return Prepared::Not("the agent tools' socket couldn't be opened");
    };
    let dir = state.overlays_dir().join(OVERLAY).join(session.as_str());
    let bridge = BridgeLaunch {
        program: program.clone(),
        server: wire::SERVER_NAME.to_owned(),
        tools: wire::TOOLS.iter().map(|tool| (*tool).to_owned()).collect(),
        env_names: vec![wire::TOKEN_ENV.to_owned(), wire::SOCKET_ENV.to_owned()],
        dir: dir.clone(),
        state_dir: account_folder(state, account),
    };
    let injection = adapter.agent_bridge(&bridge, spec);
    if let Ok(injection) = &injection
        && write_launch_files(&state.overlays_dir().join(OVERLAY), &dir, &injection.files).is_err()
    {
        return Prepared::Not("the launch's files couldn't be written");
    }
    let ended = |id: &str| session_ended(state, id);
    let Some(token) = state.agent_bridge.mint(&state.data_dir, session, &ended) else {
        return Prepared::Not("no key could be made");
    };
    prune_overlays(state);
    put_bridge_env(spec, wire::TOKEN_ENV, token, &socket, &program);
    match injection {
        Ok(injection) => {
            injection.apply(spec);
            Prepared::Added
        }
        Err(why) => Prepared::CommandLine(why),
    }
}

/// The Account's folder, for a tool that keeps its server in its home;
/// empty when the Account isn't found (the adapter then refuses).
fn account_folder(state: &Arc<AppState>, account: &str) -> PathBuf {
    state
        .storage
        .lock()
        .ok()
        .and_then(|storage| {
            storage
                .accounts()
                .get(&juggler_core::model::AccountId::new(account))
                .ok()
        })
        .map(|found| found.state_dir)
        .unwrap_or_default()
}

/// At the app's start: serves the socket when the tools are on and
/// sessions that outlived the last run still hold keys; otherwise the
/// first launch that gets the bridge serves it.
pub fn resume(state: &Arc<AppState>) {
    let on = state
        .storage
        .lock()
        .is_ok_and(|storage| settings::read(&storage).on == Some(true));
    if on && !state.agent_bridge.sessions(&state.data_dir).is_empty() {
        let _ = server::ensure_serving(state);
    }
}

/// Whether a session is over (or unknown): its key no longer works.
pub(crate) fn session_ended(state: &Arc<AppState>, session: &str) -> bool {
    use juggler_core::model::SessionStatus;
    let Ok(storage) = state.storage.lock() else {
        return false;
    };
    storage
        .sessions()
        .get(&SessionId::new(session))
        .map_or(true, |record| {
            !matches!(
                record.status,
                SessionStatus::Starting
                    | SessionStatus::Running
                    | SessionStatus::WaitingUser
                    | SessionStatus::Stuck
            )
        })
}

/// Removes the launch folders of sessions that no longer hold a key.
fn prune_overlays(state: &Arc<AppState>) {
    let root = state.overlays_dir().join(OVERLAY);
    let keep: std::collections::HashSet<String> = state
        .agent_bridge
        .sessions(&state.data_dir)
        .into_iter()
        .collect();
    let Ok(entries) = std::fs::read_dir(&root) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_dir = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if is_dir && !keep.contains(&name) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Bridge, key_hash, socket_path};
    use juggler_core::model::SessionId;
    use std::path::Path;

    #[test]
    fn a_report_key_and_a_tools_key_never_stand_in_for_each_other() {
        let dir = tempfile::tempdir().unwrap();
        let bridge = Bridge::default();
        let session = SessionId::new("sess-1");
        let never = |_: &str| false;
        let tools = bridge.mint(dir.path(), &session, &never).unwrap();
        let reports = bridge.mint_reports(dir.path(), &session, &never).unwrap();
        assert_ne!(tools, reports);
        assert_eq!(bridge.session_of(dir.path(), &tools), Some(session.clone()));
        assert_eq!(
            bridge.session_of(dir.path(), &reports),
            None,
            "reports only"
        );
        assert_eq!(
            bridge.session_of_reports(dir.path(), &reports),
            Some(session.clone())
        );
        assert_eq!(
            bridge.session_of_reports(dir.path(), &tools),
            None,
            "tools only"
        );
        // A new key of one scope leaves the other's working.
        let tools_again = bridge.mint(dir.path(), &session, &never).unwrap();
        assert_eq!(
            bridge.session_of(dir.path(), &tools),
            None,
            "the old one stops"
        );
        assert_eq!(
            bridge.session_of(dir.path(), &tools_again),
            Some(session.clone())
        );
        assert_eq!(
            bridge.session_of_reports(dir.path(), &reports),
            Some(session)
        );
    }

    #[test]
    fn the_socket_is_per_data_folder_and_fits() {
        let path = socket_path(Path::new(
            "/Users/me/Library/Application Support/ai.figurehead.juggler",
        ))
        .unwrap();
        assert!(path.ends_with("agent/bridge.sock"));
        assert!(socket_path(&Path::new("/x").join("y".repeat(120))).is_none());
    }

    #[test]
    fn a_key_is_kept_only_as_its_hash() {
        let hash = key_hash("secret");
        assert_eq!(hash.len(), 64);
        assert!(!hash.contains("secret"));
    }
}
