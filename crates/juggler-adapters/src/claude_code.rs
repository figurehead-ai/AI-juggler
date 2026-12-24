//! Claude Code adapter (spec §4.1) — the first real harness integration.
//!
//! Isolation model (research `docs/research/claude-code.md` §2–§3): each
//! managed account gets its own `CLAUDE_CONFIG_DIR`; since Claude Code
//! v2.1.56 the macOS keychain entry is namespaced per config dir, so
//! parallel accounts no longer clobber each other's OAuth tokens.
//!
//! Guardrails (ADR-0003): this adapter never reads credential *contents* —
//! login detection checks file presence/size and macOS keychain entry
//! existence only; login itself always runs through the vendor's own
//! interactive `claude` flow launched in a guided terminal.

use std::path::{Path, PathBuf};

use crate::claude_environment;
use juggler_adapter::environment::{DiscoveredInstall, InstallOrigin, LoginProbe};
use juggler_adapter::prelude::*;
use juggler_adapter::{
    AdapterError, Capabilities, DiscoveryReport, EnvMap, InstallStatus, LaunchMode, LaunchSpec,
    SessionWatcher, VerificationStatus,
};
use juggler_core::model::{Account, HarnessId, Profile};

use crate::claude_env::unset_inherited_credentials;
pub use crate::claude_env::{
    INHERITED_CREDENTIAL_KEYS, INHERITED_SESSION_MARKERS, PARENT_SESSION_ROUTING_KEYS,
    PARENT_SESSION_SHELL_KEYS, has_parent_session, launch_unset_keys, unset_inherited_in,
};

/// Harness id: `claude-code`.
pub const CLAUDE_CODE_ID: &str = "claude-code";

/// Versions this adapter's launch/watch behavior was verified against
/// (research pinned 2.1.296, 2026-10-12). Other 2.1.x versions run with an
/// unverified-drift note — never a hard failure (spec §4 rules).
const VERIFIED_AGAINST: &[&str] = &["2.1.296"];

// AJ-E2016: the managed-folder marker is every tool's (`common::home`).
pub use crate::common::home::{MANAGED_MARKER, is_managed_dir};
pub(crate) use crate::common::home::{
    create_private_dir, prepare_managed_dir_for, restrict_to_owner,
};

/// Environment variable naming the isolated config dir (spec §3).
const ENV_CONFIG_DIR: &str = "CLAUDE_CONFIG_DIR";

/// Optional test/dev override for the harness binary path.
const ENV_BIN_OVERRIDE: &str = "AI_JUGGLER_CLAUDE_BIN";

/// Adapter for Anthropic's Claude Code CLI.
#[derive(Debug, Clone, Default)]
pub struct ClaudeCodeAdapter {
    bin: Option<PathBuf>,
    /// ADR-0018: where in-place accounts' launch overlays live (AI
    /// Juggler's data). `None` = no status line capture for them.
    overlays_root: Option<PathBuf>,
}

impl ClaudeCodeAdapter {
    /// Creates the adapter, resolving the binary at call time.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates the adapter pinned to a specific binary (tests/fixtures).
    #[must_use]
    pub fn with_bin(bin: impl Into<PathBuf>) -> Self {
        Self {
            bin: Some(bin.into()),
            overlays_root: None,
        }
    }

    /// ADR-0018: in-place accounts get their status line capture from a
    /// `--settings` file under `root` instead of edits to their folder.
    #[must_use]
    pub fn with_overlays_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.overlays_root = Some(root.into());
        self
    }

    fn resolve_bin(&self) -> Option<PathBuf> {
        if let Some(bin) = &self.bin {
            return Some(bin.clone());
        }
        if let Some(override_path) = std::env::var_os(ENV_BIN_OVERRIDE) {
            let path = PathBuf::from(override_path);
            if path.is_file() {
                return Some(path);
            }
        }
        find_on_path("claude").or_else(|| {
            // GUI launches don't inherit the shell PATH (spec §4.1
            // discovery robustness); cover the installer's defaults.
            home_relative(".local/bin/claude")
                .filter(|p| p.is_file())
                .or_else(|| existing(&["/opt/homebrew/bin/claude", "/usr/local/bin/claude"]))
        })
    }

    fn report(&self, bin: PathBuf, version: String) -> DiscoveryReport {
        let verification = if VERIFIED_AGAINST.contains(&version.as_str()) {
            VerificationStatus::Verified
        } else {
            VerificationStatus::Unverified
        };
        let notes = if matches!(verification, VerificationStatus::Unverified) {
            vec![format!(
                "version drift: {version}; this adapter was verified against {VERIFIED_AGAINST:?}"
            )]
        } else {
            Vec::new()
        };
        DiscoveryReport {
            adapter: self.id(),
            install: InstallStatus::Installed { version },
            verification,
            binary: Some(bin),
            notes,
        }
    }
}

impl ToolIdentity for ClaudeCodeAdapter {
    fn id(&self) -> HarnessId {
        HarnessId::new(CLAUDE_CODE_ID)
    }
    fn spec(&self) -> juggler_adapter::ToolSpec {
        claude_code_spec()
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities::HEADLESS
            | Capabilities::RESUME
            | Capabilities::TRANSCRIPT_EXPORT
            | Capabilities::TRANSCRIPT_WATCH
            | Capabilities::USAGE_TOKENS
            | Capabilities::USAGE_QUOTA_FEED
            | Capabilities::FORK
            | Capabilities::AGENT_BRIDGE
            // AJ-E2306: its terminal sessions report through its own hooks.
            | Capabilities::STATE_REPORTS
            // AJ-E2308: without a terminal, a per-session Beta.
            | Capabilities::PROTOCOL_SERVER
            // Its `sessions/<pid>.json` name each session's process.
            | Capabilities::SESSION_PROCESS_RECORDED
            // 0.3: a limit hit stays open; its transcript records it.
            | Capabilities::LIMIT_HITS
            // AJ-E3705: the Claude app's Code tab writes the CLI's own
            // transcripts (`projects/*.jsonl`, its record's `cliSessionId`).
            | Capabilities::APP_TRANSCRIPTS
    }
    fn verified_against(&self) -> &'static [&'static str] {
        VERIFIED_AGAINST
    }
    fn compat_features(&self) -> &'static [juggler_adapter::compat::CompatFeature] {
        crate::claude_move::COMPAT
    }
}

impl ToolDiscovery for ClaudeCodeAdapter {
    fn locate(&self) -> Option<PathBuf> {
        // Files only: never runs it (`discover` asks its version).
        self.resolve_bin().filter(|bin| bin.is_file())
    }
    fn discover(&self) -> DiscoveryReport {
        let Some(bin) = self.resolve_bin() else {
            return DiscoveryReport {
                adapter: self.id(),
                install: InstallStatus::NotFound,
                verification: VerificationStatus::Unverified,
                binary: None,
                notes: vec![
                    "looked on PATH, ~/.local/bin, /opt/homebrew/bin, /usr/local/bin".into(),
                ],
            };
        };
        if !bin.is_file() {
            return DiscoveryReport {
                adapter: self.id(),
                install: InstallStatus::NotFound,
                verification: VerificationStatus::Unverified,
                binary: None,
                notes: vec![format!(
                    "resolved {} but the file does not exist",
                    bin.display()
                )],
            };
        }
        // With the user's PATH: an npm-installed CLI runs on `node`.
        match juggler_adapter::user_path::command(&bin)
            .arg("--version")
            .output()
        {
            Ok(output) if output.status.success() => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let version = stdout
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .split_whitespace()
                    .next()
                    .unwrap_or_default()
                    .to_string();
                if version.is_empty() {
                    DiscoveryReport {
                        adapter: self.id(),
                        install: InstallStatus::Failed {
                            message: format!("empty --version output: {stdout:?}"),
                        },
                        verification: VerificationStatus::Unverified,
                        binary: Some(bin),
                        notes: Vec::new(),
                    }
                } else {
                    self.report(bin, version)
                }
            }
            Ok(output) => DiscoveryReport {
                adapter: self.id(),
                install: InstallStatus::Failed {
                    message: format!("--version exited with {status}", status = output.status),
                },
                verification: VerificationStatus::Unverified,
                binary: Some(bin),
                notes: Vec::new(),
            },
            Err(error) => DiscoveryReport {
                adapter: self.id(),
                install: InstallStatus::Failed {
                    message: error.to_string(),
                },
                verification: VerificationStatus::Unverified,
                binary: Some(bin),
                notes: Vec::new(),
            },
        }
    }
    /// AJ-E302 S5: rc assignments for THIS harness's variable only
    /// (`CODEX_HOME` belongs to the codex adapter), then the ones other
    /// managers' profiles set (AJ-E1519).
    fn scan_shell_aliases(&self) -> Vec<juggler_adapter::environment::AliasHint> {
        let Some(home) = home_dir() else {
            return Vec::new();
        };
        let (hints, _) = crate::scan_signals::scan_rc_assignments(&home);
        hints
            .into_iter()
            .chain(crate::other_managers::aliases(&home))
            .filter(|hint| hint.variable == ENV_CONFIG_DIR)
            .collect()
    }
    /// AJ-E302 S3/S4: t3 profile count + the cc-switch DB probe.
    fn scan_managers(&self) -> Vec<juggler_adapter::environment::ManagerHint> {
        let mut out = Vec::new();
        if let Some(home) = home_dir() {
            let t3 = home
                .join("Library")
                .join("Application Support")
                .join("ClaudeCodeProfiles");
            if t3.is_dir() {
                let count = std::fs::read_dir(&t3)
                    .map(|entries| entries.flatten().filter(|e| e.path().is_dir()).count())
                    .unwrap_or_default();
                out.push(juggler_adapter::environment::ManagerHint {
                    manager: "t3".to_owned(),
                    present: true,
                    detail: format!("{count} profile(s)"),
                    health: juggler_adapter::environment::ScanHealth::Ok,
                });
            }
            out.push(crate::scan_signals::scan_cc_switch(&home));
        }
        out
    }
    fn scan_environment(&self) -> Vec<DiscoveredInstall> {
        let env_override = std::env::var_os(ENV_CONFIG_DIR).map(PathBuf::from);
        let adapter = ClaudeCodeAdapter::new();
        #[cfg(target_os = "macos")]
        let legacy_shared_keychain = keychain_entry_exists("Claude Code-credentials");
        #[cfg(not(target_os = "macos"))]
        let legacy_shared_keychain = false;
        let probe = move |path: &Path| match adapter.login_state(path) {
            LoginState::SignedIn => LoginProbe::LoggedIn,
            // The shared (pre-2.1.56) sign-in served only folders Claude
            // Code ran in: one it never ran in (rc4 walk: a folder with a
            // bare `{}` settings.json) isn't signed in by it.
            LoginState::LoggedOut if legacy_shared_keychain && claude_has_run_in(path) => {
                LoginProbe::LoggedIn
            }
            // Scan-side axis stays binary (inference vocabulary); the
            // account-state WIRE carries the full taxonomy (AJ-E308).
            _ => LoginProbe::LoggedOut,
        };
        let home = home_relative(".")
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| PathBuf::from("."));
        // t3.codes keeps whole Claude profile roots here (ADR-0006
        // "other manager tools" case, verified on a real machine).
        let manager_roots = [home.join("Library/Application Support/ClaudeCodeProfiles")];
        let mut found = claude_environment::scan_claude_environment(
            &home,
            env_override.as_deref(),
            &manager_roots,
            &probe,
        );
        if legacy_shared_keychain {
            for install in &mut found {
                if install.login == LoginProbe::LoggedIn
                    && install.origin == InstallOrigin::ManagerTool
                {
                    install.notes.push(
                        "Signed in via a shared (pre-2.1.56) keychain entry — after importing, plan on one quick re-login inside AI Juggler.".to_string(),
                    );
                }
            }
        }
        found
    }
    fn vendor_default_dir(&self) -> Option<PathBuf> {
        home_dir().map(|home| home.join(".claude"))
    }
    fn shell_command(&self) -> Option<&'static str> {
        Some("claude")
    }
    fn host_apps(&self) -> Vec<juggler_adapter::live::HostApp> {
        crate::claude_live::host_apps()
    }
    fn resolved_binary(&self) -> Option<PathBuf> {
        self.resolve_bin()
    }
}

// AJ-E1545 / AJ-E1553 / AJ-E3210: `impl ToolSignIn`, by feature.
#[path = "claude_code_sign_in.rs"]
mod sign_in;

impl ToolLaunch for ClaudeCodeAdapter {
    fn login_spec(&self, state_dir: &Path) -> Result<LaunchSpec, AdapterError> {
        ClaudeCodeAdapter::login_spec_inherent(self, state_dir)
    }
    fn isolation_env_keys(&self) -> &'static [&'static str] {
        &[ENV_CONFIG_DIR, ENV_BIN_OVERRIDE]
    }
    // The credentials only: the copyable shell line names what it removes,
    // and a parent session's markers matter only inside AI Juggler's own
    // launches (which remove them: `unset_inherited_credentials`).
    fn launch_unset_keys(&self) -> &'static [&'static str] {
        &INHERITED_CREDENTIAL_KEYS
    }
    fn isolation_env_value(&self, state_dir: &Path) -> Option<String> {
        let value = config_dir_value(state_dir);
        (value != juggler_adapter::launch::ENV_UNSET).then_some(value)
    }
    fn resume_args(&self, conversation_id: &str) -> Option<Vec<String>> {
        crate::codex::refuse_option_like(conversation_id).ok()?;
        Some(vec!["--resume".into(), conversation_id.to_owned()])
    }
    /// rc19: Claude Code resumes by an id in UUID form only; any other
    /// `--resume` value is a name to look for, and it shows its Resume
    /// picker ("No sessions match") instead of the conversation. A copy an
    /// older AI Juggler made (`<id>-fork-…`) has such an id.
    fn resume_refusal(&self, conversation_id: &str) -> Option<String> {
        (!juggler_adapter::handover::is_uuid_form(conversation_id)).then(|| {
            "Claude Code can't open this copy by its id (an older AI Juggler made it): \
             continue the conversation it was copied from, or switch that one again"
                .to_owned()
        })
    }
    /// `claude --session-id <id>`, in the session's own folder: Claude
    /// Code names a new conversation by the caller's id (a UUID only).
    fn named_launch_spec(
        &self,
        account: &Account,
        profile: &Profile,
        cwd: &Path,
        conversation_id: &str,
    ) -> Result<Option<LaunchSpec>, AdapterError> {
        crate::codex::refuse_option_like(conversation_id)?;
        if !juggler_adapter::handover::is_uuid_form(conversation_id) {
            return Ok(None);
        }
        let mut spec = self.launch_spec(account, profile, cwd, &LaunchMode::Interactive)?;
        spec.cwd = cwd.to_path_buf();
        spec.args
            .extend(["--session-id".to_owned(), conversation_id.to_owned()]);
        Ok(Some(spec))
    }
    fn launch_spec(
        &self,
        account: &Account,
        profile: &Profile,
        cwd: &Path,
        mode: &LaunchMode,
    ) -> Result<LaunchSpec, AdapterError> {
        let Some(bin) = self.resolve_bin() else {
            return Err(AdapterError::InvalidLaunch(
                "claude binary not found; run discovery for details".into(),
            ));
        };
        // AJ-E1540: a resumed or primed session continues work that lives
        // in `cwd` (its conversation, its files): it runs there. The
        // launch settings' folder is only where a fresh session starts.
        let effective_cwd = match mode {
            LaunchMode::Resume { .. } | LaunchMode::Primed { .. } => cwd.to_path_buf(),
            _ => profile
                .default_cwd
                .clone()
                .unwrap_or_else(|| cwd.to_path_buf()),
        };
        // Launch-settings overrides first, isolation LAST: an
        // override can never repoint the config dir (AJ-E309 — the
        // env editor refuses these keys too; this is the backstop).
        let mut env: EnvMap = profile.settings_overlay.env.clone();
        env.insert(
            ENV_CONFIG_DIR.to_string(),
            config_dir_value(&account.state_dir),
        );
        unset_inherited_credentials(&mut env);
        let (mut args, needs_pty) = match mode {
            LaunchMode::Interactive => (Vec::new(), true),
            // `claude "<prompt>"` — an interactive session whose first
            // turn is the prompt (AJ-E706 T3 replay).
            // AJ-E1541: the handover's folder may be read without a
            // prompt. `--add-dir` takes several folders, so it comes after
            // the prompt (it would take the prompt for one).
            LaunchMode::Primed { prompt, read_dirs } => {
                let mut args = vec![prompt.clone()];
                if !read_dirs.is_empty() {
                    args.push("--add-dir".into());
                    args.extend(
                        read_dirs
                            .iter()
                            .map(|dir| dir.to_string_lossy().into_owned()),
                    );
                }
                (args, true)
            }
            // With `-p`, stream-json needs `--verbose`: without it Claude
            // Code 2.1.302 refuses to start ("--output-format=stream-json
            // requires --verbose"; the lab of 2026-10-25).
            LaunchMode::Headless { prompt } => (
                vec![
                    "-p".into(),
                    prompt.clone(),
                    "--output-format".into(),
                    "stream-json".into(),
                    "--verbose".into(),
                ],
                false,
            ),
            LaunchMode::Resume {
                session_id,
                delta_prompt,
            } => {
                // `--resume <id> "<delta>"` — the resumed conversation
                // receives the delta as its next user turn (E207). An id
                // that looks like an option is refused, never passed.
                crate::codex::refuse_option_like(session_id)?;
                let mut args = vec!["--resume".into(), session_id.clone()];
                if let Some(delta) = delta_prompt {
                    args.push(delta.clone());
                }
                (args, true)
            }
        };
        // Per-launch settings go in as flags, never as edits to the
        // folder's settings.json (ADR-0018 §3): the profile's model, and
        // the status line capture in AI Juggler's own folder — for a copy
        // as for an in-place account.
        let mut leading = Vec::new();
        if let Some(model) = &profile.settings_overlay.model {
            leading.extend(["--model".to_owned(), model.clone()]);
        }
        if let Some(root) = &self.overlays_root
            && let Ok(settings) = crate::quota_ingest::ensure_launch_overlay(
                root,
                account.id.as_str(),
                &account.state_dir,
            )
        {
            leading.extend([
                "--settings".to_owned(),
                settings.to_string_lossy().into_owned(),
            ]);
        }
        args.splice(0..0, leading);
        Ok(LaunchSpec {
            program: bin,
            args,
            env,
            cwd: effective_cwd,
            needs_pty,
        })
    }
    fn launch_ready(&self, state_dir: &Path) -> Result<(), juggler_adapter::readiness::NotReady> {
        crate::claude_ready::launch_ready_in(&claude_state_file(state_dir), state_dir)
    }
}

impl ToolConfig for ClaudeCodeAdapter {
    fn agent_bridge(
        &self,
        bridge: &juggler_adapter::BridgeLaunch,
        launch: &juggler_adapter::LaunchSpec,
    ) -> Result<juggler_adapter::BridgeInjection, String> {
        Ok(crate::claude_bridge::injection(bridge, &launch.args))
    }
    fn sealed_launch(
        &self,
        dir: &Path,
        args: &[String],
    ) -> Option<juggler_adapter::BridgeInjection> {
        Some(crate::claude_bridge::sealed(dir, args))
    }
    fn endpoint_wire(&self) -> Option<juggler_adapter::endpoint::WireApi> {
        Some(juggler_adapter::endpoint::WireApi::Anthropic)
    }
    fn configure_endpoint(
        &self,
        state_dir: &Path,
        endpoint: &juggler_adapter::endpoint::ServiceEndpoint,
        model: &str,
    ) -> Result<(), AdapterError> {
        crate::claude_endpoint::configure(state_dir, endpoint, model)
    }
    fn screen_ask(&self, tail: &str) -> Option<String> {
        crate::claude_ready::screen_ask(tail)
    }
}

impl ToolInventory for ClaudeCodeAdapter {
    fn inventory(
        &self,
        state_dir: &Path,
        project: Option<&Path>,
    ) -> Vec<juggler_adapter::inventory::Item> {
        crate::claude_inventory::inventory(state_dir, &claude_state_file(state_dir), project)
    }
    fn can_set_up(
        &self,
        item: &juggler_adapter::inventory::Item,
    ) -> juggler_adapter::inventory::SetUp {
        crate::claude_inventory::can_set_up(item)
    }
    fn used_in(
        &self,
        transcript: &Path,
    ) -> Option<Vec<(juggler_adapter::inventory::ItemKind, String)>> {
        crate::claude_used::used_in(transcript)
    }
    // D-51: its auto memory, `projects/<project>/memory/`.
    fn keeps_project_memory(&self) -> bool {
        true
    }
    fn project_memory(
        &self,
        state_dir: &Path,
        project: &Path,
    ) -> Option<juggler_adapter::memory::ProjectMemory> {
        crate::claude_memory::project_memory(state_dir, project)
    }
    fn add_project_memory(
        &self,
        state_dir: &Path,
        project: &Path,
        from: &juggler_adapter::memory::ProjectMemory,
    ) -> Result<juggler_adapter::memory::MemoryAdded, AdapterError> {
        crate::claude_memory::add(state_dir, project, from)
    }
    fn how_to_get(
        &self,
        item: &juggler_adapter::inventory::Item,
        state_dir: &Path,
    ) -> juggler_adapter::inventory::GetIt {
        // The folder as the user's shell reads it: `$HOME/…`, quoted.
        let env = config_dir_value(state_dir);
        let shown = if env == juggler_adapter::launch::ENV_UNSET {
            String::new()
        } else {
            home_dir()
                .and_then(|home| {
                    Path::new(&env)
                        .strip_prefix(&home)
                        .ok()
                        .map(|rest| format!("$HOME/{}", rest.to_string_lossy()))
                })
                .unwrap_or(env)
        };
        crate::claude_inventory::how_to_get(item, &shown)
    }
    fn set_up(
        &self,
        state_dir: &Path,
        project: Option<&Path>,
        item: &juggler_adapter::inventory::Item,
    ) -> Result<juggler_adapter::inventory::Applied, AdapterError> {
        let claude = self
            .resolve_bin()
            .ok_or_else(|| AdapterError::Unsupported("Claude Code isn't installed".to_owned()))?;
        let env = config_dir_value(state_dir);
        let env = if env == juggler_adapter::launch::ENV_UNSET {
            String::new()
        } else {
            env
        };
        crate::claude_inventory::set_up(
            state_dir,
            &claude,
            &env,
            &claude_state_file(state_dir),
            project,
            item,
        )
    }
}

impl ToolTranscripts for ClaudeCodeAdapter {
    // AJ-E3708: the `Stop` hook's closing words, the transcript, and the
    // task list (`TodoWrite`'s, or the task tools' files beside it).
    crate::task_lists::declare_excerpts!(
        juggler_adapter::excerpts::ExcerptSources::TURN_END_HOOK
            .union(juggler_adapter::excerpts::ExcerptSources::HISTORY)
            .union(juggler_adapter::excerpts::ExcerptSources::TASK_LIST)
            .union(juggler_adapter::excerpts::ExcerptSources::SHIPPED),
        ["TodoWrite"]
    );
    fn task_list(&self, transcript: &Path) -> Option<juggler_adapter::excerpts::TaskTally> {
        crate::claude_tasks::list_of(transcript)
    }
    fn reports_activity(&self) -> bool {
        true
    }
    fn subagent_support(&self) -> juggler_adapter::SubagentSupport {
        crate::claude_subagents::SUPPORT
    }
    fn subagent_reader(
        &self,
        scope: juggler_adapter::SubagentScope<'_>,
    ) -> Option<Box<dyn juggler_adapter::SubagentReader>> {
        crate::claude_subagents::reader(scope)
    }
    fn conversation_roots(&self, state_dir: &Path) -> Vec<PathBuf> {
        crate::claude_conversations::conversation_roots(state_dir)
    }
    fn conversation_files(&self, state_dir: &Path) -> Vec<PathBuf> {
        crate::claude_conversations::conversation_files(state_dir)
    }
    fn conversation_written(&self, state_dir: &Path, conversation_id: &str) -> Option<bool> {
        crate::claude_conversations::conversation_written(state_dir, conversation_id)
    }
    fn read_conversation(
        &self,
        path: &Path,
    ) -> Option<juggler_adapter::conversation::ConversationSummary> {
        crate::claude_conversations::read_conversation(path)
    }
    /// 2: who started it (`started_in`, ADR-0032 amendment 6, 0.4.2); 3: a
    /// session's id is its file's name (a fork, 0.4.3); 4: a script's run
    /// (`by_script`, `claude -p`: 0.4.3, D-102); 5: its title is the name
    /// Claude Code keeps (`custom-title`, `ai-title`), else its first
    /// prompt as `claude --resume` lists it (0.4.5).
    fn conversation_reader_version(&self) -> u32 {
        5
    }
    fn transcript_reader(
        &self,
        path: &Path,
        account: &str,
    ) -> Option<Box<dyn juggler_adapter::transcript_read::TranscriptReader>> {
        path.extension()
            .is_some_and(|ext| ext == "jsonl")
            .then(|| crate::claude_conversations::transcript_reader(account))
    }
    fn read_conversation_quick(
        &self,
        path: &Path,
    ) -> Option<juggler_adapter::conversation::ConversationSummary> {
        crate::claude_conversations::read_conversation_quick(path)
    }
    /// Claude keeps `projects/<mangled cwd>/<session>.jsonl`; the cwd
    /// is read from the file (never decoded from the name, H-3).
    fn locate_transcript(
        &self,
        state_dir: &Path,
        cwd: &Path,
        since_ms: i64,
        taken: &[PathBuf],
    ) -> Option<juggler_core::model::TranscriptRef> {
        let mut candidates = Vec::new();
        for project in std::fs::read_dir(state_dir.join("projects"))
            .ok()?
            .flatten()
        {
            let Ok(files) = std::fs::read_dir(project.path()) else {
                continue;
            };
            for file in files.flatten() {
                let path = file.path();
                if path.extension().is_some_and(|ext| ext == "jsonl") {
                    candidates.push(path);
                }
            }
        }
        only_since(candidates, since_ms, taken, |bytes| {
            juggler_adapter::handover::embedded_cwd(bytes)
                .is_some_and(|found| same_folder(&found, cwd))
        })
        .map(|path| juggler_core::model::TranscriptRef {
            native_id: Some(file_stem(&path)),
            path,
        })
    }
    fn watcher(&self, transcript_root: &Path) -> Result<Box<dyn SessionWatcher>, AdapterError> {
        ClaudeTranscriptWatcher::new(transcript_root)
            .map(|watcher| Box::new(watcher) as Box<dyn SessionWatcher>)
    }
}

impl ToolQuota for ClaudeCodeAdapter {
    // AJ-E1530 Req.1: Claude reports its limits only to its status line,
    // so the opt-in capture is the `statusLine` of the account's
    // `settings.json` (ADR-0018 amendment).
    fn limits_capture(&self) -> Option<juggler_adapter::LimitsCapture> {
        Some(juggler_adapter::LimitsCapture {
            file: "settings.json",
            key: "statusLine",
        })
    }
    fn limits_capture_value(
        &self,
        wrapper: &str,
        original: Option<&serde_json::Value>,
    ) -> Option<serde_json::Value> {
        // The user's own status line object keeps its other keys (its
        // padding, say); the wrapper runs their command after it captures.
        let mut value = original
            .and_then(serde_json::Value::as_object)
            .cloned()
            .unwrap_or_default();
        value.insert("type".into(), "command".into());
        value.insert("command".into(), wrapper.into());
        Some(serde_json::Value::Object(value))
    }
    fn limits_probe_spec(&self, state_dir: &Path) -> Option<LaunchSpec> {
        let bin = self.resolve_bin()?;
        let mut env = EnvMap::new();
        env.insert(ENV_CONFIG_DIR.to_string(), config_dir_value(state_dir));
        unset_inherited_credentials(&mut env);
        // 0.5.9 (usage freshness): every run on the cadence does only what
        // it is run for: no update check or download, no other traffic of
        // its own (both Claude Code's own documented switches).
        env.insert("DISABLE_AUTOUPDATER".to_string(), "1".to_string());
        env.insert(
            "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC".to_string(),
            "1".to_string(),
        );
        // An empty folder of AI Juggler's own: run in the profile, Claude
        // would treat it as a project (a trust prompt, a projects/ entry).
        // Named here, made only when the probe runs: reading the spec (to
        // say whether it is offered) creates nothing.
        let cwd = self.overlays_root.as_ref()?.join("limits-probe");
        Some(LaunchSpec {
            program: bin,
            args: crate::claude_limits::usage_probe_args(),
            env,
            cwd,
            needs_pty: false,
        })
    }
    fn limits_probe_reading_at(&self, state_dir: &Path) -> Option<i64> {
        crate::claude_limits::profile_limits(state_dir)?
            .cache
            .map(|cache| cache.fetched_at)
    }
    fn limits_probe_signed_out(&self, stderr: &str) -> bool {
        crate::claude_limits::probe_says_signed_out(stderr)
    }
    fn limits_probe_went_to_model(&self, stdout: &str) -> bool {
        crate::claude_limits::probe_went_to_model(stdout)
    }
    /// D-197: the Claude app fetches its plan usage when it opens. The lab
    /// (aij-test, 2026-12-11): it comes to the front when opened, so it is
    /// opened only while the user is away (`quota::app_launch`); opened
    /// so, its reading came in within 3 seconds.
    fn limits_app_refreshes(&self) -> bool {
        true
    }
    fn limits_app_reading_at(&self, instance_dir: &Path) -> Option<i64> {
        crate::claude_limits::app_usage_newest_at(instance_dir)
    }
    fn limit_hit(&self, tail: &str) -> Option<juggler_adapter::live::LimitHit> {
        crate::claude_limits::limit_hit_in_tail(tail)
    }
    fn limit_hits_at(
        &self,
        path: &Path,
    ) -> Vec<(
        PathBuf,
        juggler_core::quota::WindowKind,
        juggler_core::quota::QuotaSample,
    )> {
        crate::claude_limits::limit_hits_at(path)
    }
}

impl ToolLive for ClaudeCodeAdapter {
    fn session_process(
        &self,
        exe: Option<&Path>,
        args: &[String],
    ) -> Option<juggler_adapter::conversation::SessionProcess> {
        crate::claude_conversations::session_process(exe, args)
    }
    fn live_session_files(&self, profile_dir: &Path) -> Vec<PathBuf> {
        crate::claude_live::pid_files(profile_dir)
    }
    fn read_live_session(&self, path: &Path) -> Option<juggler_adapter::live::LiveSession> {
        crate::claude_live::read_pid_file(path)
    }
    fn app_session_files(&self, instance_dir: &Path) -> Vec<PathBuf> {
        crate::claude_live::app_files(instance_dir)
    }
    fn app_session_root(&self, instance_dir: &Path) -> Option<PathBuf> {
        Some(crate::claude_live::app_root(instance_dir))
    }
    fn read_app_session(&self, path: &Path) -> Option<juggler_adapter::live::AppSession> {
        crate::claude_live::read_app_file(path)
    }
    fn pending_ask(&self, tail: &str) -> Option<juggler_adapter::live::Ask> {
        crate::claude_asks::pending_ask(tail)
    }
}

impl ToolHandover for ClaudeCodeAdapter {
    // AJ-E1520 (0.2): its subagents, from its own records.
    fn switch_capabilities(&self) -> juggler_adapter::switching::SwitchCapabilities {
        crate::claude_handover::switch_answers
    }
    fn in_place_move(&self) -> Option<&dyn juggler_adapter::moving::InPlaceMove> {
        Some(&crate::claude_move::ClaudeMove)
    }
    fn state_reports(
        &self,
        launch: &juggler_adapter::reports::ReportsLaunch,
        args: &[String],
    ) -> Option<juggler_adapter::reports::ReportsInjection> {
        crate::claude_hooks::injection(launch, args)
    }
}

impl ToolRuntime for ClaudeCodeAdapter {
    fn slash_commands(
        &self,
        config_dir: &Path,
        cwd: Option<&Path>,
    ) -> Vec<juggler_adapter::runtime::compose::SlashCommand> {
        crate::claude_commands::slash_commands(config_dir, cwd)
    }
    fn host_family(&self) -> Option<&dyn juggler_adapter::live::HostFamily> {
        Some(&crate::claude_app_family::ClaudeAppFamily)
    }
    fn host_automation(&self) -> Option<&dyn juggler_adapter::automation::HostAutomation> {
        Some(&crate::claude_app_automation::ClaudeAppAutomation)
    }
    fn driven(&self) -> Option<&dyn juggler_adapter::DrivenRuntime> {
        Some(self)
    }
    /// D-29: Claude Code's prompt box reads a bracketed paste as one
    /// prompt of many lines; Return sends it.
    fn typed_prompt(&self, text: &str) -> Option<juggler_adapter::runtime::typed::TypedPrompt> {
        Some(juggler_adapter::runtime::typed::TypedPrompt::bracketed(
            text,
        ))
    }
    /// AJ-E3013: a Claude app profile's Code-tab sessions, attested from
    /// Claude Code's own registry and the app's own record; AJ-E3015
    /// (D-198): a CLI App's sessions, from the registry and Claude Code's
    /// own running code, however each was opened.
    fn app_peer(
        &self,
        kind: juggler_adapter::peer::AppKind,
    ) -> Option<&dyn juggler_adapter::peer::AppPeer> {
        Some(match kind {
            juggler_adapter::peer::AppKind::Desktop => &crate::claude_peer::ClaudeAppPeer,
            juggler_adapter::peer::AppKind::Cli => &crate::claude_cli_peer::ClaudeCliPeer,
        })
    }
    /// AJ-E3013: the plugin folder `skills/ai-juggler/` (Route A), in a
    /// desktop profile's or a CLI App's own Claude Code folder alike.
    fn app_connector(
        &self,
        kind: juggler_adapter::peer::AppKind,
    ) -> Option<&dyn juggler_adapter::connector::AppConnector> {
        Some(match kind {
            juggler_adapter::peer::AppKind::Desktop => &crate::claude_connector::ClaudeAppConnector,
            juggler_adapter::peer::AppKind::Cli => &crate::claude_connector::ClaudeCliConnector,
        })
    }
}

/// The AJ-E308 sign-in taxonomy — moved to the adapter contract for
/// AJ-E1301 (re-exported here so existing paths keep working).
pub use juggler_adapter::environment::LoginState;

impl ClaudeCodeAdapter {
    /// Probes whether the account in `state_dir` is logged in.
    ///
    /// Detection is metadata-only (ADR-0003): a non-empty
    /// `.credentials.json` inside the config dir, or — on macOS — the
    /// per-config-dir keychain entry (`Claude Code-credentials-{sha8}`,
    /// namespaced since Claude Code v2.1.56). A missing keychain entry
    /// simply reports `LoggedOut`; the user re-runs the vendor's own login.
    #[must_use]
    pub fn login_state(&self, state_dir: &Path) -> LoginState {
        // AJ-E308 Req.1: the seven-state classification — structure
        // and metadata only; credential CONTENTS are never read or
        // logged (ADR-0003).
        if std::fs::read_dir(state_dir).is_err() {
            return LoginState::Unknown; // probe failure ≠ logged out
        }
        if state_dir.join("claude-sso-session.json").exists() {
            return LoginState::SsoPending;
        }
        // Presence and size only: the file holds the OAuth tokens, and AI
        // Juggler never opens it (ADR-0003). Whether a sign-in has expired
        // can't be told without its contents; Claude says so itself when
        // it's used.
        if let Some(meta) = crate::sign_in::metadata(CLAUDE_CODE_ID, state_dir) {
            if meta.len() == 0 {
                return LoginState::Partial;
            }
            return LoginState::SignedIn;
        }
        if Self::settings_name_an_api_key(&state_dir.join("settings.json")) {
            return LoginState::ApiKey;
        }
        // 0.5.11: a keychain that couldn't tell (locked, kept off, no
        // answer) is never a sign-out: the folder's sign-in is Unknown.
        #[cfg(target_os = "macos")]
        {
            use juggler_adapter::keychain::Item;
            let mut items = vec![keychain_item(&namespaced_service(state_dir))];
            // The vendor's default folder runs without CLAUDE_CONFIG_DIR,
            // and its sign-in has the un-namespaced name (ADR-0018 §3).
            if items[0] != Item::Found && is_vendor_default_dir(state_dir) {
                items.push(keychain_item(SHARED_SERVICE));
            }
            if items.contains(&Item::Found) {
                return LoginState::SignedIn;
            }
            // The Keychain couldn't be asked: the folder's own state file
            // still says for sure when no one is signed in here.
            if items.contains(&Item::CantTell) {
                return if names_no_sign_in(state_dir) {
                    LoginState::LoggedOut
                } else {
                    LoginState::KeychainCantTell
                };
            }
        }
        LoginState::LoggedOut
    }

    /// True when settings.json carries a non-empty API-key FIELD. The file
    /// is streamed into a shape that keeps only whether each key field is
    /// filled; the key itself is skipped while parsing and never stored
    /// (ADR-0003).
    fn settings_name_an_api_key(path: &Path) -> bool {
        #[derive(Default, serde::Deserialize)]
        #[serde(default)]
        struct KeyShape {
            #[serde(rename = "primaryApiKey")]
            primary: crate::presence::Present,
            #[serde(rename = "apiKey")]
            camel: crate::presence::Present,
            api_key: crate::presence::Present,
        }
        let Ok(file) = std::fs::File::open(path) else {
            return false;
        };
        serde_json::from_reader::<_, KeyShape>(std::io::BufReader::new(file))
            .is_ok_and(|shape| shape.primary.0 || shape.camel.0 || shape.api_key.0)
    }

    /// Builds the launch spec for the vendor's own interactive login flow —
    /// the "guided terminal login" primitive (spec §4.1). AI Juggler spawns
    /// it; the user completes the OAuth flow; nothing is automated.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::InvalidLaunch`] when no claude binary is
    /// resolvable.
    pub fn login_spec_inherent(&self, state_dir: &Path) -> Result<LaunchSpec, AdapterError> {
        let Some(bin) = self.resolve_bin() else {
            return Err(AdapterError::InvalidLaunch(
                "claude binary not found; run discovery for details".into(),
            ));
        };
        let mut env = EnvMap::new();
        env.insert(ENV_CONFIG_DIR.to_string(), config_dir_value(state_dir));
        unset_inherited_credentials(&mut env);
        // Not the config folder itself: Claude would treat it as a project
        // (a trust prompt, a projects/ entry for the folder) — an empty
        // folder of AI Juggler's own, when there is one.
        let cwd = self
            .overlays_root
            .as_ref()
            .map(|root| root.join("sign-in"))
            .filter(|dir| std::fs::create_dir_all(dir).is_ok())
            .unwrap_or_else(|| state_dir.to_path_buf());
        Ok(LaunchSpec {
            program: bin,
            args: Vec::new(),
            env,
            cwd,
            needs_pty: true,
        })
    }
}

/// Creates the managed account dir (0700) and writes the AI Juggler marker
/// (0600) — the single directory-initialization path shared by
/// `prepare_account` and config import.
///
/// # Errors
///
/// Returns [`AdapterError::AccountDir`] when the dir or marker cannot be
/// written.
pub(crate) fn prepare_managed_dir(state_dir: &Path) -> Result<(), AdapterError> {
    prepare_managed_dir_for(state_dir, CLAUDE_CODE_ID)
}

/// The shared transcript-tree watcher (its own module, by feature).
pub(crate) use crate::transcript_watcher::ClaudeTranscriptWatcher;

/// Bounded recursive collection of `.jsonl` files (depth cap guards against
/// pathological symlink loops).
pub(crate) fn collect_jsonl(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    const MAX_DEPTH: usize = 8;
    if depth > MAX_DEPTH {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            collect_jsonl(&path, out, depth + 1);
        } else if path.extension().is_some_and(|ext| ext == "jsonl") {
            out.push(path);
        }
    }
}

/// The ONE file of `candidates` created at or after `since_ms` (2 s of
/// clock slack), not in `taken`, whose head satisfies `matches` — `None`
/// when there is none or more than one (never a guess between two).
pub(crate) fn only_since(
    candidates: Vec<PathBuf>,
    since_ms: i64,
    taken: &[PathBuf],
    matches: impl Fn(&[u8]) -> bool,
) -> Option<PathBuf> {
    let born_ms = |path: &Path| {
        let meta = std::fs::metadata(path).ok()?;
        let time = meta.created().or_else(|_| meta.modified()).ok()?;
        let since = time.duration_since(std::time::UNIX_EPOCH).ok()?;
        i64::try_from(since.as_millis()).ok()
    };
    let mut found = candidates
        .into_iter()
        .filter(|path| !taken.contains(path))
        .filter_map(|path| Some((born_ms(&path)?, path)))
        .filter(|(born, _)| *born >= since_ms.saturating_sub(2_000))
        .filter(|(_, path)| {
            // The head carries the cwd; a first line can be large (a
            // rollout's `session_meta` holds the base instructions), so
            // the bound is generous but finite.
            use std::io::Read as _;
            let mut head = Vec::new();
            std::fs::File::open(path)
                .and_then(|file| file.take(HEAD_LIMIT).read_to_end(&mut head))
                .is_ok_and(|_| matches(&head))
        })
        .map(|(_, path)| path);
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// How much of a transcript's head the cwd match reads.
const HEAD_LIMIT: u64 = 8 * 1024 * 1024;

/// The same folder, symlinks resolved when both sides exist (`/var` vs
/// `/private/var`), else the exact string.
pub(crate) fn same_folder(recorded: &str, cwd: &Path) -> bool {
    let recorded = Path::new(recorded);
    match (recorded.canonicalize(), cwd.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => recorded == cwd,
    }
}

/// The newlines in `path` from byte `from` on, read through a fixed
/// buffer, and the offset read up to.
pub(crate) fn newlines_from(path: &Path, from: u64) -> std::io::Result<(u64, usize)> {
    use std::io::{Read as _, Seek as _};
    let mut file = std::fs::File::open(path)?;
    file.seek(std::io::SeekFrom::Start(from))?;
    let mut buf = vec![0_u8; 1 << 20];
    let (mut at, mut lines) = (from, 0);
    loop {
        let got = file.read(&mut buf)?;
        if got == 0 {
            return Ok((at, lines));
        }
        // The pieces between newlines, less one: the newlines.
        lines += buf[..got].split(|byte| *byte == b'\n').count() - 1;
        at += got as u64;
    }
}

pub(crate) fn file_stem(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// ---- helpers -------------------------------------------------------------

/// The first `program` on the user's `PATH` (the login shell's, not the
/// one an app opened from Finder inherits — see `user_path`).
pub(crate) fn find_on_path(program: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) {
        format!("{program}.exe")
    } else {
        program.to_string()
    };
    juggler_adapter::user_path::find(&exe)
}

/// The user's home dir (`HOME` / `USERPROFILE`).
/// The un-namespaced Keychain service Claude Code uses when
/// `CLAUDE_CONFIG_DIR` is unset (the vendor's default folder).
#[cfg(target_os = "macos")]
const SHARED_SERVICE: &str = "Claude Code-credentials";

/// ADR-0018: true for the vendor's own default folder, `~/.claude`.
/// Only an in-place account can have it (copies live in AI Juggler's
/// data), and it is launched as the vendor runs it: with
/// `CLAUDE_CONFIG_DIR` unset, so its sign-in and state are the same.
#[must_use]
pub fn is_vendor_default_dir(dir: &Path) -> bool {
    home_dir().is_some_and(|home| is_vendor_default_dir_in(dir, &home))
}

/// [`is_vendor_default_dir`] for an explicit home folder (pure, testable).
/// The exact path only — not a link to it: a launch through a link sets
/// `CLAUDE_CONFIG_DIR` to the link, and that sign-in is namespaced.
#[must_use]
pub fn is_vendor_default_dir_in(dir: &Path, home: &Path) -> bool {
    let trimmed = PathBuf::from(dir.to_string_lossy().trim_end_matches('/'));
    trimmed == home.join(".claude")
}

/// The `CLAUDE_CONFIG_DIR` value for a folder: its exact path (Claude's
/// Keychain name hashes that string), or unset for the default folder.
fn config_dir_value(dir: &Path) -> String {
    home_dir().map_or_else(
        || dir.to_string_lossy().into_owned(),
        |home| config_dir_value_in(dir, &home),
    )
}

/// The `CLAUDE_CONFIG_DIR` value for an explicit home folder (pure, testable).
#[must_use]
pub fn config_dir_value_in(dir: &Path, home: &Path) -> String {
    if is_vendor_default_dir_in(dir, home) {
        juggler_adapter::launch::ENV_UNSET.to_owned()
    } else {
        dir.to_string_lossy().into_owned()
    }
}

/// Whether Claude Code has run with `dir` as its folder: it writes its
/// state file on a first run and a `projects/` folder for its sessions.
/// Settings alone (a folder someone made by hand) aren't a run.
#[must_use]
pub fn claude_has_run_in(dir: &Path) -> bool {
    claude_state_file(dir).is_file() || dir.join("projects").is_dir()
}

/// Claude Code's state file for a folder: inside it, or `~/.claude.json`
/// for the vendor's default folder (where Claude keeps it when
/// `CLAUDE_CONFIG_DIR` is unset).
#[must_use]
pub fn claude_state_file(dir: &Path) -> PathBuf {
    home_dir().map_or_else(
        || dir.join(".claude.json"),
        |home| claude_state_file_in(dir, &home),
    )
}

/// [`claude_state_file`] for an explicit home folder (pure, testable).
#[must_use]
pub fn claude_state_file_in(dir: &Path, home: &Path) -> PathBuf {
    // Unset, Claude keeps it at ~/.claude.json — prefer that over any
    // stale ~/.claude/.claude.json.
    if is_vendor_default_dir_in(dir, home) && home.join(".claude.json").exists() {
        return home.join(".claude.json");
    }
    dir.join(".claude.json")
}

/// [`claude_state_file_in`] where "is it there" must be answered for sure
/// (0.5.11, a sign-in read): the default folder's `~/.claude.json` is
/// checked with `try_exists`, so a home that can't be looked in is an
/// error, never "it isn't there" (which would point at the folder's own
/// file and read a sign-out). Other callers keep [`claude_state_file`].
///
/// # Errors
///
/// Whether `~/.claude.json` is there couldn't be checked.
pub fn claude_state_file_checked_in(dir: &Path, home: &Path) -> std::io::Result<PathBuf> {
    if is_vendor_default_dir_in(dir, home) && home.join(".claude.json").try_exists()? {
        return Ok(home.join(".claude.json"));
    }
    Ok(dir.join(".claude.json"))
}

/// The user's home folder: the one helper's ([`juggler_adapter::home`]).
pub(crate) fn home_dir() -> Option<PathBuf> {
    juggler_adapter::home()
}

pub(crate) fn home_relative(relative: &str) -> Option<PathBuf> {
    home_dir().map(|home| home.join(relative))
}

pub(crate) fn existing(candidates: &[&str]) -> Option<PathBuf> {
    candidates.iter().map(PathBuf::from).find(|p| p.is_file())
}

/// The macOS keychain service name Claude Code namespaces per config dir
/// (since v2.1.56): `Claude Code-credentials-{first 8 hex of sha256(path)}`.
#[cfg(target_os = "macos")]
fn namespaced_service(state_dir: &Path) -> String {
    use sha2::{Digest, Sha256};

    let digest = Sha256::digest(state_dir.to_string_lossy().as_bytes());
    let hex = digest.iter().fold(String::new(), |mut out, b| {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
        out
    });
    format!("Claude Code-credentials-{}", &hex[..8])
}

/// Probes keychain entry existence (`juggler_platform::keychain`, never
/// the secret itself): found, not there, or couldn't tell (0.5.11).
#[cfg(target_os = "macos")]
fn keychain_item(service: &str) -> juggler_adapter::keychain::Item {
    use juggler_adapter::keychain::Item;
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};
    // Each answer is a `security` process: the account list asks once per
    // account, and the UI reads that list on every session event. With
    // eight live sessions that ran dozens of processes a minute and kept
    // the window busy (0.1.1, the maintainer's spinning wheel). An entry
    // that exists stays known for 30 s; a missing one, or one that
    // couldn't be told, only 3 s, so a fresh sign-in (or an unlocked
    // keychain) still shows almost at once.
    static SEEN: OnceLock<Mutex<HashMap<String, (Instant, Item)>>> = OnceLock::new();
    // A test's answer on its thread is never cached, nor a cached one read.
    if juggler_adapter::keychain::faked_here() {
        return juggler_adapter::keychain::item(service, None);
    }
    let seen = SEEN.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(cache) = seen.lock()
        && let Some((at, item)) = cache.get(service)
    {
        let fresh_for = if *item == Item::Found {
            Duration::from_secs(30)
        } else {
            Duration::from_secs(3)
        };
        if at.elapsed() < fresh_for {
            return *item;
        }
    }
    // The keychain's one door: nothing runs in a lab or replica run.
    let item = juggler_adapter::keychain::item(service, None);
    if let Ok(mut cache) = seen.lock() {
        cache.insert(service.to_owned(), (Instant::now(), item));
    }
    item
}

/// 0.5.11: whether the folder's state file says for sure that no one is
/// signed in here (Claude Code writes `oauthAccount` there at each
/// sign-in): the folder is there and its state file isn't, or the file
/// reads and names no sign-in ([`probe_claude_identity`]'s definite
/// sign-out). A Keychain that couldn't be asked is then no doubt.
#[cfg(target_os = "macos")]
fn names_no_sign_in(state_dir: &Path) -> bool {
    probe_claude_identity(state_dir) == juggler_adapter::IdentityProbe::SignedOut
}

/// [`keychain_item`] as a yes or no: couldn't tell is no (for a scan that
/// moves nothing).
#[cfg(target_os = "macos")]
fn keychain_entry_exists(service: &str) -> bool {
    keychain_item(service) == juggler_adapter::keychain::Item::Found
}

/// AJ-E1001: Claude Code's sign-in metadata for a config dir (see
/// [`ClaudeCodeAdapter::probe_identity`]).
#[must_use]
pub fn probe_claude_identity(state_dir: &Path) -> juggler_adapter::IdentityProbe {
    match home_dir() {
        Some(home) => probe_claude_identity_in(state_dir, &home),
        None => probe_claude_state(state_dir, Ok(state_dir.join(".claude.json"))),
    }
}

/// [`probe_claude_identity`] for an explicit home folder (pure but for the
/// files it reads, testable).
#[must_use]
pub fn probe_claude_identity_in(state_dir: &Path, home: &Path) -> juggler_adapter::IdentityProbe {
    probe_claude_state(state_dir, claude_state_file_checked_in(state_dir, home))
}

/// 0.5.11 (the lost Account links): only a definite answer is a sign-out.
/// Signed out: the folder is there and its state file isn't, or the file
/// has no sign-in. A folder that isn't there (a drive not mounted, a
/// folder moved), a file that can't be read, and a sign-in with nothing
/// to name it by are "couldn't tell": the folder keeps its Account.
fn probe_claude_state(
    state_dir: &Path,
    file: std::io::Result<PathBuf>,
) -> juggler_adapter::IdentityProbe {
    use juggler_adapter::IdentityProbe;
    let unreadable = || IdentityProbe::Unverifiable {
        reason: "Claude Code's state file couldn't be read".into(),
    };
    let Ok(file) = file else {
        return unreadable();
    };
    let raw = match std::fs::read(&file) {
        Ok(raw) => raw,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // Missing in a folder that's there: signed out. The folder
            // itself gone (or not checkable): couldn't tell.
            return match state_dir.try_exists() {
                Ok(true) => IdentityProbe::SignedOut,
                Ok(false) | Err(_) => IdentityProbe::Unverifiable {
                    reason: "Claude Code's folder isn't there just now".into(),
                },
            };
        }
        Err(_) => return unreadable(),
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&raw) else {
        return IdentityProbe::Unverifiable {
            reason: "Claude Code's state file couldn't be read".into(),
        };
    };
    let Some(oauth) = value.get("oauthAccount").filter(|v| v.is_object()) else {
        return IdentityProbe::SignedOut;
    };
    let text = |key: &str| {
        oauth
            .get(key)
            .and_then(serde_json::Value::as_str)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
    };
    let email = text("emailAddress");
    // A sign-in is there but names nothing to tell it by: couldn't tell
    // (never a sign-out).
    let Some(subject) = text("accountUuid").or_else(|| email.clone()) else {
        return IdentityProbe::Unverifiable {
            reason: "Claude Code's sign-in names no account".into(),
        };
    };
    let mut label = email.as_deref().map_or_else(
        || "signed in".to_owned(),
        juggler_adapter::identity::mask_email,
    );
    // SK-16: a personal organisation is named after its email, so any
    // email in its name is masked too.
    if let Some(org) = text("organizationName") {
        label = format!(
            "{label} · {}",
            juggler_adapter::identity::mask_emails_in(&org)
        );
    }
    IdentityProbe::SignedIn {
        subject,
        label,
        org: text("organizationUuid"),
    }
}

/// ADR-0019: Claude Code, described as data (every screen and command
/// reads this instead of the id).
#[must_use]
pub fn claude_code_spec() -> juggler_adapter::ToolSpec {
    use juggler_adapter::{SetupGroup, SignInWords, ToolFlags, ToolKind, ToolSpec, ToolTerms};
    let group = |id: &str,
                 title: &str,
                 path_contains: Option<&str>,
                 origin: Option<&str>,
                 shows_install| SetupGroup {
        id: id.to_owned(),
        title: title.to_owned(),
        path_contains: path_contains.map(str::to_owned),
        origin: origin.map(str::to_owned),
        shows_install,
    };
    ToolSpec {
        id: CLAUDE_CODE_ID.to_owned(),
        display_name: "Claude Code".to_owned(),
        short_name: "Claude".to_owned(),
        vendor: "Anthropic".to_owned(),
        mark: Some("claude".to_owned()),
        vendor_mark: Some("anthropic".to_owned()),
        install_url: Some("https://claude.com/download".to_owned()),
        install_command: Some("npm install -g @anthropic-ai/claude-code".to_owned()),
        sign_in: SignInWords {
            own: "Claude Code's own sign-in".to_owned(),
            short: "Claude Code's".to_owned(),
        },
        same_as: "as your Claude app".to_owned(),
        desktop_app: Some("Claude".to_owned()),
        // `plan-usage-history.json`, read by `claude_limits`.
        app_meter: true,
        kinds: vec![ToolKind::Cli, ToolKind::Desktop],
        rules_files: vec!["CLAUDE.md".to_owned()],
        // CLAUDE.md's import: a line `@path` reads that file in its place.
        rules_import: Some("@{file}".to_owned()),
        scan_hint: "Your default app, your Claude profiles and any other that looks like one. Nothing is changed."
            .to_owned(),
        // Grouped by kind of setup, not by app: the same folder serves the
        // Claude desktop app and `claude` in a terminal (0.0.6 dogfood).
        setup_groups: vec![
            group("profiles", "Your Claude profiles", Some("/ClaudeCodeProfiles/"), None, false),
            group("default", "The default app", None, Some("vendor-default"), true),
            group("other", "Other Claude Code apps", None, None, false),
        ],
        default_label: Some("Default".to_owned()),
        flags: ToolFlags {
            first_run: true,
            primary: true,
            // P2, live with the Lab App (2026-11-07).
            live_verified: Some("docs/qa/0.4-walks/P2.md"),
        },
        // Checked against the terms on 2026-10-23 (AJ-E1518's register).
        terms: Some(ToolTerms {
            name: "Anthropic's Consumer Terms".to_owned(),
            url: "https://www.anthropic.com/legal/consumer-terms".to_owned(),
            accounts: "For Pro and Max, the Consumer Terms say not to share an account or make it \
                       available to anyone else, and Anthropic says those plans' limits assume one \
                       person's use."
                .to_owned(),
            checked: "2026-10-23".to_owned(),
        }),
        // AJ-E1611: npm's `latest` [the tool's own published package].
        release_feed: Some(juggler_adapter::ReleaseFeed::Npm {
            package: "@anthropic-ai/claude-code".to_owned(),
        }),
        // D-128: read only, by the release flow's gate watch.
        version_probes: vec![juggler_adapter::VersionProbe::Command { program: "claude".to_owned() }, juggler_adapter::VersionProbe::DesktopApp { name: "Claude".to_owned() }],
        more_release_feeds: Vec::new(),
        update_command: Some("claude update".to_owned()),
        // The Floor: a warm workshop for the CLI, a pale studio for the
        // Claude app (SPEC §9.7).
        // ADR-0036 §2.2: inside `ToolObserves::backed_by` its capabilities.
        observes: juggler_adapter::ToolObserves {
            cli: juggler_adapter::Observes::TERMINAL_TURNS.union(juggler_adapter::Observes::RUNWAY),
            // AJ-E3705: its Code-tab conversations' turn ends, read from
            // their transcripts (`APP_TRANSCRIPTS`).
            desktop: juggler_adapter::Observes::RESTARTS
                .union(juggler_adapter::Observes::RUNWAY)
                .union(juggler_adapter::Observes::TURN_ENDS),
        },
        floor: juggler_adapter::FloorFamilies {
            desktop: Some("studio".to_owned()),
            ..juggler_adapter::FloorFamilies::all("workshop")
        },
    }
}

/// Whether a process is a `claude` CLI session: the one rule for it,
/// shared by everything that looks at running processes (This Mac's
/// tools, live conversations). The binary is `claude`, wherever it is
/// installed (the desktop app runs its Code sessions from
/// `…/claude-code/<version>/…/claude.app/Contents/MacOS/claude`), or the
/// npm package run by node. Claude Code also runs its search helpers as its
/// own executable under their names (`ugrep`, `rg` as the first command
/// word): the same binary, but never a session (QA on #126: five left
/// behind by a finished session read as five tools). So the binary has to
/// run as `claude`: its first command word, or a path to it (which may
/// hold spaces). An unreadable command line leaves it to the name and the
/// executable.
///
/// The native installer's `claude` (`~/.local/bin/claude`) is a link to
/// `~/.local/share/claude/versions/<version>`: the process's executable is
/// that versioned file, named for its version, and its command word stays
/// `claude` (the lab, 2026-10-26: such a session started in Terminal was
/// missing from This Mac and the live view).
#[must_use]
pub fn is_cli_process(name: &str, exe: Option<&Path>, command_line: &str) -> bool {
    if command_line.contains("@anthropic-ai/claude-code") {
        return true;
    }
    let installed = exe.is_some_and(is_installed_version);
    let binary = name == "claude"
        || installed
        || exe.is_some_and(|exe| exe.file_name().is_some_and(|file| file == "claude"));
    let cmd = command_line.trim_start();
    let runs_as_claude = cmd.split_whitespace().next().is_none_or(|first| {
        Path::new(first)
            .file_name()
            .is_some_and(|file| file == "claude")
            || (cmd.starts_with('/') && (cmd.ends_with("/claude") || cmd.contains("/claude ")))
            // Run by the versioned file's own path.
            || (installed && exe.is_some_and(|exe| cmd.starts_with(&*exe.to_string_lossy())))
    });
    binary && runs_as_claude
}

/// Whether `exe` is one of the native installer's versioned `claude`
/// files: `<…>/claude/versions/<version>`, the version digits and dots.
fn is_installed_version(exe: &Path) -> bool {
    let Some(version) = exe.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let parent = exe.parent();
    let in_versions = parent
        .and_then(Path::file_name)
        .is_some_and(|name| name == "versions")
        && parent
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .is_some_and(|name| name == "claude");
    in_versions
        && version.starts_with(|c: char| c.is_ascii_digit())
        && version.chars().all(|c| c.is_ascii_digit() || c == '.')
}

#[cfg(test)]
mod watcher_count_tests {
    use super::newlines_from;

    /// 0.1 QA: a growing transcript's lines are counted from where the last
    /// count stopped, never by reading the whole file again.
    #[test]
    fn newlines_are_counted_from_where_the_last_count_stopped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.jsonl");
        std::fs::write(&path, "a\nb\n").unwrap();
        assert_eq!(newlines_from(&path, 0).unwrap(), (4, 2));
        std::fs::write(&path, "a\nb\nc\nd").unwrap();
        assert_eq!(newlines_from(&path, 4).unwrap(), (7, 1));
        assert_eq!(newlines_from(&path, 0).unwrap(), (7, 3));
    }
}

#[cfg(test)]
mod has_run_tests {
    use super::claude_has_run_in;

    /// rc4 walk: a folder with only a `{}` settings.json was told "Signed
    /// in" through the shared (pre-2.1.56) sign-in. Claude Code never ran
    /// there; one it ran in has its state file or its sessions folder.
    #[test]
    fn a_folder_claude_never_ran_in_has_not_run() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("settings.json"), "{}").unwrap();
        assert!(!claude_has_run_in(dir.path()));
        std::fs::create_dir(dir.path().join("projects")).unwrap();
        assert!(claude_has_run_in(dir.path()));
        let other = tempfile::tempdir().unwrap();
        std::fs::write(other.path().join(".claude.json"), "{}").unwrap();
        assert!(claude_has_run_in(other.path()));
    }
}

#[cfg(test)]
mod limits_probe_tests {
    use juggler_adapter::ToolQuota as _;

    /// 0.5.9 (usage freshness): the run on the cadence turns off Claude
    /// Code's own update check and other traffic, and is still its own
    /// local `/usage`.
    #[test]
    fn the_usage_run_turns_off_updates_and_other_traffic() {
        let adapter = super::ClaudeCodeAdapter::with_bin("/bin/claude").with_overlays_root("/o");
        let spec = adapter
            .limits_probe_spec(std::path::Path::new("/p/claude-code-1"))
            .unwrap();
        assert_eq!(spec.env["DISABLE_AUTOUPDATER"], "1");
        assert_eq!(spec.env["CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC"], "1");
        assert_eq!(&spec.args[..2], ["-p", "/usage"]);
        assert!(spec.cwd.ends_with("limits-probe"));
    }
}
