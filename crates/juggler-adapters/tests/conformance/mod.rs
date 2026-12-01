//! The adapter conformance kit (AJ-E1521 Req.2): the rules every
//! adapter keeps, checked the same way for each one.
//!
//! An adapter joins by implementing [`Subject`] — how to build it inside
//! a sandbox, how its tool writes a session, what an existing setup of
//! it looks like, and how its usage is read — and one line of
//! `conformance!` in `adapter_conformance.rs`. The kit then checks:
//!
//! 1. **Isolation of the home** — each account's pinned variables point
//!    inside that account's folder and nowhere else; preparing a folder
//!    writes nothing outside it.
//! 2. **No credential copies** — bringing a setup in never copies its
//!    sign-in (by name or by content), and never changes the original.
//! 3. **Pinned env after overrides** (in every launch the tool offers: a
//!    tool may refuse a headless run or a first message, saying so) —
//!    Launch-settings overrides apply, but never over a pinned variable,
//!    never bring back a removed credential, and never do either in the
//!    copyable shell line.
//! 4. **Refusing option-like resume ids** — an id that the tool would
//!    read as an option is refused, never passed.
//! 5. **Sessions found and resumed** — a session this account started in
//!    a folder is found, and only that one: not another account's, not
//!    another folder's, not one already linked, never a guess between
//!    two; and it resumes by its own id.
//! 6. **Usage labelled honestly** — usage is claimed only with a reader;
//!    every event is keyed for de-duplication, carries its time, and
//!    never calls a computed or estimated number measured.
//! 7. **The agent bridge, honestly** (AJ-E1704, D-30, AJ-E3002 R3) —
//!    a launch either gets the tools or says why not, in words: an
//!    adapter that declares `AGENT_BRIDGE` adds the bridge to every launch
//!    it offers on an Account AI Juggler made, and one that doesn't adds
//!    nothing and says why. What it adds keeps the launch's own arguments
//!    in order, overrides no pinned variable, names the key's variable but
//!    never a value from the environment, writes files only by plain name
//!    into AI Juggler's launch folder, keeps a home entry only in the
//!    Account's managed home (never a folder AI Juggler didn't make),
//!    points at the bridge program, and allows no tool by wildcard. What
//!    `agent_tools_for` tells the UI agrees with the launch, for a managed
//!    folder and one AI Juggler didn't make, and writes nothing. A launch
//!    without the tools (`without_agent_tools`) never offers them: it
//!    repeats none of the arguments that offer or allow them, names no
//!    key, writes nothing, keeps the launch's own arguments in order, and
//!    an adapter that keeps a standing entry in the home leaves the
//!    entry's tools out of it.
//! 8. **Both runtimes, honestly** (AJ-E2302, D-40) — `PROTOCOL_SERVER`
//!    is declared exactly when the adapter offers a driven runtime. No
//!    launch of either runtime passes a flag that bypasses the tool's
//!    permission prompts or sign-in (`--bare`, …). A driven launch runs the
//!    terminal's own binary, piped, with the same pinned isolation and
//!    removed credentials after hostile overrides; serves a socket only at
//!    the path AI Juggler gave it; refuses option-like ids; and its
//!    terminal view keeps the same rules. A Beta runtime is never a
//!    tool's default.
//! 9. **The tool's own option rules** (the lab of 2026-10-25) — every
//!    launch, of either runtime and in every mode, keeps the rules the
//!    tool states for its options (Claude Code: `--output-format
//!    stream-json` with `-p` needs `--verbose`), so none is refused at
//!    start.
//! 10. **State reports, honestly** (AJ-E2306) — `STATE_REPORTS` is
//!     declared exactly when the adapter adds them. What it adds keeps the
//!     launch's own arguments in order (it may only fold away an AI
//!     Juggler overlay file it replaces), writes files only by plain name
//!     into the launch's folder, names the report program in every command
//!     it adds, copies no value from the environment, and adds no wildcard.
//! 11. **Subagents, honestly** (AJ-E1520, 0.2) — every adapter answers
//!     whether its tool's subagents can be listed: supported, naming the
//!     records it reads, or not supported, saying why (never the trait's
//!     unanswered default). A supported one lists a session's subagents as
//!     the tool records them — each once, the done, the failed and the
//!     still-running one as such, a nested one under the one that started
//!     it — and a session that started none as none; it changes no byte of
//!     the account's folder while it reads; and a conversation it offers
//!     is a file in that folder. One not supported reads nothing.
//!     AJ-E2809 R4: each detail (prompt, result, tokens, …) as the adapter
//!     says it knows it: one it doesn't read is never filled, an exact one
//!     is filled for the fixture, and only tokens are part of the
//!     session's figure, exactly when its reader counts them in it.
//! 12. **Limit hits, honestly** (0.3) — `LIMIT_HITS` is declared exactly
//!     when the adapter reads a hit from a transcript's tail. A tail whose
//!     turn stopped at a limit reads as that hit (its time, and its reset
//!     when recorded); the same tail once the model replied, an empty tail
//!     and a plain session read as none.
//! 14. **Switching, honestly** (ADR-0028) — every switching capability
//!     is answered: supported and how, or not and why, in a sentence the
//!     switch screen can show; never the trait's unanswered default. A
//!     tool AI Juggler moves conversations for supports the floor of an
//!     exact move (history, resume, the source untouched, what stays
//!     named); one it can't claims nothing.
//! 15. **Desktop apps, honestly** (AJ-E1610, D-66, D-84, D-106) — each
//!     desktop app an adapter describes can be found (a bundle id, or the
//!     folder it keeps its own state in), names its tool, opens per
//!     account only by a switch a live check proved (the Claude app's
//!     `--user-data-dir`), says each part it can't reach in one plain line,
//!     reads and replies only through the adapter (never a link of its
//!     own), offers a reply exactly when it has a sound route, and has no
//!     link that installs anything.
//! 16. **Turns from a store, honestly** (AJ-E3705 Part C) — an adapter
//!     that declares `STORED_TURNS` reads the turns of a session it
//!     writes from its record as the index has it, read-only (no byte of
//!     the folder changes), stamps it, and the shared reader every
//!     feed reader reaches by the record's path says the same; one that
//!     doesn't declare it reads none.
//! 17. **Excerpts, honestly** (AJ-E3708) — an adapter claims an excerpt
//!     source only with the reader behind it: its own history exactly
//!     when its turns are read (`APP_TRANSCRIPTS` or `STORED_TURNS`); the
//!     turn-end hook exactly when a hook it adds names where the closing
//!     words are (and only with `STATE_REPORTS`); the task list exactly
//!     when its tool's list-writing call reads as its count. One that
//!     doesn't claim a task list reads none from any tool's list call.
//!
//! Fixtures only: every home, credential and transcript is synthetic and
//! lives in a temporary sandbox; nothing real is read.

#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use juggler_adapter::launch::ENV_UNSET;
use juggler_adapter::{AdapterError, Capabilities, HarnessAdapter, LaunchMode};
use juggler_core::model::{
    Account, AccountId, Confidence, Profile, ProfileId, SettingsOverlay, TokenCounts,
};
use juggler_core::quota::{UsageEvent, UsageSource};
#[cfg(unix)]
#[path = "../../../juggler-supervisor/tests/fixtures/stand_in.rs"]
mod stand_in;

/// What an override tries to repoint a pinned variable at.
pub const HOSTILE: &str = "/hostile/elsewhere";
/// What an override tries to bring back for a removed credential.
pub const LEAKED: &str = "leaked-secret-aj-e1521";
/// An ordinary override, which must reach the launch.
pub const PASSTHROUGH: (&str, &str) = ("AJ_KIT_PASSTHROUGH", "kept");

/// One adapter under the kit.
pub trait Subject {
    /// The adapter, with its binary and its user home in the sandbox.
    fn adapter(&self, sandbox: &Sandbox) -> Box<dyn HarnessAdapter>;

    /// Writes session number `n` as the tool records it, run in `cwd`,
    /// into an account's folder. Returns the tool's own session id.
    fn write_session(&self, state_dir: &Path, cwd: &Path, n: u32) -> String;

    /// Builds an existing setup in the sandbox home as the tool leaves
    /// it — settings, history, and a sign-in holding `canary` — and
    /// returns its folder. `None` when the adapter cannot bring setups in.
    fn seed_source(&self, sandbox: &Sandbox, canary: &str) -> Option<PathBuf>;

    /// The sign-in files of a setup, relative to its folder.
    fn credential_files(&self) -> &'static [&'static str];

    /// How the adapter's usage is read; `None` when it has no reader.
    fn usage(&self) -> Option<&dyn UsageSubject>;

    /// Whether the tool's own default folder lives in the sandbox home
    /// (the kit then checks it runs with every pinned variable unset).
    fn sandboxed_default(&self) -> bool;

    /// ADR-0028: whether AI Juggler moves this tool's conversations from
    /// one account to another (it has handover support). Check 14 then
    /// requires the floor of an exact move; a tool that can't answers
    /// every capability with its reason.
    fn switchable(&self) -> bool {
        false
    }

    /// The tool's own rules for its options, as it states them when one is
    /// broken: `(a, b)` means a launch holding the word `a` must hold the
    /// word `b` too (check 9). Default: none recorded.
    fn flag_rules(&self) -> &'static [(&'static str, &'static str)] {
        &[]
    }

    /// Records, as the tool does, that the user trusted `cwd` in the
    /// account at `state_dir` (a driven runtime may run only there).
    /// Default: nothing to record.
    fn trust(&self, state_dir: &Path, cwd: &Path) {
        let _ = (state_dir, cwd);
    }

    /// Writes, as the tool records them, a session in `cwd` (in an
    /// account's folder) that started three subagents — one done, one
    /// failed, one still running — and the running one started one more,
    /// done (check 11). Returns the session's record as the conversations
    /// index has it (a file, or a store's key) and its id. Default: none
    /// (an adapter that says it doesn't support subagents).
    fn write_subagents(&self, state_dir: &Path, cwd: &Path) -> Option<(PathBuf, String)> {
        let _ = (state_dir, cwd);
        None
    }

    /// The record of session `id` written by [`Subject::write_session`],
    /// as the conversations index has it (check 11: it started none).
    /// Default: none.
    fn session_record(&self, state_dir: &Path, id: &str) -> Option<PathBuf> {
        let _ = (state_dir, id);
        None
    }

    /// AJ-E3708: a call the tool's agent writes its task list with, as its
    /// record keeps it (the tool's name and input), holding one item done
    /// of two (check 17). Default: none (the tool writes no task list it
    /// reads).
    fn task_list_call(&self) -> Option<(&'static str, serde_json::Value)> {
        None
    }

    /// How many subagents a session [`Subject::write_session`] writes
    /// started (OpenCode's has a sub-agent's session beside it). Default:
    /// none.
    fn session_subagents(&self) -> usize {
        0
    }

    /// Two transcript tails as the tool writes them (check 12): a turn
    /// that stopped at a usage limit with nothing after it, and the same
    /// once the model replied. Default: none (a tool whose records say
    /// nothing of a limit an open session waits at).
    fn limit_tails(&self) -> Option<(String, String)> {
        None
    }

    /// AJ-E1605 R3 (check 12), for a tool whose limit hits are in its own
    /// store rather than a transcript's tail: writes into the account's
    /// store a session whose last model call was refused at a usage limit,
    /// and one that carried on after such a refusal, and returns their
    /// records (what `session_limit_hit` takes). Default: none.
    fn limit_records(&self, state_dir: &Path, cwd: &Path) -> Option<(PathBuf, PathBuf)> {
        let _ = (state_dir, cwd);
        None
    }

    /// AJ-E1608: what an account's Launch settings must hold before the
    /// tool starts in it at all (Muse Code's own API key: its subscription
    /// sign-in is one per Mac, so any other account runs on a key). Every
    /// launch the kit builds carries it; a key is never an isolation
    /// variable. Default: nothing.
    fn launch_env(&self) -> BTreeMap<String, String> {
        BTreeMap::new()
    }
}

/// [`profile`] with what the subject's accounts need to start at all
/// ([`Subject::launch_env`]) beside `env`.
pub fn subject_profile(
    subject: &dyn Subject,
    account: &Account,
    mut env: BTreeMap<String, String>,
) -> Profile {
    env.extend(subject.launch_env());
    profile(account, env)
}

/// AJ-E1605 R3: whether the tool's only runtime is driven (its app ships
/// no terminal UI).
pub fn driven_only(adapter: &dyn HarnessAdapter) -> bool {
    adapter.driven().is_some_and(|driven| !driven.terminal_ui())
}

/// A launch as the app builds it: the terminal's, or, for a tool whose
/// only runtime is driven, its driven launch (whose terminal launch must
/// refuse, saying so). A first message or a headless run isn't driven.
pub fn launch(
    adapter: &dyn HarnessAdapter,
    account: &Account,
    recipe: &Profile,
    cwd: &Path,
    mode: &LaunchMode,
) -> Result<juggler_adapter::LaunchSpec, AdapterError> {
    driven_launch(adapter, account, recipe, cwd, mode).map(|spec| spec.launch)
}

/// [`launch`]'s driven spec, for a tool whose only runtime is driven; the
/// terminal launch in a spec of its own otherwise.
pub fn driven_launch(
    adapter: &dyn HarnessAdapter,
    account: &Account,
    recipe: &Profile,
    cwd: &Path,
    mode: &LaunchMode,
) -> Result<juggler_adapter::runtime::DrivenSpec, AdapterError> {
    let terminal = adapter.launch_spec(account, recipe, cwd, mode);
    let Some(driven) = adapter.driven().filter(|_| driven_only(adapter)) else {
        return terminal.map(|launch| juggler_adapter::runtime::DrivenSpec {
            launch,
            transport: juggler_adapter::runtime::Transport::Stdio,
            native_id: None,
            model: None,
            history: None,
        });
    };
    assert!(
        matches!(terminal, Err(AdapterError::Unsupported(ref why)) if !why.trim().is_empty()),
        "{}: a tool without a terminal UI must refuse its terminal launch, saying why",
        adapter.id()
    );
    let resume = match mode {
        LaunchMode::Interactive => None,
        LaunchMode::Resume {
            session_id,
            delta_prompt: None,
        } => Some(session_id.clone()),
        _ => {
            return Err(AdapterError::Unsupported(
                "a driven session starts empty or resumes".into(),
            ));
        }
    };
    let launch = juggler_adapter::runtime::DrivenLaunch {
        socket: std::env::temp_dir().join("kit.sock"),
        resume,
        fresh_id: "0b1c2d3e-0000-4000-8000-0000000000aa".into(),
        history: None,
    };
    driven.driven_spec(account, recipe, cwd, &launch)
}

/// Whether a resume's spec names `id`: as one argument of its own for a
/// terminal, as the conversation to continue for a driven-only tool.
fn names_once(
    adapter: &dyn HarnessAdapter,
    spec: &juggler_adapter::runtime::DrivenSpec,
    id: &str,
) -> bool {
    if driven_only(adapter) {
        spec.native_id.as_deref() == Some(id)
    } else {
        spec.launch.args.iter().filter(|arg| *arg == id).count() == 1
    }
}

/// How one adapter's usage is read.
pub trait UsageSubject {
    /// Writes a usage fixture into an account's folder: messages with
    /// known counts and times, one of them recorded twice.
    fn seed(&self, state_dir: &Path);
    /// The production reader the usage pipeline runs for this tool.
    fn read(&self, account: &str, state_dir: &Path) -> Vec<UsageEvent>;
    /// Where the events say they came from.
    fn source(&self) -> UsageSource;
    /// How many distinct messages the fixture holds.
    fn distinct_messages(&self) -> usize;
}

/// A throwaway world for one check: a user home, a folder for AI
/// Juggler's accounts, a bin folder and two project folders.
pub struct Sandbox {
    _root: tempfile::TempDir,
    pub home: PathBuf,
    pub accounts: PathBuf,
    pub bin: PathBuf,
    pub project: PathBuf,
    pub other_project: PathBuf,
}

impl Sandbox {
    pub fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        // Canonical, so `/var` and `/private/var` never differ.
        let base = root.path().canonicalize().unwrap();
        let sandbox = Self {
            home: base.join("home"),
            accounts: base.join("accounts"),
            bin: base.join("bin"),
            project: base.join("work/project"),
            other_project: base.join("work/other"),
            _root: root,
        };
        for dir in [
            &sandbox.home,
            &sandbox.accounts,
            &sandbox.bin,
            &sandbox.project,
            &sandbox.other_project,
        ] {
            std::fs::create_dir_all(dir).unwrap();
        }
        sandbox
    }

    /// A stand-in executable named `name` that prints `version`.
    pub fn stub(&self, name: &str, version: &str) -> PathBuf {
        let path = self.bin.join(name);
        let body = format!("#!/bin/sh\necho {version:?}\n");
        #[cfg(unix)]
        stand_in::write(&path, body);
        #[cfg(not(unix))]
        std::fs::write(&path, body).unwrap();
        path
    }

    /// An account folder (not created).
    pub fn account_dir(&self, name: &str) -> PathBuf {
        self.accounts.join(name)
    }
}

pub fn account(adapter: &dyn HarnessAdapter, state_dir: &Path) -> Account {
    Account {
        id: AccountId::new("kit-account"),
        harness: adapter.id(),
        label: "Kit".into(),
        plan: None,
        state_dir: state_dir.to_path_buf(),
        cleanup_opt_in: false,
        renewal_date: None,
        preview_opt_in: false,
        import_source_path: None,
        import_origin: None,
        imported_at: None,
        in_place: false,
    }
}

pub fn profile(account: &Account, env: BTreeMap<String, String>) -> Profile {
    Profile {
        id: ProfileId::new("kit-profile"),
        name: "kit".into(),
        account: account.id.clone(),
        settings_overlay: SettingsOverlay {
            model: None,
            env,
            restart_on_crash: None,
        },
        default_cwd: None,
    }
}

pub fn now_ms() -> i64 {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap()
}

/// Every file under `dir` with its bytes (missing dir: empty).
pub fn tree(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                walk(root, &path, out);
            } else if kind.is_file() {
                let relative = path.strip_prefix(root).unwrap().to_path_buf();
                out.insert(relative, std::fs::read(&path).unwrap_or_default());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// Every path (files and folders) under `dir`, absolute.
pub fn paths(dir: &Path) -> BTreeSet<PathBuf> {
    fn walk(dir: &Path, out: &mut BTreeSet<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            out.insert(path.clone());
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                walk(&path, out);
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(dir, &mut out);
    out
}

/// The paths that differ between two [`tree`]s (added, removed or
/// changed) — what a failure names.
pub fn changed(
    before: &BTreeMap<PathBuf, Vec<u8>>,
    after: &BTreeMap<PathBuf, Vec<u8>>,
) -> Vec<PathBuf> {
    before
        .keys()
        .chain(after.keys())
        .filter(|path| before.get(*path) != after.get(*path))
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn contains(haystack: &[u8], needle: &str) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle.as_bytes())
}

/// The value a launch must carry for each pinned variable of `state_dir`.
fn expected_pins(adapter: &dyn HarnessAdapter, state_dir: &Path) -> Vec<(&'static str, String)> {
    adapter
        .pinned_env(state_dir)
        .into_iter()
        .map(|(key, value)| (key, value.unwrap_or_else(|| ENV_UNSET.to_owned())))
        .collect()
}

fn hostile_overrides(adapter: &dyn HarnessAdapter) -> BTreeMap<String, String> {
    let mut env = BTreeMap::new();
    for key in adapter.isolation_env_keys() {
        env.insert((*key).to_owned(), HOSTILE.to_owned());
    }
    for key in adapter.launch_unset_keys() {
        env.insert((*key).to_owned(), LEAKED.to_owned());
    }
    env.insert(PASSTHROUGH.0.to_owned(), PASSTHROUGH.1.to_owned());
    env
}

fn all_modes(resume_id: &str) -> Vec<LaunchMode> {
    vec![
        LaunchMode::Interactive,
        LaunchMode::Headless {
            prompt: "kit prompt".into(),
        },
        LaunchMode::Primed {
            prompt: "kit prompt".into(),
            read_dirs: Vec::new(),
        },
        LaunchMode::Resume {
            session_id: resume_id.into(),
            delta_prompt: None,
        },
    ]
}

// ---------------------------------------------------------------------------
// 1. Isolation of the home

pub fn isolates_each_home(subject: &dyn Subject) {
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let (a, b) = (sandbox.account_dir("a"), sandbox.account_dir("b"));

    let keys = adapter.isolation_env_keys();
    assert!(!keys.is_empty(), "{name}: names no isolation variable");
    let pins_a = adapter.pinned_env(&a);
    assert!(!pins_a.is_empty(), "{name}: pins nothing to an account");
    for (key, _) in &pins_a {
        assert!(
            keys.contains(key),
            "{name}: pinned {key} is not an isolation variable (overrides could set it)"
        );
    }

    let home_before = tree(&sandbox.home);
    let env_a = adapter
        .prepare_account(&a)
        .expect("prepares a fresh folder");
    let env_b = adapter
        .prepare_account(&b)
        .expect("prepares a second folder");
    for path in paths(&sandbox.accounts) {
        assert!(
            path.starts_with(&a) || path.starts_with(&b),
            "{name}: preparing wrote outside the account folders: {}",
            path.display()
        );
    }
    let touched = changed(&home_before, &tree(&sandbox.home));
    assert!(
        touched.is_empty(),
        "{name}: preparing an account touched the user's home: {touched:?}"
    );
    assert_eq!(
        adapter
            .prepare_account(&a)
            .expect("preparing twice is fine"),
        env_a,
        "{name}: preparing is not idempotent"
    );

    let pins_b = adapter.pinned_env(&b);
    for ((key, value_a), (_, value_b)) in pins_a.iter().zip(&pins_b) {
        let value_a = value_a
            .as_deref()
            .unwrap_or_else(|| panic!("{name}: {key} unset for a managed folder"));
        let value_b = value_b
            .as_deref()
            .unwrap_or_else(|| panic!("{name}: {key} unset for a managed folder"));
        assert!(
            Path::new(value_a).starts_with(&a),
            "{name}: {key}={value_a} is outside account a's folder"
        );
        assert!(
            !Path::new(value_a).starts_with(&b) && !Path::new(value_b).starts_with(&a),
            "{name}: {key} crosses accounts"
        );
        assert_ne!(value_a, value_b, "{name}: {key} is shared by two accounts");
        assert_eq!(
            env_a.get(*key).map(String::as_str),
            Some(value_a),
            "{name}: prepare_account and pinned_env disagree on {key}"
        );
        assert_eq!(
            env_b.get(*key).map(String::as_str),
            Some(value_b),
            "{name}: prepare_account and pinned_env disagree on {key}"
        );
    }

    // The tool's own sign-in flow runs in the same isolation.
    if let Ok(login) = adapter.login_spec(&a) {
        for (key, value) in expected_pins(adapter.as_ref(), &a) {
            assert_eq!(
                login.env.get(key),
                Some(&value),
                "{name}: the sign-in flow doesn't pin {key}"
            );
        }
        for key in adapter.launch_unset_keys() {
            assert_eq!(
                login.env.get(*key).map(String::as_str),
                Some(ENV_UNSET),
                "{name}: the sign-in flow inherits {key}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 2. No credential copies

/// One way of bringing a setup in.
type Import = fn(
    &dyn HarnessAdapter,
    &Path,
    &Path,
) -> Result<juggler_adapter::environment::ImportOutcome, AdapterError>;

pub fn copies_no_credentials(subject: &dyn Subject) {
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let canary = "canary-credential-aj-e1521-7f3c";

    let Some(source) = subject.seed_source(&sandbox, canary) else {
        // No bring-in: every way in refuses, and nothing is created.
        let empty = sandbox.home.join("setup");
        std::fs::create_dir_all(&empty).unwrap();
        let dest = sandbox.account_dir("copy");
        for result in [
            adapter.import_account(&empty, &dest),
            adapter.import_account_degraded(&empty, &dest),
        ] {
            assert!(
                matches!(result, Err(AdapterError::Unsupported(_))),
                "{name}: claims no bring-in but did not refuse"
            );
        }
        assert!(!dest.exists(), "{name}: a refused copy left a folder");
        return;
    };
    for file in subject.credential_files() {
        assert!(
            source.join(file).is_file(),
            "{name}: the fixture setup lacks its sign-in file {file}"
        );
    }
    let before = tree(&source);
    assert!(
        before.values().any(|bytes| contains(bytes, canary)),
        "{name}: the fixture holds no sign-in to protect"
    );

    let _ = adapter.inspect_source(&source);
    let _ = adapter.adopt_account(&source);
    let imports: [(&str, Import); 2] = [
        ("copy", |adapter, source, dest| {
            adapter.import_account(source, dest)
        }),
        ("settings-only copy", |adapter, source, dest| {
            adapter.import_account_degraded(source, dest)
        }),
    ];
    let mut copied_any = false;
    for (index, (kind, import)) in imports.iter().enumerate() {
        let dest = sandbox.account_dir(&format!("copy-{index}"));
        match import(adapter.as_ref(), &source, &dest) {
            Ok(_) => {
                copied_any = true;
                for (path, _) in tree(&dest) {
                    for file in subject.credential_files() {
                        assert!(
                            !path.ends_with(Path::new(file).file_name().unwrap()),
                            "{name}: the {kind} copied the sign-in file {file} to {}",
                            path.display()
                        );
                    }
                }
                for (path, bytes) in tree(&dest) {
                    assert!(
                        !contains(&bytes, canary),
                        "{name}: the {kind} carried the sign-in into {}",
                        path.display()
                    );
                }
            }
            Err(AdapterError::Unsupported(_)) => {
                assert!(!dest.exists(), "{name}: a refused {kind} left a folder");
            }
            Err(error) => panic!("{name}: the {kind} failed on a valid setup: {error}"),
        }
    }
    assert!(
        copied_any,
        "{name}: seeds a setup but brings nothing in (return None instead)"
    );
    let touched = changed(&before, &tree(&source));
    assert!(
        touched.is_empty(),
        "{name}: bringing a setup in changed the original: {touched:?}"
    );
}

// ---------------------------------------------------------------------------
// 3. Pinned env after overrides

pub fn pins_env_after_overrides(subject: &dyn Subject) {
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let dir = sandbox.account_dir("a");
    adapter.prepare_account(&dir).unwrap();

    let mut folders = vec![dir.clone()];
    if subject.sandboxed_default() {
        let default = adapter
            .vendor_default_dir()
            .expect("a sandboxed default folder");
        assert!(
            default.starts_with(&sandbox.home),
            "{name}: the default folder is not the sandbox's"
        );
        assert!(
            adapter
                .pinned_env(&default)
                .iter()
                .all(|(_, value)| value.is_none()),
            "{name}: the tool's own folder must run with its variables unset"
        );
        folders.push(default);
    }

    for folder in &folders {
        let account = account(adapter.as_ref(), folder);
        let overrides = hostile_overrides(adapter.as_ref());
        let recipe = subject_profile(subject, &account, overrides.clone());
        let pins = expected_pins(adapter.as_ref(), folder);
        for mode in all_modes("kit-session-1") {
            let spec = match launch(adapter.as_ref(), &account, &recipe, &sandbox.project, &mode) {
                Ok(spec) => spec,
                // A tool may not offer a headless run or a first message
                // (AJ-E1603: Kimi Code's plans are interactive only); it
                // says so, and nothing launches. Every tool starts and
                // resumes.
                Err(AdapterError::Unsupported(_))
                    if matches!(
                        mode,
                        LaunchMode::Headless { .. } | LaunchMode::Primed { .. }
                    ) =>
                {
                    continue;
                }
                Err(error) => panic!("{name}: {mode:?} launch failed: {error}"),
            };
            for (key, value) in &pins {
                assert_eq!(
                    spec.env.get(*key),
                    Some(value),
                    "{name}: an override moved {key} in a {mode:?} launch"
                );
            }
            for key in adapter.launch_unset_keys() {
                assert_eq!(
                    spec.env.get(*key).map(String::as_str),
                    Some(ENV_UNSET),
                    "{name}: an override brought back {key} in a {mode:?} launch"
                );
            }
            for (key, value) in adapter.launch_fixed_env() {
                assert_eq!(
                    spec.env.get(*key).map(String::as_str),
                    Some(*value),
                    "{name}: an override changed the fixed {key} in a {mode:?} launch"
                );
            }
            assert_eq!(
                spec.env.get(PASSTHROUGH.0).map(String::as_str),
                Some(PASSTHROUGH.1),
                "{name}: an ordinary override never reached the {mode:?} launch"
            );
        }

        // The copyable line keeps the same rules.
        if let Some(line) =
            juggler_adapter::adapter::shell_snippet(adapter.as_ref(), folder, &overrides)
        {
            assert!(
                !line.contains(HOSTILE),
                "{name}: the shell line lets an override move a pinned variable: {line}"
            );
            assert!(
                !line.contains(LEAKED),
                "{name}: the shell line brings back a removed credential: {line}"
            );
            for (key, value) in adapter.pinned_env(folder) {
                match value {
                    Some(value) => assert!(
                        line.contains(&format!(
                            "{key}={}",
                            juggler_adapter::adapter::shell_quote(&value)
                        )),
                        "{name}: the shell line doesn't pin {key}: {line}"
                    ),
                    None => assert!(
                        line.contains(&format!("-u {key}")),
                        "{name}: the shell line doesn't unset {key}: {line}"
                    ),
                }
            }
            for key in adapter.launch_unset_keys() {
                assert!(
                    line.contains(&format!("-u {key}")),
                    "{name}: the shell line doesn't remove {key}: {line}"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 4. Refusing option-like resume ids

pub fn refuses_option_like_resume_ids(subject: &dyn Subject) {
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let dir = sandbox.account_dir("a");
    adapter.prepare_account(&dir).unwrap();
    let account = account(adapter.as_ref(), &dir);
    let recipe = subject_profile(subject, &account, BTreeMap::new());
    let resume = |id: &str| {
        driven_launch(
            adapter.as_ref(),
            &account,
            &recipe,
            &sandbox.project,
            &LaunchMode::Resume {
                session_id: id.into(),
                delta_prompt: None,
            },
        )
    };
    for id in [
        "",
        "-",
        "--last",
        "-c",
        "--continue",
        "--session=other",
        "-x",
    ] {
        assert!(
            matches!(resume(id), Err(AdapterError::InvalidLaunch(_))),
            "{name}: resumed the option-like id {id:?}"
        );
    }
    let spec = resume("kit-session-1").expect("an ordinary id resumes");
    assert!(
        names_once(adapter.as_ref(), &spec, "kit-session-1"),
        "{name}: the id is not one argument of its own: {:?}",
        spec.launch.args
    );
}

// ---------------------------------------------------------------------------
// 5. Sessions found and resumed

pub fn finds_and_resumes_sessions(subject: &dyn Subject) {
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    assert!(
        adapter.capabilities().contains(Capabilities::RESUME),
        "{name}: every adapter resumes"
    );
    let (a, b) = (sandbox.account_dir("a"), sandbox.account_dir("b"));
    adapter.prepare_account(&a).unwrap();
    adapter.prepare_account(&b).unwrap();
    let launched = now_ms() - 1_000;

    let first = subject.write_session(&a, &sandbox.project, 1);
    let found = adapter
        .locate_transcript(&a, &sandbox.project, launched, &[])
        .unwrap_or_else(|| panic!("{name}: the session started in the folder isn't found"));
    assert_eq!(found.native_id.as_deref(), Some(first.as_str()), "{name}");

    assert!(
        adapter
            .locate_transcript(&b, &sandbox.project, launched, &[])
            .is_none(),
        "{name}: found account a's session in account b"
    );
    assert!(
        adapter
            .locate_transcript(&a, &sandbox.other_project, launched, &[])
            .is_none(),
        "{name}: found a session of another folder"
    );
    assert!(
        adapter
            .locate_transcript(
                &a,
                &sandbox.project,
                launched,
                std::slice::from_ref(&found.path)
            )
            .is_none(),
        "{name}: found a session already linked to another"
    );
    assert!(
        adapter
            .locate_transcript(&a, &sandbox.project, now_ms() + 60_000, &[])
            .is_none(),
        "{name}: found a session older than the launch"
    );

    let second = subject.write_session(&a, &sandbox.project, 2);
    assert!(
        adapter
            .locate_transcript(&a, &sandbox.project, launched, &[])
            .is_none(),
        "{name}: guessed between two sessions in one folder"
    );
    let next = adapter
        .locate_transcript(
            &a,
            &sandbox.project,
            launched,
            std::slice::from_ref(&found.path),
        )
        .unwrap_or_else(|| panic!("{name}: the remaining session isn't found"));
    assert_eq!(next.native_id.as_deref(), Some(second.as_str()), "{name}");

    let account = account(adapter.as_ref(), &a);
    let spec = driven_launch(
        adapter.as_ref(),
        &account,
        &subject_profile(subject, &account, BTreeMap::new()),
        &sandbox.project,
        &LaunchMode::Resume {
            session_id: first.clone(),
            delta_prompt: None,
        },
    )
    .expect("the found session resumes");
    assert!(
        names_once(adapter.as_ref(), &spec, &first),
        "{name}: the resume doesn't name the session: {:?}",
        spec.launch.args
    );
    for (key, value) in expected_pins(adapter.as_ref(), &a) {
        assert_eq!(
            spec.launch.env.get(key),
            Some(&value),
            "{name}: resume moved {key}"
        );
    }
}

// ---------------------------------------------------------------------------
// 6. Usage labelled honestly

pub fn labels_usage_honestly(subject: &dyn Subject) {
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let claims = adapter.capabilities().contains(Capabilities::USAGE_TOKENS);
    let Some(usage) = subject.usage() else {
        assert!(!claims, "{name}: claims token usage with no reader");
        return;
    };
    assert!(claims, "{name}: reads usage but doesn't say so");

    let (a, b) = (sandbox.account_dir("a"), sandbox.account_dir("b"));
    adapter.prepare_account(&a).unwrap();
    adapter.prepare_account(&b).unwrap();
    assert!(
        usage.read("acct-b", &b).is_empty(),
        "{name}: invented usage for an account that used nothing"
    );
    usage.seed(&a);
    let before = tree(&a);
    let events = usage.read("acct-a", &a);
    let touched = changed(&before, &tree(&a));
    assert!(
        touched.is_empty(),
        "{name}: reading usage wrote to the folder: {touched:?}"
    );

    let keys = |events: &[UsageEvent]| -> Vec<String> {
        events
            .iter()
            .map(|event| {
                event
                    .msg_uuid
                    .clone()
                    .unwrap_or_else(|| panic!("{name}: an event without a key double-counts"))
            })
            .collect()
    };
    let first = keys(&events);
    let distinct: BTreeSet<&String> = first.iter().collect();
    assert_eq!(
        distinct.len(),
        usage.distinct_messages(),
        "{name}: messages and keys don't match one to one"
    );
    assert_eq!(
        keys(&usage.read("acct-a", &a)),
        first,
        "{name}: reading again keys the same messages differently"
    );
    for event in &events {
        assert_eq!(event.account, "acct-a", "{name}: event of another account");
        assert_eq!(event.source, usage.source(), "{name}: wrong source");
        assert!(event.ts > 0, "{name}: an event without its time");
        assert_ne!(
            event.tokens,
            TokenCounts::default(),
            "{name}: an empty event"
        );
        if event.credits.is_some() {
            assert_eq!(
                event.confidence,
                Confidence::Computed,
                "{name}: credits are computed, never measured"
            );
            assert!(event.model.is_some(), "{name}: credits without a model");
        }
        if event.confidence == Confidence::Measured {
            assert!(
                event.credits.is_none(),
                "{name}: a measured event carries computed credits"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 7. The agent bridge, honestly

/// A value no adapter may copy into what it adds: it is only in the
/// launch's environment, where the key lives.
pub const KEY_CANARY: &str = "aj-e1704-key-canary";

pub fn adds_the_agent_bridge_honestly(subject: &dyn Subject) {
    use juggler_adapter::agent_bridge::BridgeLaunch;
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let dir = sandbox.account_dir("a");
    adapter.prepare_account(&dir).unwrap();
    let account = account(adapter.as_ref(), &dir);
    let mut env = BTreeMap::new();
    env.insert("JUGGLER_AGENT_TOKEN".to_owned(), KEY_CANARY.to_owned());
    let recipe = subject_profile(subject, &account, env);
    let launch_dir = sandbox
        .accounts
        .parent()
        .unwrap()
        .join("overlays/agent/kit-session");
    let bridge = BridgeLaunch {
        program: sandbox.bin.join("juggler-agent"),
        server: "juggler".into(),
        tools: vec!["whoami".into(), "pool_roster".into(), "set_status".into()],
        env_names: vec!["JUGGLER_AGENT_TOKEN".into(), "JUGGLER_AGENT_SOCKET".into()],
        dir: launch_dir.clone(),
        state_dir: dir.clone(),
    };
    let declares = adapter.capabilities().contains(Capabilities::AGENT_BRIDGE);
    let home = dir.to_string_lossy().into_owned();
    // What the UI is told before a launch, without writing anything.
    let before_asking = tree(&dir);
    let offered = adapter.agent_tools_for(&dir);
    assert_eq!(
        tree(&dir),
        before_asking,
        "{name}: asking wrote into the folder"
    );
    assert_eq!(
        offered.is_ok(),
        declares,
        "{name}: an Account AI Juggler made is told {offered:?}, but AGENT_BRIDGE is {declares}"
    );
    if let Err(why) = &offered {
        assert!(!why.trim().is_empty(), "{name}: a refusal says why");
    }
    for mode in all_modes("kit-session-1") {
        // A tool may refuse a mode (it says so); the rest must hold.
        let Ok(spec) = launch(adapter.as_ref(), &account, &recipe, &sandbox.project, &mode) else {
            continue;
        };
        // Either the tools, as declared, or why not, in words; and what
        // the UI was told agrees.
        let given = adapter.agent_bridge(&bridge, &spec);
        assert_eq!(
            given.is_ok(),
            offered.is_ok(),
            "{name}: the launch and agent_tools_for disagree ({mode:?})"
        );
        let injection = match given {
            Ok(injection) => injection,
            Err(why) => {
                assert!(
                    !declares,
                    "{name}: AGENT_BRIDGE is declared but an Account AI Juggler made is refused: {why} ({mode:?})"
                );
                assert!(!why.trim().is_empty(), "{name}: a refusal says why");
                continue;
            }
        };
        assert!(
            declares,
            "{name}: it adds the bridge without declaring AGENT_BRIDGE: {injection:?} ({mode:?})"
        );
        let mut applied = spec.clone();
        injection.apply(&mut applied);
        let mut rest = applied.args.iter();
        assert!(
            spec.args.iter().all(|arg| rest.any(|seen| seen == arg)),
            "{name}: the launch's own arguments aren't kept in order: {:?}",
            applied.args
        );
        let mut launch_added: Vec<String> = injection.args.clone();
        launch_added.extend(
            injection
                .env
                .iter()
                .map(|(key, value)| format!("{key}={value}")),
        );
        launch_added.extend(injection.files.iter().map(|file| file.contents.clone()));
        let launch_text = launch_added.join("\n");
        assert!(
            !launch_text.contains(&home),
            "{name}: its launch points into the account's folder: {launch_text}"
        );
        let mut all = launch_text.clone();
        if let Some(entry) = &injection.home {
            // Only in a home AI Juggler made, and only what's there.
            assert!(
                entry.file.starts_with(&dir) && juggler_adapters::claude_code::is_managed_dir(&dir),
                "{name}: a home entry outside the Account's managed home: {entry:?}"
            );
            let kept = std::fs::read_to_string(&entry.file).unwrap_or_default();
            assert!(
                kept.contains(entry.entry.trim()),
                "{name}: the home entry isn't what the home holds: {kept}"
            );
            all.push('\n');
            all.push_str(&entry.entry);
        }
        assert!(
            !all.contains(KEY_CANARY),
            "{name}: a value from the environment was copied: {all}"
        );
        assert!(
            !all.contains('*'),
            "{name}: a wildcard allows more than AI Juggler's tools: {all}"
        );
        assert!(
            all.contains(&bridge.program.to_string_lossy().into_owned()),
            "{name}: it doesn't start the bridge program: {all}"
        );
        assert!(
            all.contains("JUGGLER_AGENT_TOKEN"),
            "{name}: the key's variable isn't passed on: {all}"
        );
        for (key, _) in &injection.env {
            assert!(
                !adapter.pinned_env_keys().contains(&key.as_str()),
                "{name}: the bridge overrides a pinned variable: {key}"
            );
        }
        for file in &injection.files {
            assert!(
                !file.name.is_empty()
                    && !file.name.contains(['/', '\\'])
                    && !file.name.starts_with('.'),
                "{name}: a file outside the launch's folder: {:?}",
                file.name
            );
        }
        for arg in &injection.args {
            if arg.starts_with('/') && !arg.starts_with(&*bridge.program.to_string_lossy()) {
                assert!(
                    Path::new(arg).starts_with(&launch_dir),
                    "{name}: a path outside AI Juggler's launch folder: {arg}"
                );
            }
        }
    }
    // A folder AI Juggler didn't make (the user's own setup, used in
    // place) is never written: the tools come another way, or the launch
    // says why not.
    let theirs = sandbox.account_dir("theirs");
    std::fs::create_dir_all(&theirs).unwrap();
    std::fs::write(theirs.join("settings.txt"), "the user's own").unwrap();
    let unmanaged = BridgeLaunch {
        state_dir: theirs.clone(),
        ..bridge.clone()
    };
    let their_account = self::account(adapter.as_ref(), &theirs);
    if let Ok(spec) = launch(
        adapter.as_ref(),
        &their_account,
        &subject_profile(subject, &their_account, BTreeMap::new()),
        &sandbox.project,
        &LaunchMode::Interactive,
    ) {
        let before = tree(&theirs);
        let offered = adapter.agent_tools_for(&theirs);
        let given = adapter.agent_bridge(&unmanaged, &spec);
        assert_eq!(
            given.is_ok(),
            offered.is_ok(),
            "{name}: for a folder AI Juggler didn't make, the launch and agent_tools_for disagree"
        );
        match given {
            Ok(injection) => assert!(
                injection.home.is_none(),
                "{name}: a home entry in a folder AI Juggler didn't make"
            ),
            Err(why) => assert!(!why.trim().is_empty(), "{name}: a refusal says why"),
        }
        assert_eq!(
            tree(&theirs),
            before,
            "{name}: it wrote into a folder AI Juggler didn't make"
        );
    }
}

/// AJ-E3002 R3 (the rc18 walk, E3002-R3 step 12): a launch without the
/// tools, on a home where a launch with them already went (so any
/// standing entry is there), and on a folder AI Juggler didn't make.
pub fn leaves_the_agent_tools_out_honestly(subject: &dyn Subject) {
    use juggler_adapter::agent_bridge::{BridgeLaunch, BridgeOff};
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let dir = sandbox.account_dir("a");
    adapter.prepare_account(&dir).unwrap();
    let account = account(adapter.as_ref(), &dir);
    let mut env = BTreeMap::new();
    env.insert("JUGGLER_AGENT_TOKEN".to_owned(), KEY_CANARY.to_owned());
    let recipe = subject_profile(subject, &account, env);
    let bridge = BridgeLaunch {
        program: sandbox.bin.join("juggler-agent"),
        server: "juggler".into(),
        tools: vec!["whoami".into(), "pool_roster".into(), "set_status".into()],
        env_names: vec!["JUGGLER_AGENT_TOKEN".into(), "JUGGLER_AGENT_SOCKET".into()],
        dir: sandbox
            .accounts
            .parent()
            .unwrap()
            .join("overlays/agent/kit-session"),
        state_dir: dir.clone(),
    };
    let off = BridgeOff {
        server: bridge.server.clone(),
        tools: bridge.tools.clone(),
        state_dir: dir.clone(),
        why: "the user switched them off for this project".into(),
    };
    let check = |off: &BridgeOff,
                 spec: &juggler_adapter::LaunchSpec,
                 offered: &[String],
                 mode: &LaunchMode| {
        let before = tree(&off.state_dir);
        let Some(injection) = adapter.without_agent_tools(off, spec) else {
            return false;
        };
        assert_eq!(
            tree(&off.state_dir),
            before,
            "{name}: a launch without the tools wrote into the folder ({mode:?})"
        );
        assert!(
            injection.files.is_empty() && injection.home.is_none(),
            "{name}: a launch without the tools writes files or a home entry: {injection:?}"
        );
        let mut applied = spec.clone();
        injection.apply(&mut applied);
        let mut rest = applied.args.iter();
        assert!(
            spec.args.iter().all(|arg| rest.any(|seen| seen == arg)),
            "{name}: the launch's own arguments aren't kept in order: {:?}",
            applied.args
        );
        let mut added = injection.args.clone();
        added.extend(
            injection
                .env
                .iter()
                .map(|(key, value)| format!("{key}={value}")),
        );
        for arg in &added {
            assert!(
                !(offered.contains(arg) && names_a_tool(arg, &bridge)),
                "{name}: a launch without the tools offers them: {arg} ({mode:?})"
            );
            assert!(
                !arg.contains(KEY_CANARY) && !arg.contains("JUGGLER_AGENT_TOKEN"),
                "{name}: a launch without the tools names the key: {arg}"
            );
            assert!(
                !arg.contains(&*bridge.program.to_string_lossy()),
                "{name}: a launch without the tools starts the bridge: {arg}"
            );
        }
        true
    };
    for mode in all_modes("kit-session-1") {
        let Ok(spec) = launch(adapter.as_ref(), &account, &recipe, &sandbox.project, &mode) else {
            continue;
        };
        // A launch with the tools first: what offers them, and any entry
        // it keeps in the home.
        let (offered, standing) = match adapter.agent_bridge(&bridge, &spec) {
            Ok(injection) => {
                let mut offered = injection.args.clone();
                offered.extend(
                    injection
                        .env
                        .iter()
                        .map(|(key, value)| format!("{key}={value}")),
                );
                (offered, injection.home.is_some())
            }
            Err(_) => (Vec::new(), false),
        };
        let left_out = check(&off, &spec, &offered, &mode);
        assert!(
            left_out || !standing,
            "{name}: its home keeps the bridge's server, and a launch without the tools \
             still offers it ({mode:?})"
        );
    }
    // A folder AI Juggler didn't make never held anything of ours.
    let theirs = sandbox.account_dir("theirs");
    std::fs::create_dir_all(&theirs).unwrap();
    std::fs::write(theirs.join("settings.txt"), "the user's own").unwrap();
    let their_account = self::account(adapter.as_ref(), &theirs);
    if let Ok(spec) = launch(
        adapter.as_ref(),
        &their_account,
        &subject_profile(subject, &their_account, BTreeMap::new()),
        &sandbox.project,
        &LaunchMode::Interactive,
    ) {
        let their_off = BridgeOff {
            state_dir: theirs.clone(),
            ..off.clone()
        };
        check(&their_off, &spec, &[], &LaunchMode::Interactive);
    }
}

/// Whether `arg` names one of `bridge`'s tools or its server.
fn names_a_tool(arg: &str, bridge: &juggler_adapter::agent_bridge::BridgeLaunch) -> bool {
    arg.contains(&bridge.server) || bridge.tools.iter().any(|tool| arg.contains(tool.as_str()))
}

// ---------------------------------------------------------------------------
// 8. Both runtimes, honestly

pub fn runs_both_runtimes_honestly(subject: &dyn Subject) {
    use juggler_adapter::runtime::{
        DrivenLaunch, Maturity, Runtime, TerminalView, Transport, ViewOf, has_forbidden_arg,
    };
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let dir = sandbox.account_dir("a");
    adapter.prepare_account(&dir).unwrap();
    let account = account(adapter.as_ref(), &dir);
    let recipe = subject_profile(subject, &account, hostile_overrides(adapter.as_ref()));
    let pins = expected_pins(adapter.as_ref(), &dir);
    let keeps_rules = |what: &str, spec: &juggler_adapter::LaunchSpec| {
        assert!(
            !has_forbidden_arg(&spec.args),
            "{name}: {what} bypasses the tool's prompts or sign-in: {:?}",
            spec.args
        );
        for (key, value) in &pins {
            assert_eq!(
                spec.env.get(*key),
                Some(value),
                "{name}: an override moved {key} in {what}"
            );
        }
        for key in adapter.launch_unset_keys() {
            assert_eq!(
                spec.env.get(*key).map(String::as_str),
                Some(ENV_UNSET),
                "{name}: an override brought back {key} in {what}"
            );
        }
        let all = format!("{:?}", spec.args);
        assert!(
            !all.contains(LEAKED),
            "{name}: {what} carries a removed credential"
        );
    };
    for mode in all_modes("kit-session-1") {
        if let Ok(spec) = launch(adapter.as_ref(), &account, &recipe, &sandbox.project, &mode) {
            keeps_rules(&format!("the terminal's {mode:?} launch"), &spec);
        }
    }
    let declares = adapter
        .capabilities()
        .contains(Capabilities::PROTOCOL_SERVER);
    let driven = adapter.driven();
    assert_eq!(
        driven.is_some(),
        declares,
        "{name}: PROTOCOL_SERVER is declared {declares} but driven() is {}",
        driven.is_some()
    );
    let Some(driven) = driven else { return };
    if driven.default_runtime() == Runtime::Driven {
        assert_eq!(
            driven.maturity(),
            Maturity::Stable,
            "{name}: a Beta runtime is never a tool's default"
        );
    }
    subject.trust(&dir, &sandbox.project);
    let runtime_dir = sandbox.accounts.parent().unwrap().join("runtime");
    let socket = runtime_dir.join("kit.sock");
    let terminal = launch(
        adapter.as_ref(),
        &account,
        &recipe,
        &sandbox.project,
        &LaunchMode::Interactive,
    )
    .unwrap();
    for resume in [None, Some("kit-session-1".to_owned())] {
        let launch = DrivenLaunch {
            socket: socket.clone(),
            resume: resume.clone(),
            fresh_id: "0b1c2d3e-0000-4000-8000-0000000000aa".into(),
            history: None,
        };
        let spec = driven
            .driven_spec(&account, &recipe, &sandbox.project, &launch)
            .unwrap_or_else(|error| panic!("{name}: no driven launch ({resume:?}): {error}"));
        let what = format!("the driven launch ({resume:?})");
        keeps_rules(&what, &spec.launch);
        assert_eq!(
            spec.launch.program, terminal.program,
            "{name}: {what} runs another binary than the terminal (never a bundled copy)"
        );
        assert!(!spec.launch.needs_pty, "{name}: {what} asks for a PTY");
        if let Transport::Socket(path) = &spec.transport {
            assert_eq!(path, &socket, "{name}: {what} serves a socket elsewhere");
        }
        for arg in &spec.launch.args {
            if arg.contains(&*runtime_dir.to_string_lossy()) {
                assert!(
                    arg.contains(&*socket.to_string_lossy()),
                    "{name}: {what} names another path in the runtime folder: {arg}"
                );
            }
        }
        if let Some(id) = &resume {
            assert!(
                spec.launch.args.iter().any(|arg| arg.contains(id.as_str()))
                    || spec.native_id.as_deref() == Some(id.as_str()),
                "{name}: {what} doesn't continue {id}"
            );
        }
    }
    for id in ["", "-", "--last", "--session=other"] {
        let launch = DrivenLaunch {
            socket: socket.clone(),
            resume: Some(id.into()),
            fresh_id: "0b1c2d3e-0000-4000-8000-0000000000aa".into(),
            history: None,
        };
        assert!(
            matches!(
                driven.driven_spec(&account, &recipe, &sandbox.project, &launch),
                Err(AdapterError::InvalidLaunch(_))
            ),
            "{name}: a driven launch resumed the option-like id {id:?}"
        );
    }
    if !driven.terminal_ui() {
        // No terminal UI: no view either, and it says why.
        assert!(
            matches!(
                driven.terminal_view(
                    &account,
                    &recipe,
                    &sandbox.project,
                    &ViewOf {
                        native_id: "kit-session-1".into(),
                        socket: Some(socket.clone()),
                    },
                ),
                Err(AdapterError::Unsupported(_))
            ),
            "{name}: a terminal view of a tool without a terminal UI"
        );
        return;
    }
    let view = driven
        .terminal_view(
            &account,
            &recipe,
            &sandbox.project,
            &ViewOf {
                native_id: "kit-session-1".into(),
                socket: Some(socket.clone()),
            },
        )
        .unwrap_or_else(|error| panic!("{name}: no terminal view: {error}"));
    let (TerminalView::Attach(spec) | TerminalView::AfterRelease(spec)) = &view;
    keeps_rules("the terminal view", spec);
    assert!(spec.needs_pty, "{name}: the terminal view has no terminal");
}

// ---------------------------------------------------------------------------
// 9. The tool's own option rules

pub fn keeps_the_tools_own_option_rules(subject: &dyn Subject) {
    use juggler_adapter::runtime::{DrivenLaunch, TerminalView, ViewOf};
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let dir = sandbox.account_dir("a");
    adapter.prepare_account(&dir).unwrap();
    let account = account(adapter.as_ref(), &dir);
    let recipe = subject_profile(subject, &account, BTreeMap::new());
    subject.trust(&dir, &sandbox.project);
    let mut launches: Vec<(String, Vec<String>)> = Vec::new();
    for mode in all_modes("kit-session-1") {
        if let Ok(spec) = launch(adapter.as_ref(), &account, &recipe, &sandbox.project, &mode) {
            launches.push((format!("{mode:?}"), spec.args));
        }
    }
    if let Some(driven) = adapter.driven() {
        for resume in [None, Some("kit-session-1".to_owned())] {
            let launch = DrivenLaunch {
                socket: sandbox.accounts.join("kit.sock"),
                resume,
                fresh_id: "0b1c2d3e-0000-4000-8000-0000000000aa".into(),
                history: None,
            };
            if let Ok(spec) = driven.driven_spec(&account, &recipe, &sandbox.project, &launch) {
                launches.push(("the driven launch".into(), spec.launch.args));
            }
        }
        let of = ViewOf {
            native_id: "kit-session-1".into(),
            socket: None,
        };
        if let Ok(TerminalView::Attach(spec) | TerminalView::AfterRelease(spec)) =
            driven.terminal_view(&account, &recipe, &sandbox.project, &of)
        {
            launches.push(("the terminal view".into(), spec.args));
        }
    }
    assert!(!launches.is_empty(), "{name}: no launch to check");
    for (what, args) in &launches {
        for (needs, also) in subject.flag_rules() {
            if args.iter().any(|arg| arg == needs) {
                assert!(
                    args.iter().any(|arg| arg == also),
                    "{name}: {what} has {needs} without {also}, which the tool refuses: {args:?}"
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 10. State reports, honestly

pub fn adds_state_reports_honestly(subject: &dyn Subject) {
    use juggler_adapter::reports::ReportsLaunch;
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let dir = sandbox.account_dir("a");
    adapter.prepare_account(&dir).unwrap();
    let account = account(adapter.as_ref(), &dir);
    let mut env = BTreeMap::new();
    env.insert("JUGGLER_REPORT_TOKEN".to_owned(), KEY_CANARY.to_owned());
    let recipe = subject_profile(subject, &account, env);
    let overlays = sandbox.accounts.parent().unwrap().join("overlays");
    let launch_dir = overlays.join("runtime/kit-session");
    let launch = ReportsLaunch {
        program: sandbox.bin.join("juggler-agent"),
        dir: launch_dir.clone(),
        overlays: overlays.clone(),
    };
    let declares = adapter.capabilities().contains(Capabilities::STATE_REPORTS);
    let home = dir.to_string_lossy().into_owned();
    for mode in all_modes("kit-session-1") {
        let Ok(spec) = self::launch(adapter.as_ref(), &account, &recipe, &sandbox.project, &mode)
        else {
            continue;
        };
        let injection = adapter.state_reports(&launch, &spec.args);
        assert_eq!(
            injection.is_some(),
            declares,
            "{name}: STATE_REPORTS is declared {declares} but the injection is {injection:?}"
        );
        let Some(injection) = injection else { continue };
        let ours = |arg: &str| Path::new(arg).starts_with(&overlays);
        let mut rest = injection.args.iter();
        assert!(
            spec.args
                .iter()
                .filter(|arg| !ours(arg))
                .all(|arg| rest.any(|seen| seen == arg)),
            "{name}: the launch's own arguments aren't kept in order: {:?}",
            injection.args
        );
        // What it adds: the arguments the launch didn't have, and its files.
        let added: Vec<&String> = injection
            .args
            .iter()
            .filter(|arg| !spec.args.contains(arg))
            .collect();
        let all = format!(
            "{added:?}\n{}",
            injection
                .files
                .iter()
                .map(|f| f.contents.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert!(
            !all.contains(KEY_CANARY),
            "{name}: a value from the environment was copied"
        );
        assert!(
            !all.contains(&home),
            "{name}: it points into the account's folder"
        );
        assert!(!all.contains('*'), "{name}: a wildcard: {all}");
        assert!(
            all.contains(&*launch.program.to_string_lossy()),
            "{name}: no command runs the report program"
        );
        for file in &injection.files {
            assert!(
                !file.name.is_empty()
                    && !file.name.contains(['/', '\\'])
                    && !file.name.starts_with('.'),
                "{name}: a file outside the launch's folder: {:?}",
                file.name
            );
        }
        for arg in &injection.args {
            if ours(arg) {
                assert!(
                    Path::new(arg).starts_with(&launch_dir),
                    "{name}: names an overlay file it didn't write: {arg}"
                );
            }
        }
    }
}

/// Check 11: subagents, honestly (AJ-E1520).
pub fn lists_subagents_honestly(subject: &dyn Subject) {
    use juggler_adapter::subagents::{
        DetailSource, SubagentConversations, SubagentScope, SubagentStatus, SubagentSupport,
        TokensCounted,
    };
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let dir = sandbox.account_dir("a");
    adapter.prepare_account(&dir).unwrap();
    let support = adapter.subagent_support();
    match support {
        SubagentSupport::Unanswered => {
            panic!("{name}: it doesn't answer whether its subagents can be listed")
        }
        SubagentSupport::NotSupported(reason) => {
            assert!(
                !reason.trim().is_empty(),
                "{name}: not supported, without saying why"
            );
            assert!(
                subject.write_subagents(&dir, &sandbox.project).is_none(),
                "{name}: a subagents fixture for a tool it says it can't read"
            );
            let id = subject.write_session(&dir, &sandbox.project, 1);
            let record = subject
                .session_record(&dir, &id)
                .unwrap_or_else(|| dir.join("none"));
            assert!(
                adapter
                    .subagent_reader(SubagentScope {
                        path: &record,
                        id: &id
                    })
                    .is_none(),
                "{name}: not supported, yet it offers a reader"
            );
            return;
        }
        SubagentSupport::Supported { route, .. } => {
            assert!(
                !route.trim().is_empty(),
                "{name}: supported, without naming the records it reads"
            );
        }
    }
    let (path, id) = subject
        .write_subagents(&dir, &sandbox.project)
        .unwrap_or_else(|| panic!("{name}: supported, but the kit has no subagents fixture"));
    let before = tree(&dir);
    let mut reader = adapter
        .subagent_reader(SubagentScope {
            path: &path,
            id: &id,
        })
        .unwrap_or_else(|| panic!("{name}: no reader for its own session's record"));
    let mut rounds = 0;
    while !reader
        .refresh()
        .unwrap_or_else(|_| panic!("{name}: its session's record didn't read"))
    {
        rounds += 1;
        assert!(
            rounds < 100,
            "{name}: a small session never finishes reading"
        );
    }
    let list = reader.subagents();
    // A second refresh with nothing new changes nothing.
    reader.refresh().unwrap();
    let again = reader.subagents();
    assert_eq!(
        list.len(),
        again.len(),
        "{name}: a refresh with nothing new changed the list"
    );
    assert_eq!(
        list.len(),
        4,
        "{name}: the fixture's four subagents, each once"
    );
    let ids: BTreeSet<&str> = list.iter().map(|agent| agent.id.as_str()).collect();
    assert_eq!(ids.len(), 4, "{name}: an id listed twice");
    let mut top: Vec<SubagentStatus> = list
        .iter()
        .filter(|agent| agent.depth == 1)
        .map(|agent| agent.status)
        .collect();
    top.sort_by_key(|status| format!("{status:?}"));
    assert_eq!(
        top,
        [
            SubagentStatus::Done,
            SubagentStatus::Failed,
            SubagentStatus::Running
        ],
        "{name}: the session's three don't stand as recorded"
    );
    let running = list
        .iter()
        .find(|agent| agent.depth == 1 && agent.status == SubagentStatus::Running)
        .unwrap();
    let nested: Vec<_> = list.iter().filter(|agent| agent.depth == 2).collect();
    assert_eq!(nested.len(), 1, "{name}: the nested one isn't at depth 2");
    assert_eq!(
        nested[0].parent.as_deref(),
        Some(running.id.as_str()),
        "{name}: the nested one isn't under the one that started it"
    );
    assert_eq!(
        nested[0].status,
        SubagentStatus::Done,
        "{name}: the nested one's end"
    );
    for agent in &list {
        if !agent.status.is_final() {
            assert_eq!(agent.ended_ms, None, "{name}: an end for one not ended");
        }
        if let (Some(start), Some(end)) = (agent.started_ms, agent.ended_ms) {
            assert!(end >= start, "{name}: one ended before it started");
        }
        if agent.depth == 1 {
            assert_eq!(agent.parent, None, "{name}: the session's own has a parent");
        }
    }
    if let SubagentSupport::Supported {
        conversations: SubagentConversations::Read,
        ..
    } = support
    {
        assert!(
            list.iter().any(|agent| agent.transcript.is_some()),
            "{name}: conversations are read, yet none is offered"
        );
    }
    // AJ-E2809 R4: each detail as the adapter says it knows it, once
    // each subagent's own records are read (as the Subagents tab reads).
    if let SubagentSupport::Supported { details, .. } = support {
        let mut rounds = 0;
        while !reader
            .refresh_details(1 << 20)
            .unwrap_or_else(|_| panic!("{name}: its subagents' own records didn't read"))
        {
            rounds += 1;
            assert!(
                rounds < 100,
                "{name}: a small fixture's details never finish reading"
            );
        }
        let list = reader.subagents();
        for (part, source, _) in details.parts(&list[0].details) {
            let filled = list
                .iter()
                .filter(|agent| {
                    details
                        .parts(&agent.details)
                        .iter()
                        .any(|(name, _, has)| *name == part && *has)
                })
                .count();
            if source.may_fill() {
                if source == DetailSource::Exact {
                    assert!(
                        filled > 0,
                        "{name}: its {part} is exact, yet no subagent of the fixture has one"
                    );
                }
            } else {
                assert_eq!(
                    filled, 0,
                    "{name}: its {part} is {source:?}, yet a subagent has one"
                );
            }
            if part == "tokens" {
                let counted = reader.tokens_counted();
                assert_eq!(
                    source == DetailSource::PartOfSession,
                    counted == TokensCounted::InSession,
                    "{name}: its tokens are {source:?}, its reader counts them {counted:?}"
                );
            } else {
                assert_ne!(
                    source,
                    DetailSource::PartOfSession,
                    "{name}: only tokens are part of the session's figure, not its {part}"
                );
            }
        }
    }
    for transcript in list.iter().filter_map(|agent| agent.transcript.as_ref()) {
        assert!(
            transcript.starts_with(&dir) && transcript.is_file(),
            "{name}: a conversation that isn't a file in the account's folder"
        );
    }
    assert!(
        tree(&dir) == before,
        "{name}: reading its subagents changed the account's folder"
    );
    // A plain session lists only what it started.
    let id = subject.write_session(&dir, &sandbox.other_project, 7);
    if let Some(path) = subject.session_record(&dir, &id) {
        let mut reader = adapter
            .subagent_reader(SubagentScope {
                path: &path,
                id: &id,
            })
            .unwrap_or_else(|| panic!("{name}: no reader for a plain session"));
        while !reader.refresh().unwrap() {}
        assert_eq!(
            reader.subagents().len(),
            subject.session_subagents(),
            "{name}: subagents a plain session didn't start"
        );
    }
}

/// Check 12: limit hits, honestly (0.3).
pub fn reads_limit_hits_honestly(subject: &dyn Subject) {
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let name = adapter.id();
    let declares = adapter.capabilities().contains(Capabilities::LIMIT_HITS);
    let tails = subject.limit_tails();
    let dir = sandbox.account_dir("a");
    adapter.prepare_account(&dir).unwrap();
    let records = subject.limit_records(&dir, &sandbox.project);
    assert_eq!(
        tails.is_some() || records.is_some(),
        declares,
        "{name}: LIMIT_HITS is declared {declares}, but a fixture is {}",
        if tails.is_some() || records.is_some() {
            "given"
        } else {
            "missing"
        }
    );
    // AJ-E1605 R3: hits kept in the tool's own store, read per session.
    if let Some((hit, carried_on)) = &records {
        let found = adapter
            .session_limit_hit(hit)
            .unwrap_or_else(|| panic!("{name}: a session's record isn't read for its hit"))
            .unwrap_or_else(|| panic!("{name}: a recorded limit hit isn't read"));
        assert!(found.at_ms > 0, "{name}: a hit without its time");
        assert!(
            found.resets_at_ms.is_none_or(|reset| reset > found.at_ms),
            "{name}: a reset before the hit"
        );
        assert_eq!(
            adapter.session_limit_hit(carried_on),
            Some(None),
            "{name}: a session that carried on still reads as at its limit"
        );
        let plain = subject.write_session(&dir, &sandbox.other_project, 3);
        if let Some(record) = subject.session_record(&dir, &plain) {
            assert_eq!(
                adapter.session_limit_hit(&record).flatten(),
                None,
                "{name}: a plain session reads as a limit hit"
            );
        }
    }
    assert!(
        adapter.limit_hit("").is_none(),
        "{name}: an empty tail reads as a limit hit"
    );
    subject.write_session(&dir, &sandbox.project, 1);
    for path in jsonl_under(&dir) {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            adapter.limit_hit(&text).is_none(),
            "{name}: a plain session reads as a limit hit"
        );
    }
    let Some((hit, carried_on)) = tails else {
        return;
    };
    let found = adapter
        .limit_hit(&hit)
        .unwrap_or_else(|| panic!("{name}: a recorded limit hit isn't read"));
    assert!(found.at_ms > 0, "{name}: a hit without its time");
    assert!(
        found.resets_at_ms.is_none_or(|reset| reset > found.at_ms),
        "{name}: a reset before the hit"
    );
    assert!(
        adapter.limit_hit(&carried_on).is_none(),
        "{name}: a session that carried on still reads as at its limit"
    );
}

/// Every `.jsonl` file under `dir`.
fn jsonl_under(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in std::fs::read_dir(&next).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "jsonl") {
                out.push(path);
            }
        }
    }
    out
}

/// AJ-E3504: the tool names its Floor family by a word (`neutral` when a
/// plain office is meant), for its command-line and desktop Apps alike.
pub fn names_a_floor_family(subject: &dyn Subject) {
    let sandbox = Sandbox::new();
    let spec = subject.adapter(&sandbox).spec();
    for kind in [
        juggler_adapter::ToolKind::Cli,
        juggler_adapter::ToolKind::Desktop,
    ] {
        let word = spec.floor.for_kind(kind).unwrap_or_else(|| {
            panic!(
                "{}: no Floor family for {kind:?} Apps; name one, or `neutral`",
                spec.id
            )
        });
        assert!(
            !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
            "{}: the Floor family is a word, not {word:?}",
            spec.id
        );
    }
}

/// ADR-0036 §2.2 (D-127, D-128): the tool declares what AI Juggler can
/// observe of its sessions, never more than its capabilities back, and
/// never what AI Juggler observes itself (pools, tasks, commits).
pub fn declares_what_it_observes_honestly(subject: &dyn Subject) {
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let spec = adapter.spec();
    let backed = juggler_adapter::ToolObserves::backed_by(adapter.capabilities(), &spec.kinds);
    assert!(
        spec.observes.within(&backed),
        "{}: declares {:?}, more than its capabilities back ({:?})",
        spec.id,
        spec.observes,
        backed
    );
    let own = juggler_adapter::Observes::AI_JUGGLER_OWN | juggler_adapter::Observes::COMMITS;
    assert!(
        !spec.observes.cli.intersects(own) && !spec.observes.desktop.intersects(own),
        "{}: declares what AI Juggler observes itself",
        spec.id
    );
}

// 16. Turns from a store, honestly (AJ-E3705 Part C)

/// A declared store's turns are read from the record the index has,
/// read-only, alike by the adapter and by the record's path; an adapter
/// that declares none reads none.
pub fn reads_stored_turns_honestly(subject: &dyn Subject) {
    use juggler_adapter::stored_turns::StoredWindow;
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let state_dir = sandbox.home.join("kit-account");
    let cwd = sandbox.home.join("work");
    std::fs::create_dir_all(&cwd).unwrap();
    let id = subject.write_session(&state_dir, &cwd, 1);
    let declared = adapter.capabilities().contains(Capabilities::STORED_TURNS);
    let Some(record) = subject.session_record(&state_dir, &id) else {
        assert!(
            !declared,
            "{}: declares STORED_TURNS but names no record",
            adapter.id()
        );
        return;
    };
    let before = tree(&state_dir);
    let read = adapter.stored_turns(&record, StoredWindow::Last);
    let stamp = adapter.stored_turns_stamp(&record);
    assert_eq!(
        tree(&state_dir),
        before,
        "{}: a read changed the folder",
        adapter.id()
    );
    if declared {
        let read = read.unwrap_or_else(|| panic!("{}: declared, read none", adapter.id()));
        assert_eq!(stamp, Some(read.stamp), "{}: its stamp", adapter.id());
        assert_eq!(
            juggler_adapters::stored_turns::read(&record, StoredWindow::Last),
            Some(read),
            "{}: the shared reader disagrees",
            adapter.id()
        );
    } else {
        assert_eq!(
            read,
            None,
            "{}: reads turns it doesn't declare",
            adapter.id()
        );
        assert_eq!(stamp, None);
    }
}

// 17. Excerpts, honestly (AJ-E3708)

/// Every list-writing call shape a reader knows, one item done of two.
fn task_list_shapes() -> Vec<(&'static str, serde_json::Value)> {
    let todos = serde_json::json!({"todos": [
        {"content": "a", "status": "completed"},
        {"content": "b", "status": "pending"},
    ]});
    vec![
        ("TodoWrite", todos.clone()),
        ("todowrite", todos),
        (
            "update_plan",
            serde_json::json!({"plan": [
                {"step": "a", "status": "completed"},
                {"step": "b", "status": "in_progress"},
            ]}),
        ),
    ]
}

/// An excerpt source is claimed only with its reader behind it (AJ-E3708;
/// AJ-E3706: `SHIPPED` with its history and the shared parser).
pub fn declares_its_excerpts_honestly(subject: &dyn Subject) {
    use juggler_adapter::excerpts::{ExcerptSources, HOOK_WORDS_ARG, TaskTally};
    use juggler_adapter::reports::ReportsLaunch;
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let id = adapter.id();
    let sources = adapter.excerpt_sources();
    let caps = adapter.capabilities();
    assert_eq!(
        sources.contains(ExcerptSources::HISTORY),
        caps.intersects(Capabilities::APP_TRANSCRIPTS | Capabilities::STORED_TURNS),
        "{id}: its own history is claimed exactly when its turns are read"
    );
    let overlays = sandbox.accounts.parent().unwrap().join("overlays");
    let launch = ReportsLaunch {
        program: sandbox.bin.join("juggler-agent"),
        dir: overlays.join("runtime/kit-session"),
        overlays,
    };
    let names_words = adapter
        .state_reports(&launch, &[])
        .is_some_and(|injection| {
            injection
                .files
                .iter()
                .any(|file| file.contents.contains(HOOK_WORDS_ARG))
        });
    assert_eq!(
        sources.contains(ExcerptSources::TURN_END_HOOK),
        names_words,
        "{id}: the turn-end hook is claimed exactly when a hook it adds names the words"
    );
    if names_words {
        assert!(
            caps.contains(Capabilities::STATE_REPORTS),
            "{id}: hooks only with STATE_REPORTS"
        );
    }
    let declared = sources.contains(ExcerptSources::TASK_LIST);
    match subject.task_list_call() {
        Some((tool, input)) => {
            assert!(declared, "{id}: reads a task list it doesn't claim");
            assert_eq!(
                adapter.task_tally(tool, &input),
                Some(TaskTally { done: 1, total: 2 }),
                "{id}: its tool's list call"
            );
        }
        None => assert!(
            !declared,
            "{id}: claims a task list with no list call to read"
        ),
    }
    if !declared {
        for (tool, input) in task_list_shapes() {
            assert_eq!(adapter.task_tally(tool, &input), None, "{id}: reads {tool}");
        }
    }
    // AJ-E3706: what it shipped, claimed only with its history read and
    // the one parser behind it.
    let ships = sources.contains(ExcerptSources::SHIPPED);
    if ships {
        assert!(
            sources.contains(ExcerptSources::HISTORY),
            "{id}: claims what its commands shipped without reading them"
        );
    }
    let committed = adapter.shipped(
        "git commit -m 'Add the export button'",
        Some(0),
        "[feat/export a1b2c3d] Add the export button\n 1 file changed\n",
    );
    let opened = adapter.shipped(
        "gh pr create --fill",
        Some(0),
        "https://github.com/acme/web-app/pull/142\n",
    );
    assert_eq!(
        !committed.is_empty() && !opened.is_empty(),
        ships,
        "{id}: SHIPPED is claimed exactly when its commands' commits and pull requests are read"
    );
    assert!(
        adapter
            .shipped("git commit -m x", Some(1), "[main a1b2c3d] x")
            .is_empty(),
        "{id}: a failed commit shipped"
    );
}

// 14. Switching, honestly (ADR-0028)

/// Every switching capability is answered: supported and how, or not and
/// why in a sentence; a tool AI Juggler moves conversations for supports
/// the floor of an exact move (history, resume, source untouched, what
/// stays named), and one it can't moves nothing and says so.
pub fn answers_switching_honestly(subject: &dyn Subject) {
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let breaches = juggler_adapter::switching::contract_breaches(
        adapter.switch_capabilities(),
        subject.switchable(),
    );
    assert!(
        breaches.is_empty(),
        "{}: the switching contract (ADR-0028):\n  {}",
        adapter.spec().id,
        breaches.join("\n  ")
    );
    // ADR-0031: a move is offered exactly when the adapter can plan one.
    let says =
        (adapter.switch_capabilities())(juggler_adapter::switching::SwitchCapability::InPlaceMove)
            .is_supported();
    assert_eq!(
        says,
        adapter.in_place_move().is_some(),
        "{}: in_place_move is answered Supported exactly when the adapter plans moves (ADR-0031)",
        adapter.spec().id
    );
}

// 15. Desktop apps, honestly (AJ-E1610)

/// Each desktop app the adapter describes is found, named, reached only by
/// sound routes, and says plainly what it can't do.
pub fn describes_its_desktop_apps_honestly(subject: &dyn Subject) {
    use juggler_adapter::desktop_app::{RouteAction, TrackPart};
    let sandbox = Sandbox::new();
    let adapter = subject.adapter(&sandbox);
    let id = adapter.spec().id;
    for app in adapter.host_apps().into_iter().filter(|app| app.is_app()) {
        let at = format!("{id}: {}", app.id);
        assert!(
            app.bundle_id.is_some() || app.desktop.install_folder.is_some(),
            "{at}: no way to find it"
        );
        assert_eq!(
            app.desktop.tool.as_deref(),
            Some(id.as_str()),
            "{at}: names its tool"
        );
        if app.instance_arg.is_some() {
            assert_eq!(
                app.instance_arg.as_deref(),
                Some("--user-data-dir"),
                "{at}: only the proved profile switch"
            );
        } else {
            assert!(
                app.desktop.why_not(TrackPart::Account).is_some(),
                "{at}: says why it opens on one account"
            );
        }
        for route in &app.desktop.routes {
            if matches!(route.action, RouteAction::Reply | RouteAction::ReadSessions) {
                assert_eq!(route.link, None, "{at}: through the adapter only");
            }
            let link = route.link.as_deref().unwrap_or_default();
            assert!(
                !link.contains("install") && !link.contains("plugin"),
                "{at}: {link}"
            );
        }
        let reply = app.desktop.usable(RouteAction::Reply).is_some();
        assert_ne!(
            reply,
            app.desktop.why_not(TrackPart::Reply).is_some(),
            "{at}: a sound reply route, or one line saying why not"
        );
        for track in &app.desktop.track_only {
            assert!(
                track.why.ends_with('.') && !track.why.contains('\n') && track.why.len() <= 140,
                "{at}: {}",
                track.why
            );
        }
    }
}

/// Instantiates the whole kit for one subject as a test module.
#[macro_export]
macro_rules! conformance {
    ($module:ident, $subject:expr) => {
        mod $module {
            use super::*;

            #[test]
            fn names_a_floor_family() {
                conformance::names_a_floor_family(&$subject);
            }

            #[test]
            fn declares_what_it_observes_honestly() {
                conformance::declares_what_it_observes_honestly(&$subject);
            }

            #[test]
            fn reads_stored_turns_honestly() {
                conformance::reads_stored_turns_honestly(&$subject);
            }

            #[test]
            fn declares_its_excerpts_honestly() {
                conformance::declares_its_excerpts_honestly(&$subject);
            }

            #[test]
            fn isolates_each_home() {
                conformance::isolates_each_home(&$subject);
            }

            #[test]
            fn copies_no_credentials() {
                conformance::copies_no_credentials(&$subject);
            }

            #[test]
            fn pins_env_after_overrides() {
                conformance::pins_env_after_overrides(&$subject);
            }

            #[test]
            fn refuses_option_like_resume_ids() {
                conformance::refuses_option_like_resume_ids(&$subject);
            }

            #[test]
            fn finds_and_resumes_sessions() {
                conformance::finds_and_resumes_sessions(&$subject);
            }

            #[test]
            fn labels_usage_honestly() {
                conformance::labels_usage_honestly(&$subject);
            }

            #[test]
            fn adds_the_agent_bridge_honestly() {
                conformance::adds_the_agent_bridge_honestly(&$subject);
            }

            #[test]
            fn leaves_the_agent_tools_out_honestly() {
                conformance::leaves_the_agent_tools_out_honestly(&$subject);
            }

            #[test]
            fn runs_both_runtimes_honestly() {
                conformance::runs_both_runtimes_honestly(&$subject);
            }

            #[test]
            fn keeps_the_tools_own_option_rules() {
                conformance::keeps_the_tools_own_option_rules(&$subject);
            }

            #[test]
            fn adds_state_reports_honestly() {
                conformance::adds_state_reports_honestly(&$subject);
            }

            #[test]
            fn lists_subagents_honestly() {
                conformance::lists_subagents_honestly(&$subject);
            }

            #[test]
            fn reads_limit_hits_honestly() {
                conformance::reads_limit_hits_honestly(&$subject);
            }

            #[test]
            fn answers_switching_honestly() {
                conformance::answers_switching_honestly(&$subject);
            }

            #[test]
            fn describes_its_desktop_apps_honestly() {
                conformance::describes_its_desktop_apps_honestly(&$subject);
            }
        }
    };
}
