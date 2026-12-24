//! Fixtures the crate's unit tests share (D-94: test setup in one place,
//! not copied per module).

use juggler_core::model::{
    InstanceKind, InstanceRecord, MachineId, ProfileId, SessionId, SessionStatus, Timestamp,
    UsageSnapshot,
};

/// A terminal session on "this-mac", started at a fixed time and active a
/// minute later, with nothing else known.
pub(crate) fn instance(
    id: &str,
    profile: &str,
    status: SessionStatus,
    cwd: std::path::PathBuf,
) -> InstanceRecord {
    InstanceRecord {
        id: SessionId::new(id),
        conversation: None,
        profile: ProfileId::new(profile),
        machine: MachineId::new("this-mac"),
        kind: InstanceKind::Terminal,
        project: None,
        cwd,
        status,
        started_at: Timestamp::from_millis(1_700_000_000_000),
        last_activity: Some(Timestamp::from_millis(1_700_000_060_000)),
        usage: UsageSnapshot::default(),
        attention: None,
        running: None,
        window: None,
        transcript_ref: None,
    }
}

/// An app state over `data` with no adapters registered: the plain state a
/// unit test reads and writes AI Juggler's own data through.
pub(crate) fn bare_state(data: std::path::PathBuf) -> std::sync::Arc<crate::state::AppState> {
    std::sync::Arc::new(
        crate::state::AppState::init_with_registry(data, juggler_adapter::AdapterRegistry::new())
            .expect("a bare app state"),
    )
}

/// A bare app state over a fresh temporary folder (kept while the
/// returned folder lives).
pub(crate) fn temp_state() -> (tempfile::TempDir, std::sync::Arc<crate::state::AppState>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let data = dir.path().to_path_buf();
    (dir, bare_state(data))
}

/// The Claude Code setup at `config` brought in where it is, as Account
/// `label` (the conversations tests' own setup).
pub(crate) fn claude_in_place(
    state: &std::sync::Arc<crate::state::AppState>,
    config: &std::path::Path,
    label: &str,
) -> crate::features::account::dto::AccountInfo {
    crate::features::account::import::account_import_mode_impl(
        state,
        juggler_adapters::CLAUDE_CODE_ID,
        &config.to_string_lossy(),
        label,
        crate::features::account::import::ImportRequest {
            in_place: true,
            ..crate::features::account::import::ImportRequest::default()
        },
    )
    .expect("the setup brought in")
    .account
}

/// A plain Account: not imported, no plan, nothing opted in.
pub(crate) fn account(
    id: &str,
    harness: &str,
    label: &str,
    state_dir: std::path::PathBuf,
) -> juggler_core::model::Account {
    juggler_core::model::Account {
        id: juggler_core::model::AccountId::new(id),
        harness: juggler_core::model::HarnessId::new(harness),
        label: label.into(),
        plan: None,
        state_dir,
        cleanup_opt_in: false,
        renewal_date: None,
        preview_opt_in: false,
        import_source_path: None,
        import_origin: None,
        imported_at: None,
        in_place: false,
    }
}

/// Launch settings `id` named `name` on `account`, with no overlay or folder.
pub(crate) fn launch_settings(
    id: &str,
    name: &str,
    account: &str,
) -> juggler_core::model::LaunchRecipe {
    juggler_core::model::LaunchRecipe {
        id: ProfileId::new(id),
        name: name.into(),
        account: juggler_core::model::AccountId::new(account),
        settings_overlay: juggler_core::model::SettingsOverlay::default(),
        default_cwd: None,
    }
}

/// Account "Work" (`acc`, a `fake` tool, its files under `dir/acc`) with
/// launch settings "Main" (`rec`) on it: the sessions tests' one place a
/// stored session runs.
pub(crate) fn main_on_work(storage: &juggler_core::storage::Storage, dir: &std::path::Path) {
    storage
        .accounts()
        .insert(&account("acc", "fake", "Work", dir.join("acc")))
        .unwrap();
    storage
        .profiles()
        .insert(&launch_settings("rec", "Main", "acc"))
        .unwrap();
}

/// A conversation-index session `id`: closed, in no app or project, on
/// folder "a" (Account "A") of tool "t", with nothing else known.
pub(crate) fn conversation(id: &str) -> crate::features::conversations::dto::ConversationInfo {
    crate::features::conversations::dto::ConversationInfo {
        id: id.to_owned(),
        tool: "t".to_owned(),
        account_id: "a".to_owned(),
        account_label: "A".to_owned(),
        project_id: None,
        cwd: None,
        title: None,
        git_branch: None,
        started_in: None,
        started_from: None,
        app: None,
        started_ms: None,
        last_activity_ms: None,
        tokens: None,
        live: false,
        session_id: None,
        places: Vec::new(),
        pid: None,
        state: None,
        probably: false,
        viewed_ms: None,
        background: false,
        inactive: false,
        subtask_count: None,
        started_work: None,
        app_archived: false,
        archived_here: false,
        app_unlisted: false,
        resume_refusal: None,
        paused: None,
        open: false,
        unlisted: None,
    }
}

/// Bot's fixtures' one Account, "Work" (`acc-1`, Claude Code, its files
/// under `dir/acc`), with launch settings `rec-1` on it.
pub(crate) fn work_account(storage: &juggler_core::storage::Storage, dir: &std::path::Path) {
    storage
        .accounts()
        .insert(&account("acc-1", "claude-code", "Work", dir.join("acc")))
        .unwrap();
    storage
        .profiles()
        .insert(&launch_settings("rec-1", "fixture", "acc-1"))
        .unwrap();
}

/// The Claude desktop app as a host: profiles by `--user-data-dir`, the
/// default one in Application Support, no links or scripts.
pub(crate) fn claude_app_host(bundle_id: Option<&str>) -> juggler_adapter::live::HostApp {
    juggler_adapter::live::HostApp {
        id: "claude-app".into(),
        name: "Claude".into(),
        bundle: "Claude.app".into(),
        bundle_id: bundle_id.map(Into::into),
        kind: juggler_adapter::live::HostKind::Desktop,
        instance_arg: Some("--user-data-dir".into()),
        default_instance: Some("Library/Application Support/Claude".into()),
        instance_lock: Some("Local Storage/leveldb/LOCK".into()),
        thread_link: None,
        folder_link: None,
        folder_command: None,
        tab_script: None,
        shown: None,
        siblings: false,
        folder_env: None,
        handoff_link: None,
        handoff_record: None,
        session_link: None,
        default_folder: None,
        desktop: juggler_adapter::desktop_app::DesktopFacts::default(),
    }
}

/// Appends `lines`, each ended by a newline, to the file at `path`, as a
/// tool writing its transcript does.
pub(crate) fn append_lines(path: &std::path::Path, lines: &[String]) {
    use std::io::Write as _;
    let mut file = std::fs::OpenOptions::new().append(true).open(path).unwrap();
    file.write_all((lines.join("\n") + "\n").as_bytes())
        .unwrap();
}

/// A lab folder: a temporary folder (removed when the guard drops), its
/// path made canonical (macOS's `/private/var`), and a project folder
/// `Dev/shop` in it.
pub(crate) fn lab_folder() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let cwd = root.join("Dev/shop");
    std::fs::create_dir_all(&cwd).unwrap();
    (dir, root, cwd)
}

/// An app state over `data` with `adapters` registered (Claude Code's,
/// say): the state a test of a tool's own files works in.
pub(crate) fn state_with(
    data: std::path::PathBuf,
    adapters: Vec<juggler_adapter::SharedAdapter>,
) -> std::sync::Arc<crate::state::AppState> {
    let mut registry = juggler_adapter::AdapterRegistry::new();
    for adapter in adapters {
        registry.register(adapter);
    }
    std::sync::Arc::new(crate::state::AppState::init_with_registry(data, registry).unwrap())
}

/// An app state over `data` with the fake terminal tool (`/bin/true`)
/// registered: sessions a test starts run there and do nothing.
pub(crate) fn fake_terminal_state(
    data: std::path::PathBuf,
) -> std::sync::Arc<crate::state::AppState> {
    state_with(
        data,
        vec![std::sync::Arc::new(
            juggler_adapters::fake::FakeHarnessAdapter::new("/bin/true"),
        )],
    )
}

/// The terminal session `s-cli` (launch settings `rec`, "Main", on
/// Account `acc-cli`), running in `dir/w`.
pub(crate) fn cli_session(storage: &juggler_core::storage::Storage, dir: &std::path::Path) {
    storage
        .profiles()
        .insert(&launch_settings("rec", "Main", "acc-cli"))
        .unwrap();
    storage
        .sessions()
        .insert(&instance(
            "s-cli",
            "rec",
            SessionStatus::Running,
            dir.join("w"),
        ))
        .unwrap();
}

/// A Claude app profile as an App: its Account `id` (Claude Code's,
/// `label`, at `config`) and the desktop App on `instance` holding that
/// folder. The App's id.
pub(crate) fn desktop_app(
    storage: &juggler_core::storage::Storage,
    id: &str,
    label: &str,
    config: std::path::PathBuf,
    instance: &std::path::Path,
) -> String {
    storage
        .accounts()
        .insert(&account(
            id,
            juggler_adapters::CLAUDE_CODE_ID,
            label,
            config,
        ))
        .unwrap();
    let app = storage
        .apps()
        .upsert_desktop(
            juggler_adapters::CLAUDE_CODE_ID,
            "claude-app",
            Some(&instance.to_string_lossy()),
            1,
        )
        .unwrap();
    storage.apps().set_folder(&app, Some(id)).unwrap();
    // D-84, AJ-E1552: an App because the user added it (a folder link
    // alone never makes one).
    assert!(storage.apps().add(&app).unwrap());
    app
}

/// AJ-E3015: a Claude Code CLI App: its Account `id` (Claude Code's,
/// `label`, at `config`) and the CLI App on that folder. The App's id.
pub(crate) fn cli_app(
    storage: &juggler_core::storage::Storage,
    id: &str,
    label: &str,
    config: std::path::PathBuf,
) -> String {
    storage
        .accounts()
        .insert(&account(
            id,
            juggler_adapters::CLAUDE_CODE_ID,
            label,
            config,
        ))
        .unwrap();
    storage
        .apps()
        .upsert_cli(juggler_adapters::CLAUDE_CODE_ID, id, 1)
        .unwrap()
}

/// A pool "Team" with the terminal session `s-cli` and the conversation
/// `id` of folder `folder` as its members (the attested-member tests'
/// shape); its id.
pub(crate) fn team_with_conversation(
    storage: &juggler_core::storage::Storage,
    folder: &str,
    id: &str,
) -> String {
    use juggler_core::storage::{MemberRef, PoolRole};
    let pool = storage.pools().create("Team", None).unwrap().id;
    for member in [
        MemberRef::Session(SessionId::new("s-cli")),
        MemberRef::Conversation {
            folder: folder.into(),
            id: id.into(),
        },
    ] {
        storage
            .pools()
            .join(&pool, &member, &[], PoolRole::Member, None)
            .unwrap();
    }
    pool
}

/// The facts an attestation keeps for `conversation`'s Code-tab session
/// in the profile of folder `folder`, of App `app`.
pub(crate) fn desktop_facts(
    app: &str,
    folder: &str,
    conversation: &str,
) -> juggler_core::pools::SessionFacts {
    juggler_core::pools::SessionFacts {
        app: Some(app.into()),
        tool: Some(juggler_adapters::CLAUDE_CODE_ID.into()),
        conversation: Some((folder.into(), conversation.into())),
        ..juggler_core::pools::SessionFacts::bare(
            juggler_core::storage::attested::attested_id(folder, conversation),
            None,
        )
    }
}

/// What an attestation keeps in memory for that session: its App `app`,
/// its record `local_t1`, its tool's process `tool_pid` started at
/// `tool_start`.
pub(crate) fn keep_desktop(
    state: &crate::state::AppState,
    app: &str,
    folder: &str,
    conversation: &str,
    tool_pid: u32,
    tool_start: i64,
) {
    state.agent_bridge.desktop.lock().unwrap().insert(
        juggler_core::storage::attested::attested_id(folder, conversation)
            .as_str()
            .to_owned(),
        (
            app.to_owned(),
            juggler_adapter::peer::AttestedSession {
                conversation: conversation.into(),
                host_session: Some("local_t1".into()),
                tool_pid,
                tool_start,
                cwd: None,
                title: None,
            },
        ),
    );
}

/// `text` written to `path` as an executable script (a stand-in helper
/// or tool); `path` back.
#[cfg(unix)]
pub(crate) fn script(path: &std::path::Path, text: &str) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::write(path, text).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path.to_path_buf()
}

/// The files in `dir` (the database, its WAL) that hold `canary`.
pub(crate) fn holding(dir: &std::path::Path, canary: &str) -> Vec<std::path::PathBuf> {
    files_under(dir)
        .into_iter()
        .filter(|path| {
            std::fs::read(path)
                .unwrap_or_default()
                .windows(canary.len())
                .any(|w| w == canary.as_bytes())
        })
        .collect()
}

/// The WAL folded into `state`'s database, then the files in `dir` that
/// still hold `canary` (see [`holding`]).
pub(crate) fn holding_after_checkpoint(
    state: &crate::state::AppState,
    dir: &std::path::Path,
    canary: &str,
) -> Vec<std::path::PathBuf> {
    state
        .storage
        .lock()
        .expect("the store")
        .raw_conn()
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        .expect("a checkpoint");
    holding(dir, canary)
}

/// The Rust sources under `dir`.
pub(crate) fn rust_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    files_under(dir)
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect()
}

/// Every file under `dir`, at any depth.
fn files_under(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut stack = vec![dir.to_path_buf()];
    let mut out = Vec::new();
    while let Some(at) = stack.pop() {
        for entry in std::fs::read_dir(&at).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(path);
            }
        }
    }
    out
}

/// A state over `dir/data` with an account, an App and seven running
/// sessions, each in a folder named for it (`s1` is api … `s7` is cli).
pub(crate) fn seven_sessions(dir: &std::path::Path) -> std::sync::Arc<crate::state::AppState> {
    const NAMES: [&str; 7] = ["api", "web", "docs", "infra", "ui", "db", "cli"];
    let state = bare_state(dir.join("data"));
    {
        let storage = state.storage.lock().unwrap();
        storage
            .accounts()
            .insert(&account("acct-1", "claude-code", "Lab", dir.join("acct")))
            .unwrap();
        storage
            .profiles()
            .insert(&launch_settings("p1", "Lab", "acct-1"))
            .unwrap();
        for (i, name) in NAMES.iter().enumerate() {
            storage
                .sessions()
                .insert(&instance(
                    &format!("s{}", i + 1),
                    "p1",
                    SessionStatus::Running,
                    dir.join(name),
                ))
                .unwrap();
        }
    }
    state
}

/// [`seven_sessions`]' sessions named as a user names them (each by its
/// folder's word: `s1` "api" … `s7` "cli"): what every list says of them
/// by the one short-name rule (0.5.2 G27; untitled, they're named by their
/// facts, "api · started 9:41 AM").
pub(crate) fn name_seven(state: &crate::state::AppState) {
    const NAMES: [&str; 7] = ["api", "web", "docs", "infra", "ui", "db", "cli"];
    let storage = state.storage.lock().unwrap();
    for (i, name) in NAMES.iter().enumerate() {
        storage
            .sessions()
            .set_label(
                &juggler_core::model::SessionId::new(format!("s{}", i + 1)),
                Some(name),
            )
            .unwrap();
    }
}

/// A Claude app profile AI Juggler knows, on folder `dir`, run from the
/// app in `/Applications` (the process-tree and ownership fixtures).
pub(crate) fn claude_profile(dir: &str) -> crate::features::places::book::KnownPlace {
    let app = "/Applications/Claude.app";
    crate::features::places::book::KnownPlace {
        app_id: "claude-app".into(),
        name: "Claude".into(),
        instance: Some("work".into()),
        bundle: std::path::PathBuf::from(app),
        exe: std::path::PathBuf::from(format!("{app}/Contents/MacOS/Claude")),
        given: Some(std::path::PathBuf::from(dir)),
        instance_dir: Some(std::path::PathBuf::from(dir)),
        account_id: None,
        conversations: Vec::new(),
        seen_ms: 1,
        keep_alive: false,
        paused: None,
        found: false,
        users: true,
        declined: false,
    }
}

/// Two Claude Code accounts, Work and Home, each with launch settings
/// "Main" (`true` stands in for the tool: nothing real runs), Home set up
/// as a signed-in account is (a switch checks, 0.3.2), and one
/// conversation `native` on Work in `root/site`, not yet listed.
pub(crate) struct WorkAndHome {
    pub(crate) state: std::sync::Arc<crate::state::AppState>,
    pub(crate) work: String,
    pub(crate) work_recipe: String,
    pub(crate) home_recipe: String,
}

/// [`WorkAndHome`] over `root` (canonical), its data in `root/app-data`.
pub(crate) fn work_and_home(root: &std::path::Path, native: &str) -> WorkAndHome {
    let mut registry = juggler_adapter::AdapterRegistry::new();
    let claude = std::sync::Arc::new(juggler_adapters::ClaudeCodeAdapter::with_bin(
        "/usr/bin/true",
    ));
    registry.register(claude.clone());
    registry.register_handover(claude);
    let state = std::sync::Arc::new(
        crate::state::AppState::init_with_registry(root.join("app-data"), registry).unwrap(),
    );
    let tool = juggler_adapters::CLAUDE_CODE_ID;
    let work = crate::features::account::create_account(&state, tool, "Work", None).unwrap();
    let work_recipe =
        crate::features::profile::create_profile(&state, &work.id, "Main", None, None).unwrap();
    let home = crate::features::account::create_account(&state, tool, "Home", None).unwrap();
    let home_recipe =
        crate::features::profile::create_profile(&state, &home.id, "Main", None, None).unwrap();
    let home_dir = state.accounts_dir().join(tool).join(&home.id);
    std::fs::create_dir_all(&home_dir).unwrap();
    std::fs::write(
        home_dir.join(".claude.json"),
        r#"{"hasCompletedOnboarding":true}"#,
    )
    .unwrap();
    let folder = root.join("site");
    std::fs::create_dir_all(&folder).unwrap();
    let transcripts = state
        .accounts_dir()
        .join(tool)
        .join(&work.id)
        .join("projects")
        .join(folder.to_string_lossy().replace(['/', '.'], "-"));
    std::fs::create_dir_all(&transcripts).unwrap();
    let cwd = folder.display();
    std::fs::write(
        transcripts.join(format!("{native}.jsonl")),
        format!(
            "{{\"type\":\"user\",\"uuid\":\"u1\",\"sessionId\":\"{native}\",\"cwd\":\"{cwd}\",\"message\":{{\"role\":\"user\",\"content\":\"Fix the footer\"}}}}\n\
             {{\"type\":\"assistant\",\"uuid\":\"u2\",\"parentUuid\":\"u1\",\"sessionId\":\"{native}\",\"cwd\":\"{cwd}\",\"message\":{{\"role\":\"assistant\",\"content\":[{{\"type\":\"text\",\"text\":\"Fixed.\"}}]}}}}\n"
        ),
    )
    .unwrap();
    WorkAndHome {
        state,
        work: work.id,
        work_recipe: work_recipe.id,
        home_recipe: home_recipe.id,
    }
}

/// [`work_and_home`] with beta switches on and the conversations listed,
/// so a switch from Work offers its beta pairs (the switch list's tests).
pub(crate) fn work_and_home_switching(root: &std::path::Path, native: &str) -> WorkAndHome {
    let lab = work_and_home(root, native);
    crate::settings_policy::app_setting_set_impl(
        &lab.state,
        crate::features::validation::BETA_SWITCHES_KEY,
        "1",
    )
    .unwrap();
    crate::features::conversations::commands::list_impl(&lab.state).unwrap();
    lab
}

/// 0.5.7 (D-176): the user's own apps' sessions, one of each App kind:
/// `(folder, conversation)` of a terminal session on CLI App folder
/// `acct-cli`, and of a Claude app profile's session on folder `acct-desk`
/// (its desktop App added); both Claude Code, run in `cwd`, last active at
/// `last_ms`, in the index with no AI Juggler session on them. A test of a
/// read that must treat every session alike checks both beside one AI
/// Juggler launched.
pub(crate) const OWN_APP_SESSIONS: [(&str, &str); 2] =
    [("acct-cli", "c-own-cli"), ("acct-desk", "c-own-desk")];

/// The label of [`OWN_APP_SESSIONS`]' CLI folder.
pub(crate) const OWN_CLI_LABEL: &str = "terminal";

/// 0.5.7 (D-176): project "docs" (a git folder under `dir`) with a Codex
/// session AI Juggler launched running in it (`s-launched`, launch
/// settings `rec` on folder `acct-codex`): `(its folder, its project)`.
/// [`own_app_sessions`] in that folder puts the user's own beside it.
pub(crate) fn launched_in_docs(
    state: &std::sync::Arc<crate::state::AppState>,
    dir: &std::path::Path,
) -> (std::path::PathBuf, juggler_core::model::ProjectId) {
    let docs = dir.join("repos/docs");
    std::fs::create_dir_all(docs.join(".git")).unwrap();
    let docs = docs.canonicalize().unwrap();
    let storage = state.storage.lock().unwrap();
    let project = storage.projects().ensure(&docs).unwrap().id;
    let codex = account("acct-codex", "codex", "codex", dir.join("codex"));
    storage.accounts().insert(&codex).unwrap();
    storage
        .profiles()
        .insert(&launch_settings("rec", "Main", "acct-codex"))
        .unwrap();
    let mut launched = instance(
        "s-launched",
        "rec",
        juggler_core::model::SessionStatus::Running,
        docs.clone(),
    );
    launched.project = Some(project.clone());
    storage.sessions().insert(&launched).unwrap();
    (docs, project)
}

/// Puts [`OWN_APP_SESSIONS`] in `state` (their folders under `dir`).
pub(crate) fn own_app_sessions(
    state: &std::sync::Arc<crate::state::AppState>,
    dir: &std::path::Path,
    cwd: &std::path::Path,
    last_ms: i64,
) {
    let [(cli, cli_id), (desk, desk_id)] = OWN_APP_SESSIONS;
    {
        let storage = state.storage.lock().unwrap();
        storage
            .accounts()
            .insert(&account(
                cli,
                juggler_adapters::CLAUDE_CODE_ID,
                OWN_CLI_LABEL,
                dir.join(cli),
            ))
            .unwrap();
        desktop_app(
            &storage,
            desk,
            "desk",
            dir.join(desk),
            &dir.join("desk-app"),
        );
    }
    for (folder, id) in [(cli, cli_id), (desk, desk_id)] {
        outside_conversation(
            state,
            (folder, juggler_adapters::CLAUDE_CODE_ID),
            id,
            &format!("Session {id}"),
            cwd,
            last_ms,
        );
    }
}

/// 0.5.2 G45: conversation `id` of `tool` on `account`'s folder in the
/// index of `state`, as a pass reads it from its file, run in `cwd` and
/// last active at `last_ms` (a minute after it started); no AI Juggler
/// session is on it (one started in the user's own terminal, or by
/// another app).
pub(crate) fn outside_conversation(
    state: &std::sync::Arc<crate::state::AppState>,
    (account, tool): (&str, &str),
    id: &str,
    title: &str,
    cwd: &std::path::Path,
    last_ms: i64,
) {
    state
        .conversations
        .put_for_test(crate::features::conversations::Conversation {
            summary: juggler_adapter::conversation::ConversationSummary {
                id: id.into(),
                cwd: Some(cwd.to_path_buf()),
                title: Some(title.into()),
                started_ms: Some(last_ms - 60_000),
                last_ms: Some(last_ms),
                ..Default::default()
            },
            account_id: account.into(),
            tool: tool.into(),
            path: cwd.join(".lab-transcripts").join(format!("{id}.jsonl")),
            folder: Some(cwd.to_path_buf()),
        });
}

/// 0.5.7 (the 2026-12-06 ruling's tests: every session alike): an app
/// state with Claude Code registered (no binary on disk), and Account
/// "work" (`acct-work`, its files under `dir/work`) unless `with_account`
/// is false.
pub(crate) fn claude_state(
    dir: &std::path::Path,
    with_account: bool,
) -> std::sync::Arc<crate::state::AppState> {
    let mut registry = juggler_adapter::AdapterRegistry::new();
    registry.register(std::sync::Arc::new(
        juggler_adapters::ClaudeCodeAdapter::with_bin(dir.join("no-claude")),
    ));
    let state = std::sync::Arc::new(
        crate::state::AppState::init_with_registry(dir.join("data"), registry)
            .expect("an app state"),
    );
    if with_account {
        state
            .storage
            .lock()
            .unwrap()
            .accounts()
            .insert(&account(
                "acct-work",
                juggler_adapters::CLAUDE_CODE_ID,
                "work",
                dir.join("work"),
            ))
            .unwrap();
    }
    state
}

/// 0.5.7: a session in the user's own CLI app: Claude Code conversation
/// `c-1` ("Tidy the build script") on `account`, run in `cwd`, last active
/// at `last_ms`, closed until [`own_session_is`] opens it.
pub(crate) fn own_session(
    state: &std::sync::Arc<crate::state::AppState>,
    account: &str,
    cwd: &std::path::Path,
    last_ms: i64,
) {
    outside_conversation(
        state,
        (account, juggler_adapters::CLAUDE_CODE_ID),
        "c-1",
        "Tidy the build script",
        cwd,
        last_ms,
    );
}

/// 0.5.7: [`claude_state`] with Account "work", and [`own_session`] on it
/// in `dir/repo`, last active `ago_ms` before now. Returns the state, the
/// repo folder and now.
pub(crate) fn with_own_session(
    dir: &std::path::Path,
    ago_ms: i64,
) -> (
    std::sync::Arc<crate::state::AppState>,
    std::path::PathBuf,
    i64,
) {
    let state = claude_state(dir, true);
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let now = crate::commands::now_millis();
    own_session(&state, "acct-work", &repo, now - ago_ms);
    (state, repo, now)
}

/// 0.5.7: [`own_session`] open in the user's terminal, in `now` (a live
/// look with it alone open).
pub(crate) fn own_session_is(
    state: &std::sync::Arc<crate::state::AppState>,
    account: &str,
    now: crate::features::conversations::scan::State,
) {
    live_look(
        state,
        &[(account, juggler_adapters::CLAUDE_CODE_ID, "c-1", now)],
    );
}

/// 0.5.2 G45: one live look, as the live thread makes one: these
/// conversations open in a terminal (`(account, tool, id, state)`, each on
/// its own made-up pid), every other one closed.
pub(crate) fn live_look(
    state: &std::sync::Arc<crate::state::AppState>,
    open: &[(
        &str,
        &str,
        &str,
        crate::features::conversations::scan::State,
    )],
) {
    use crate::features::conversations::scan::{LiveEntry, LiveModel, Place};
    let entries = open
        .iter()
        .zip(990_201_u32..)
        .map(|(&(account, tool, id, state), pid)| LiveEntry {
            tool: tool.into(),
            account_id: Some(account.into()),
            session_id: id.into(),
            places: vec![Place {
                pid,
                start: None,
                host: None,
                profile: None,
                app_session: None,
            }],
            state: Some(state),
            probably: false,
            viewed_ms: None,
            app_title: None,
            background: false,
        })
        .collect();
    crate::features::conversations::ConversationIndex::look_for_test(
        state,
        LiveModel {
            entries,
            ..LiveModel::default()
        },
    )
    .expect("a live look");
}

/// 0.5.2 (PR #257 CI): the name an untitled session takes by its facts
/// (D-96, the rail's one rule) as this system says it: "<folder> ·
/// started <time>" where the system's clock gives the words (macOS), the
/// folder alone where it can't (`juggler_platform::clock::started_words`
/// is `None` there). Built from the same platform words the naming uses,
/// so a test holds on every system.
pub(crate) fn facts_name(folder: &str, started_ms: i64, now_ms: i64) -> String {
    juggler_platform::clock::started_words(started_ms, now_ms)
        .map_or_else(|| folder.to_owned(), |words| format!("{folder} · {words}"))
}

/// [`facts_name`] for session `id` as storage holds it (its own start),
/// now.
pub(crate) fn facts_name_of(state: &crate::state::AppState, id: &str, folder: &str) -> String {
    let started = state
        .storage
        .lock()
        .unwrap()
        .sessions()
        .get(&juggler_core::model::SessionId::new(id))
        .unwrap()
        .started_at
        .millis();
    facts_name(folder, started, crate::commands::now_millis())
}

/// A process a closed session left running, as the graph lists it: left
/// behind, stoppable through the identity check against its sighting
/// (`StopPath::Observed`), of a session in the user's own app.
pub(crate) fn leftover_node(
    pid: u32,
    start: i64,
    name: &str,
    role: crate::features::processes::roles::Role,
) -> crate::features::processes::model::ProcNode {
    use crate::features::processes::model::{Origin, ProcNode, ProcState, StopPath};
    ProcNode {
        key: format!("p:{pid}:{start}"),
        pid,
        start_time: start,
        parent_pid: Some(1),
        depth: 0,
        name: name.into(),
        role,
        label: None,
        subagent: None,
        state: ProcState::LeftBehind,
        cpu_pct: Some(0.0),
        spark: Vec::new(),
        rss_bytes: 1_000_000,
        peak_rss: 1_000_000,
        ports: Vec::new(),
        age_ms: 60_000,
        cpu_time_ms: 10,
        origin: Origin::Theirs,
        waits_for: None,
        stop: StopPath::Observed,
        mark: None,
        heavy: false,
        failed: None,
        attention: true,
    }
}

/// A closed session of `origin` that left `processes` (all to clean up),
/// its Account unread when `account` is `None` (as a leftover's row is).
pub(crate) fn closed_session(
    origin: crate::features::processes::model::Origin,
    (tool, id): (&str, &str),
    account: Option<&str>,
    processes: Vec<crate::features::processes::model::ProcNode>,
) -> crate::features::processes::model::SessionNode {
    use crate::features::processes::model::{Origin, Rollup, SessionNode};
    let count = u32::try_from(processes.len()).unwrap();
    SessionNode {
        key: match origin {
            Origin::Ours => format!("s:ours:{id}"),
            Origin::Theirs => format!("s:theirs:{tool}:{id}"),
        },
        session_id: id.into(),
        tool: tool.into(),
        account_id: account.map(str::to_owned),
        processes,
        rollup: Rollup {
            processes: count,
            to_clean: count,
            attention: count,
            ..Rollup::default()
        },
        ..SessionNode::blank(origin)
    }
}

/// A graph of `sessions`, under one app, built at `now_ms`.
pub(crate) fn graph_of(
    sessions: Vec<crate::features::processes::model::SessionNode>,
    now_ms: i64,
) -> crate::features::processes::model::Graph {
    use crate::features::processes::model::{AppNode, Graph, Rollup};
    Graph {
        apps: vec![AppNode {
            key: "a:test".into(),
            app_id: None,
            name: "Terminal".into(),
            pid: None,
            ours: false,
            kind: None,
            sessions,
            rollup: Rollup::default(),
        }],
        built_ms: now_ms,
        ..Graph::default()
    }
}

/// A Claude Code account used in place under `root`, with one repo
/// (`Dev/app`) and these conversations in it, each with the
/// `transcript` made for its id and the repo's folder.
pub(crate) fn claude_repo(
    root: &std::path::Path,
    sessions: &[&str],
    transcript: &dyn Fn(&str, &std::path::Path) -> String,
) -> std::sync::Arc<crate::state::AppState> {
    let repo = root.join("Dev/app");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let config = root.join("setup");
    let dir = config
        .join("projects")
        .join(repo.to_string_lossy().replace(['/', '.'], "-"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(config.join("settings.json"), "{}").unwrap();
    for id in sessions {
        std::fs::write(dir.join(format!("{id}.jsonl")), transcript(id, &repo)).unwrap();
    }
    let mut registry = juggler_adapter::AdapterRegistry::new();
    registry.register(std::sync::Arc::new(
        juggler_adapters::ClaudeCodeAdapter::with_bin("/bin/true"),
    ));
    let state = std::sync::Arc::new(
        crate::state::AppState::init_with_registry(root.join("app-data"), registry).unwrap(),
    );
    claude_in_place(&state, &config, "Work");
    state
}
