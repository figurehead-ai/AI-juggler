//! The `HarnessAdapter` contract (spec §4, ADR-0002).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::capabilities::Capabilities;
use crate::discovery::DiscoveryReport;
use crate::environment::{DiscoveredInstall, ImportOutcome, LoginState, LoginUrl};
use crate::error::AdapterError;
use crate::launch::{DesktopLaunch, EnvMap, LaunchMode, LaunchSpec};
use crate::model::{Account, HarnessId, Profile};
use crate::watcher::SessionWatcher;

/// The only place harness specifics are allowed to live.
///
/// Implementations:
/// - are **read-only** toward harness state except inside
///   [`crate::ToolSignIn::prepare_account`], the single writer to a managed
///   account directory;
/// - declare `verified_against` versions and capability-probe at runtime —
///   never assume unadvertised capabilities;
/// - never touch vendor credentials' contents.
///
/// The trait is public, semver-protected API (guarded by
/// `cargo-semver-checks` in CI once the first stable release ships).
pub trait HarnessAdapter:
    ToolIdentity
    + ToolDiscovery
    + ToolSignIn
    + ToolLaunch
    + ToolConfig
    + ToolInventory
    + ToolTranscripts
    + ToolQuota
    + ToolLive
    + ToolHandover
    + ToolRuntime
{
}

/// Every type that implements each capability trait is a [`HarnessAdapter`].
impl<T> HarnessAdapter for T where
    T: ToolIdentity
        + ToolDiscovery
        + ToolSignIn
        + ToolLaunch
        + ToolConfig
        + ToolInventory
        + ToolTranscripts
        + ToolQuota
        + ToolLive
        + ToolHandover
        + ToolRuntime
{
}

/// AJ-E2016: Who the tool is: its id, what it supports, its spec and the versions this adapter was checked against.
pub trait ToolIdentity: Send + Sync {
    /// The harness this adapter integrates, e.g. `claude-code`.
    fn id(&self) -> HarnessId;
    /// What this harness integration supports.
    fn capabilities(&self) -> Capabilities;
    /// ADR-0019 §1: the tool described as data, for every layer that
    /// would otherwise branch on its id. The default claims nothing: the
    /// id as the name and the letter mark.
    fn spec(&self) -> crate::spec::ToolSpec {
        crate::spec::ToolSpec::generic(self.id().as_str())
    }
    /// Harness versions this adapter was validated against (spec §4
    /// version-pinning rule). Discovery compares against this list.
    fn verified_against(&self) -> &'static [&'static str];
    /// D-128, ADR-0035 §2: the features this adapter offers only for some
    /// of its tool's versions, with their compiled ranges, hard limits and
    /// shape-check revisions. They make up the remote configuration's
    /// `compat` section, which can narrow or turn them off; the adapter
    /// asks [`crate::compat::current`] where it decides to offer each. The
    /// default: none.
    fn compat_features(&self) -> &'static [crate::compat::CompatFeature] {
        &[]
    }
}

/// AJ-E2016: Finding the tool on this computer: its installs, managers, aliases, program and own desktop apps.
pub trait ToolDiscovery: ToolIdentity {
    /// Probes the machine: is the harness installed, at what version, and is
    /// that version verified? Never fails — problems are carried in the
    /// report.
    #[must_use]
    fn discover(&self) -> DiscoveryReport;
    /// Where the harness's program is, found from files alone: never run,
    /// never asked its version (the read-only test bridge's builds start no
    /// tool; `DiscoveryReport::located` makes the report). `None`: not
    /// found, or this adapter can't tell without running something.
    #[must_use]
    fn locate(&self) -> Option<PathBuf> {
        None
    }
    /// AJ-E2102 (ADR-0019): the tool's own apps, as data: how each is
    /// recognised in a parent chain, its instances, and its links.
    /// Default: none.
    #[must_use]
    fn host_apps(&self) -> Vec<crate::live::HostApp> {
        Vec::new()
    }
    /// Scans the machine for existing installations of this harness
    /// (smart onboarding, spec §12). Metadata-only: presence, size,
    /// timestamps — never file contents. Adapters that cannot scan return
    /// an empty list; scanning never fails.
    #[must_use]
    fn scan_environment(&self) -> Vec<DiscoveredInstall> {
        Vec::new()
    }
    /// Shell rc assignments pointing at this harness's config dirs
    /// (AJ-E302 S5): path values only, source file + line recorded.
    /// Default: none — adapters opt in.
    fn scan_shell_aliases(&self) -> Vec<crate::environment::AliasHint> {
        Vec::new()
    }
    /// Other manager tools holding this harness's setups (AJ-E302
    /// S3/S4): metadata only (existence, counts, names — never
    /// tokens). Default: none — adapters opt in.
    fn scan_managers(&self) -> Vec<crate::environment::ManagerHint> {
        Vec::new()
    }
    /// The vendor's own default folder (`~/.claude`, `~/.codex`), which
    /// launches with its isolation variable unset — the one home lookup
    /// the app and the adapter's launch rule share. Default: none.
    fn vendor_default_dir(&self) -> Option<std::path::PathBuf> {
        None
    }
    /// The command a user types to start this Provider against
    /// `state_dir` by hand — the Expert-setup snippet and the
    /// external-terminal login fallback (AJ-E309 Req.5). `None` when
    /// the Provider has no terminal entry point.
    #[must_use]
    fn shell_command(&self) -> Option<&'static str> {
        None
    }
    /// The binary this adapter would launch, when one is found (no
    /// process runs). The copyable line names it by its full path when
    /// [`crate::ToolDiscovery::shell_command`] isn't on the user's `PATH`.
    #[must_use]
    fn resolved_binary(&self) -> Option<std::path::PathBuf> {
        None
    }
}

/// AJ-E2016: Accounts: preparing a managed folder, sign-in state, first run, and importing or adopting an existing setup.
pub trait ToolSignIn: ToolIdentity {
    /// Prepares (idempotently) an isolated account state directory and
    /// returns the environment overlay that points the harness at it.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::AccountDir`] when the directory cannot be
    /// created or initialized.
    fn prepare_account(&self, state_dir: &Path) -> Result<EnvMap, AdapterError>;
    /// D-62 (AJ-E3202): whose sign-ins [`Self::probe_identity`] reads
    /// (`anthropic`, `openai`): one sign-in seen by two tools of one
    /// vendor is one Account. Default: the tool's own id.
    fn sign_in_vendor(&self) -> String {
        self.id().to_string()
    }
    /// AJ-E1001: who this Account's state dir is signed in as —
    /// metadata only (a stable account id and a masked label), never
    /// credential content. Default: `Unverifiable` (the Instance shows
    /// `Identity unverified`, never a pretended check); 0.4.1: where
    /// [`Self::login_state`] says it runs on an API key,
    /// `SignedInWithKey` (a definite answer naming no account), in the
    /// same words.
    fn probe_identity(&self, account: &Account) -> crate::identity::IdentityProbe {
        crate::identity::key_or_no_metadata(
            self.login_state(&account.state_dir) == LoginState::ApiKey,
            &self.spec().display_name,
        )
    }
    /// AJ-E3210 (D-63 as amended, Q1-A): the sign-in the tool's desktop
    /// app runs its sessions under in its instance `instance_dir`: the
    /// newest of its records' folders, by their names (nothing in them is
    /// opened). `None`: no record yet ("Account not known yet"), or the
    /// tool has no desktop app.
    fn desktop_sign_in(&self, instance_dir: &Path) -> Option<crate::identity::SignInNames> {
        let _ = instance_dir;
        None
    }
    /// AJ-E3210 (Q2): which of the tool's runs wrote the sign-in in
    /// `state_dir`'s state last, for a folder its desktop app shares with
    /// its CLI (from what is already read for sessions). Default: can't
    /// be told.
    fn sign_in_writer(&self, state_dir: &Path) -> crate::identity::SignInWriter {
        let _ = state_dir;
        crate::identity::SignInWriter::Unknown
    }
    /// AJ-E308/AJ-E1301: the Account's sign-in state, probed from its
    /// state dir without reading credential contents (ADR-0003). The
    /// default — `LoggedOut` — is what Providers without a probe have
    /// always reported; an adapter that can tell overrides it.
    fn login_state(&self, state_dir: &Path) -> LoginState {
        let _ = state_dir;
        LoginState::LoggedOut
    }
    /// 0.3.5: marks the tool's first-run setup done in `state_dir`, as the
    /// tool itself records it when its own setup ends, and nothing else
    /// (for [`crate::readiness::NotReady::FirstRun`]; only when the user
    /// starts something that launches there).
    ///
    /// # Errors
    ///
    /// The tool has no such step, or the write failed.
    fn complete_first_run(&self, state_dir: &Path) -> Result<(), AdapterError> {
        let _ = state_dir;
        Err(AdapterError::Unsupported(
            "this tool has no first-run setup to finish".into(),
        ))
    }
    /// Copy-imports an existing config dir (found via
    /// [`crate::ToolDiscovery::scan_environment`]) into a fresh managed state
    /// dir. Read-only toward `source`: a byte copy with rebuildable caches
    /// skipped; the source is never written to or marked.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::Unsupported`] when this adapter cannot
    /// import, [`AdapterError::AccountDir`] for path/size problems and
    /// copy failures (message carries the plain-language reason).
    fn import_account(&self, source: &Path, dest: &Path) -> Result<ImportOutcome, AdapterError> {
        let _ = (source, dest);
        Err(AdapterError::Unsupported(
            "this adapter cannot import existing configurations".into(),
        ))
    }
    /// ADR-0018: checks an existing config dir can be used where it is
    /// (an in-place account) and reports its sign-in — nothing is copied
    /// or written. Default: unsupported, so the UI offers only a copy.
    ///
    /// # Errors
    ///
    /// [`AdapterError::Unsupported`] by default; otherwise
    /// [`AdapterError::AccountDir`] with the plain-language reason.
    fn adopt_account(&self, source: &Path) -> Result<ImportOutcome, AdapterError> {
        let _ = source;
        Err(AdapterError::Unsupported(
            "this tool's setups can only be copied for now".into(),
        ))
    }
    /// ADR-0018: whether [`crate::ToolSignIn::adopt_account`] is supported —
    /// the UI offers "use it where it is" only for these Providers.
    /// Default: false (the default `adopt_account` refuses).
    fn can_use_in_place(&self) -> bool {
        false
    }
    /// Whether the tool signs in from its own folder: given that folder
    /// (its folder variable set to it), it uses that folder's sign-in and
    /// no other (Codex's `auth.json`, or its Keychain entry for that folder
    /// when it's set to keep it there), never the default sign-in an unset
    /// variable would pick (Claude Code's login Keychain item). Default:
    /// false. The test bridge's lab uses it (ADR-0027 condition 7); a new
    /// `true` needs its own ruling (a test pins the set).
    fn default_folder_holds_sign_in(&self) -> bool {
        false
    }
    /// AJ-E307 Req.3: the pre-copy source inspection — metadata-only;
    /// the Confirm-source step's data (sizes, breakdown, evidence).
    ///
    /// # Errors
    ///
    /// [`AdapterError::Unsupported`] by default; adapters with a copy
    /// import surface their own typed failures.
    fn inspect_source(
        &self,
        source: &Path,
    ) -> Result<crate::environment::SourceInspect, AdapterError> {
        let _ = source;
        Err(AdapterError::Unsupported(
            "this adapter cannot inspect configurations".into(),
        ))
    }
    /// AJ-E307 Req.4: the settings-only degraded import — history
    /// dirs skipped, each skip recorded with its size.
    ///
    /// # Errors
    ///
    /// [`AdapterError::Unsupported`] by default; otherwise the same
    /// conditions as [`crate::ToolSignIn::import_account`].
    fn import_account_degraded(
        &self,
        source: &Path,
        dest: &Path,
    ) -> Result<ImportOutcome, AdapterError> {
        let _ = (source, dest);
        Err(AdapterError::Unsupported(
            "this adapter has no degraded import".into(),
        ))
    }
    /// The vendor's own web sign-in page, when one exists (the maximum
    /// login aid: we open the page, the user completes the vendor's flow).
    #[must_use]
    fn login_url(&self) -> Option<LoginUrl> {
        None
    }
    /// AJ-E1545 R8: how its sign-in's output is read: the hosts its
    /// sign-in pages are on and the words it waits for a pasted code with
    /// (the adapter's data; the reading is [`crate::sign_in_page::read`]).
    /// Default: `None`, a sign-in that can't be read: it keeps its terminal.
    fn sign_in_page_rule(&self) -> Option<&'static crate::sign_in_page::PageRule> {
        None
    }
    /// AJ-E1545 R8: the page its sign-in (`login_spec`'s run) shows on
    /// `output` (the terminal's [`crate::sign_in_page::plain_lines`]) and
    /// the device code with it, read by [`Self::sign_in_page_rule`].
    fn sign_in_page(&self, output: &str) -> Option<crate::sign_in_page::SignInPage> {
        crate::sign_in_page::read(output, self.sign_in_page_rule()?)
    }
    /// AJ-E1553: its sign-in file's size and time in `state_dir`
    /// (metadata only, never its contents), so a sign-in run where one
    /// already was can tell a new one was written. Default: `None` (the
    /// sign-in isn't a file, or can't be told): only
    /// [`Self::login_state`]'s change from signed out counts.
    fn sign_in_stamp(&self, state_dir: &Path) -> Option<crate::sign_in_page::SignInStamp> {
        let _ = state_dir;
        None
    }
}

/// AJ-E2016: Starting the tool: its launch and sign-in commands, desktop launch, readiness, the environment it gets and resuming a conversation.
pub trait ToolLaunch: ToolIdentity {
    /// Builds the launch specification for one session. The account carries
    /// the managed state directory the adapter itself prepared earlier via
    /// [`crate::ToolSignIn::prepare_account`].
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::InvalidLaunch`] for unsupported
    /// profile/mode combinations.
    fn launch_spec(
        &self,
        account: &Account,
        profile: &Profile,
        cwd: &Path,
        mode: &LaunchMode,
    ) -> Result<LaunchSpec, AdapterError>;
    /// Builds a desktop launch for the account (AJ-E413): the
    /// windowed app tracked as an Instance. Providers without a
    /// desktop app keep the default — `Unsupported`, and the core
    /// never offers the launch (capability-gated).
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::Unsupported`] when the provider ships no
    /// desktop app, [`AdapterError::InvalidLaunch`] for a missing binary.
    fn desktop_launch(&self, account: &Account) -> Result<DesktopLaunch, AdapterError> {
        let _ = account;
        Err(AdapterError::Unsupported(
            "this provider ships no desktop app".into(),
        ))
    }
    /// The per-Provider desktop isolation claim (AJ-E413 Req.1), shown
    /// verbatim on every desktop Instance of this provider. `None` for
    /// providers without a desktop app; single-account apps carry
    /// `Single-account app — Juggler tracks, cannot isolate` — never an
    /// implied isolation the vendor does not provide.
    fn desktop_isolation_label(&self) -> Option<&'static str> {
        None
    }
    /// 0.3.2: whether a launch into `state_dir` can go ahead, checked
    /// before a switch changes anything: the files the tool reads there
    /// (the OS may refuse them, [`crate::readiness::probe_read`]) and
    /// whether it is set up (else it opens on its own first-run setup).
    /// Default: ready.
    ///
    /// # Errors
    ///
    /// The first thing that keeps the launch from working.
    fn launch_ready(&self, state_dir: &Path) -> Result<(), crate::readiness::NotReady> {
        let _ = state_dir;
        Ok(())
    }
    /// Builds the launch spec for the vendor's own interactive login flow
    /// against a config dir — the guided-terminal login primitive (spec
    /// §4.1): AI Juggler spawns it in an embedded terminal; the user
    /// completes the OAuth flow; nothing is automated.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::Unsupported`] when the harness has no
    /// terminal login flow, [`AdapterError::InvalidLaunch`] when the
    /// binary cannot be resolved.
    fn login_spec(&self, state_dir: &Path) -> Result<LaunchSpec, AdapterError> {
        let _ = state_dir;
        Err(AdapterError::Unsupported(
            "this harness has no terminal login flow".into(),
        ))
    }
    /// Environment variables every launch removes from what it inherits
    /// (credentials that would override the account's own sign-in).
    /// Default: none.
    fn launch_unset_keys(&self) -> &'static [&'static str] {
        &[]
    }
    /// AJ-E1604: variables every launch sets to a fixed value, whatever
    /// Launch settings say (a guardrail: Grok Build reads the user's
    /// Claude and Cursor setups unless told not to). The copyable shell
    /// line sets them too, and each is one of
    /// [`crate::ToolLaunch::isolation_env_keys`] so no override reaches it.
    /// Default: none.
    fn launch_fixed_env(&self) -> &'static [(&'static str, &'static str)] {
        &[]
    }
    /// The value of the pinned isolation keys for `state_dir`, or `None`
    /// when the folder runs with that key unset (ADR-0018: the vendor's
    /// own default folder). Default: the path.
    fn isolation_env_value(&self, state_dir: &Path) -> Option<String> {
        Some(state_dir.to_string_lossy().into_owned())
    }
    /// The environment variables that fence an Account's isolated
    /// state for this Provider (AJ-E309). Launch-settings overrides
    /// may never set them — an override that repointed the config
    /// dir would silently break isolation. The FIRST key is the one
    /// that points the Provider at the state dir (the snippet sets
    /// it); later keys are reserved but never emitted.
    #[must_use]
    fn isolation_env_keys(&self) -> &'static [&'static str] {
        &[]
    }
    /// The isolation keys pinned to the Account's state dir itself —
    /// every one the shell snippet sets and the isolation check
    /// verifies. Default: the first isolation key (one variable points
    /// the Provider at its state); Codex also pins `CODEX_SQLITE_HOME`.
    #[must_use]
    fn pinned_env_keys(&self) -> &'static [&'static str] {
        let keys = self.isolation_env_keys();
        &keys[..keys.len().min(1)]
    }
    /// Every pinned isolation variable with its value for `state_dir`
    /// (AJ-E1521): `Some(path)` points the Provider at the Account's
    /// state, `None` runs with the variable unset (ADR-0018: the
    /// vendor's own default folder). Launches, the copyable shell line
    /// and the isolation check all read this one list. Default: every
    /// [`crate::ToolLaunch::pinned_env_keys`] entry set to
    /// [`crate::ToolLaunch::isolation_env_value`]; a Provider whose keys
    /// point at different folders inside the state dir overrides it.
    #[must_use]
    fn pinned_env(&self, state_dir: &Path) -> Vec<(&'static str, Option<String>)> {
        let value = self.isolation_env_value(state_dir);
        self.pinned_env_keys()
            .iter()
            .map(|key| (*key, value.clone()))
            .collect()
    }
    /// The environment a launch (or the sign-in flow) gets for
    /// `state_dir`: each [`crate::ToolLaunch::pinned_env`] variable set,
    /// or removed ([`crate::launch::ENV_UNSET`]) where it runs unset, every
    /// [`crate::ToolLaunch::launch_unset_keys`] one removed, and every
    /// [`crate::ToolLaunch::launch_fixed_env`] one set. A launch adds it
    /// after the Launch settings' overrides, so none of them reaches these.
    #[must_use]
    fn isolation_env(&self, state_dir: &Path) -> EnvMap {
        let unset = || crate::launch::ENV_UNSET.to_owned();
        let mut env: EnvMap = self
            .pinned_env(state_dir)
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value.unwrap_or_else(unset)))
            .collect();
        for key in self.launch_unset_keys() {
            env.insert((*key).to_owned(), unset());
        }
        for (key, value) in self.launch_fixed_env() {
            env.insert((*key).to_owned(), (*value).to_owned());
        }
        env
    }
    /// The pinned variables that are set for `state_dir` (what preparing
    /// an account folder hands back; one that runs unset is left out).
    #[must_use]
    fn pinned_set_env(&self, state_dir: &Path) -> EnvMap {
        self.pinned_env(state_dir)
            .into_iter()
            .filter_map(|(key, value)| Some((key.to_owned(), value?)))
            .collect()
    }
    /// The arguments that resume conversation `conversation_id` from a
    /// terminal, after [`crate::ToolDiscovery::shell_command`] (AJ-E1537's Copy
    /// resume command). `None` when the tool can't resume from a
    /// terminal, or the id looks like an option (never passed).
    #[must_use]
    fn resume_args(&self, conversation_id: &str) -> Option<Vec<String>> {
        let _ = conversation_id;
        None
    }
    /// Why a resume launch of `conversation_id` would not open that
    /// conversation, in words, so it is refused before any process
    /// starts; `None` when the tool opens it by that id. Default: `None`.
    #[must_use]
    fn resume_refusal(&self, conversation_id: &str) -> Option<String> {
        let _ = conversation_id;
        None
    }
    /// A new conversation in its terminal, in `cwd`, under the caller's
    /// id `conversation_id`, for a tool that lets the caller name one
    /// (Claude Code's `--session-id`): a driven session whose tool never
    /// wrote its conversation (no turn yet) goes on in its terminal under
    /// the id it had (F-rc3f-3). `Ok(None)` when the tool names its own
    /// (the default): the caller starts a new one, and says so.
    ///
    /// # Errors
    ///
    /// As [`Self::launch_spec`]; an id that reads as an option.
    fn named_launch_spec(
        &self,
        account: &Account,
        profile: &Profile,
        cwd: &Path,
        conversation_id: &str,
    ) -> Result<Option<LaunchSpec>, AdapterError> {
        let _ = (account, profile, cwd, conversation_id);
        Ok(None)
    }
    /// AJ-E1607: a helper the account's sessions share (Hermes Agent's
    /// gateway, the one writer of its sessions), started before the first
    /// session AI Juggler runs on the account and ended after its last
    /// ([`SessionHost`]). `Ok(None)`: the tool has none (the default), the
    /// account is the user's own folder (their helper is never started or
    /// stopped), or one AI Juggler didn't spawn already serves it (never
    /// touched).
    ///
    /// # Errors
    ///
    /// The helper can't be started; the session still runs (the tool's
    /// own client then starts its own, as when the user runs it).
    fn session_host(
        &self,
        account: &Account,
    ) -> Result<Option<Box<dyn SessionHost>>, AdapterError> {
        let _ = account;
        Ok(None)
    }
}

/// AJ-E1607: a helper process AI Juggler spawned for one account's
/// sessions ([`ToolLaunch::session_host`]), and owns: ending it (or
/// dropping it) ends it and everything it started.
pub trait SessionHost: Send {
    /// Its process (the leader of its group), which the app records so a
    /// helper left by a crash of AI Juggler is ended at its next start.
    fn pid(&self) -> u32;
    /// Whether it still runs (a helper that ended is reaped).
    fn running(&mut self) -> bool;
    /// Ends it and everything it started, and reaps it.
    fn stop(self: Box<Self>);
}

/// AJ-E2016: What AI Juggler may configure for a launch: an endpoint, the agent bridge, folder trust, and interactive-only accounts.
pub trait ToolConfig: ToolIdentity {
    /// AJ-E1603: why the account at `state_dir` may only be used by a
    /// person at the keyboard (its vendor's terms: Kimi Code's plans are
    /// "for interactive use only"), in words; `None` when nothing limits
    /// it. A launch nobody clicked (a restart after a crash) is never made
    /// for it, and the adapter refuses its headless runs.
    #[must_use]
    fn interactive_only(&self, state_dir: &Path) -> Option<String> {
        let _ = state_dir;
        None
    }
    /// AJ-E1601: the protocol this tool speaks when it runs through
    /// another service's published address (D-34); `None` when it can't.
    #[must_use]
    fn endpoint_wire(&self) -> Option<crate::endpoint::WireApi> {
        None
    }
    /// AJ-E1601: points the profile in `state_dir` — a folder AI Juggler
    /// made and marked as its own, never a user's setup — at `endpoint`
    /// with `model`. The key is never written: AI Juggler hands it to each
    /// session at launch, as [`crate::endpoint::ServiceEndpoint::key_env`].
    ///
    /// # Errors
    ///
    /// [`AdapterError::Unsupported`] when the tool can't run through
    /// another service, or `endpoint` speaks another protocol;
    /// [`AdapterError::AccountDir`] when the folder isn't AI Juggler's own
    /// or can't be written.
    fn configure_endpoint(
        &self,
        state_dir: &Path,
        endpoint: &crate::endpoint::ServiceEndpoint,
        model: &str,
    ) -> Result<(), AdapterError> {
        let _ = (state_dir, endpoint, model);
        Err(AdapterError::Unsupported(
            "this tool can't run through another service".into(),
        ))
    }
    /// AJ-E1704 (D-30): how this tool takes AI Juggler's agent tools for
    /// one launch, `launch` as the adapter built it: options to insert,
    /// variables to set (merged with what `launch` holds) and the files
    /// they name (written by the app into `bridge.dir`, AI Juggler's own
    /// folder), with only AI Juggler's tools pre-allowed. Never a secret
    /// (the key is in the environment; only its name is here) and never
    /// an edit to the user's setup. A tool that reads MCP servers only
    /// from its home keeps a standing entry in the Account's home when AI
    /// Juggler made that home ([`crate::agent_bridge::HomeEntry`]), and in
    /// no other.
    ///
    /// # Errors
    ///
    /// Why this launch can't get the tools as an MCP server, in plain
    /// words for the debug log (the default: the tool can't add one
    /// through its launch). Its session still gets the command line
    /// through its environment. An adapter that can declares
    /// [`crate::Capabilities::AGENT_BRIDGE`], and then refuses only a
    /// launch it truly can't serve (the conformance kit holds both).
    fn agent_bridge(
        &self,
        bridge: &crate::agent_bridge::BridgeLaunch,
        launch: &crate::launch::LaunchSpec,
    ) -> Result<crate::agent_bridge::BridgeInjection, String> {
        let _ = (bridge, launch);
        Err(crate::agent_bridge::NO_SERVER_AT_LAUNCH.to_owned())
    }
    /// AJ-E3002 R3: whether launches of the Account in `state_dir` get
    /// the agent tools as an MCP server, without launching or writing
    /// anything, so the UI labels a member honestly before a launch. It
    /// agrees with [`Self::agent_bridge`] for the same folder (the
    /// conformance kit holds it).
    ///
    /// # Errors
    ///
    /// Why not, in plain words (the default: from
    /// [`crate::Capabilities::AGENT_BRIDGE`]).
    fn agent_tools_for(&self, state_dir: &Path) -> Result<(), String> {
        let _ = state_dir;
        if self
            .capabilities()
            .contains(crate::Capabilities::AGENT_BRIDGE)
        {
            Ok(())
        } else {
            Err(crate::agent_bridge::NO_SERVER_AT_LAUNCH.to_owned())
        }
    }
    /// AJ-E3002 R3: a launch AI Juggler starts without its agent tools
    /// (`launch` as the adapter built it). A tool that keeps the bridge's
    /// server as a standing entry in its home ([`Self::agent_bridge`])
    /// would still offer its tools there and ask before each call: this
    /// leaves them out of this launch, by the tool's own per-launch
    /// options, never by changing its home. Applied by the app to every
    /// launch that doesn't get the tools as an MCP server. `None` (the
    /// default): nothing of AI Juggler's is in the tool's setup to leave
    /// out. What it holds is checked for every adapter by the conformance
    /// kit: it offers none of the tools, names no key, writes nothing.
    #[must_use]
    fn without_agent_tools(
        &self,
        off: &crate::agent_bridge::BridgeOff,
        launch: &crate::launch::LaunchSpec,
    ) -> Option<crate::agent_bridge::BridgeInjection> {
        let _ = (off, launch);
        None
    }
    /// P7 step 3: a launch whose session is in a sealed pool, when the
    /// tool has its own channel between sessions (Claude Code's
    /// cross-session messages): options and files that keep this session
    /// out of it, written into `dir` (AI Juggler's own folder). Applied
    /// last, whether or not the agent tools are on. `None` (the default):
    /// the tool has no such channel, or no launch option to close it.
    #[must_use]
    fn sealed_launch(
        &self,
        dir: &std::path::Path,
        args: &[String],
    ) -> Option<crate::agent_bridge::BridgeInjection> {
        let _ = (dir, args);
        None
    }
    /// Lab 2 (D-40): the question this tool asks before it works in a
    /// folder, whose answer it would save to the user's own config. AI
    /// Juggler asks it instead and passes the answer in memory
    /// ([`Self::apply_folder_trust`]). `None` (the default): the tool asks
    /// nothing AI Juggler needs to.
    #[must_use]
    fn folder_trust(&self) -> Option<crate::folder_trust::FolderTrust> {
        None
    }
    /// Whether the tool's own setup for `account` already decides `cwd`'s
    /// trust (the user chose in the tool): then AI Juggler passes nothing.
    /// Only reads.
    #[must_use]
    fn folder_trust_decided(&self, account: &crate::model::Account, cwd: &std::path::Path) -> bool {
        let _ = (account, cwd);
        false
    }
    /// Passes the user's trust choice for `cwd` to a launch of this tool
    /// (`args`, the terminal's or the driven one's), in memory only.
    fn apply_folder_trust(&self, args: &mut Vec<String>, cwd: &std::path::Path, trusted: bool) {
        let _ = (args, cwd, trusted);
    }
    /// The question the tool's own terminal screen waits on, read from the
    /// end of its output (`tail`, raw), for a session whose tool sends no
    /// state reports: it asks the person now, never "Working" (the rc27 P1
    /// walk: Codex at "Trust this folder?"). Default: its
    /// [`Self::folder_trust`] question, while the screen shows it.
    #[must_use]
    fn screen_ask(&self, tail: &str) -> Option<String> {
        let asks = self.folder_trust()?;
        asks.screen(tail).map(|screen| asks.asks(screen))
    }
}

/// AJ-E2016: The tool's own setup: skills, MCP servers and other items, how to get or set one up, and project memory.
pub trait ToolInventory: ToolIdentity {
    /// AJ-E1542: what this account has set up (MCP servers, skills,
    /// commands, subagents, user rules, plugins), read from its files.
    /// Never starts the tool or a server, and never keeps a secret's text
    /// (see [`crate::inventory`]). `project` adds what's set up for that
    /// project only. Default: nothing.
    #[must_use]
    fn inventory(&self, state_dir: &Path, project: Option<&Path>) -> Vec<crate::inventory::Item> {
        let _ = (state_dir, project);
        Vec::new()
    }
    /// AJ-E1542: whether this tool can set up `item`, which another
    /// account or tool has. Default: not yet.
    #[must_use]
    fn can_set_up(&self, item: &crate::inventory::Item) -> crate::inventory::SetUp {
        crate::inventory::SetUp::Impossible(format!("{} can't set up {} yet", self.id(), item.name))
    }
    /// What the conversation in `transcript` used: skills, commands, MCP
    /// servers, subagents and plugins, each by kind and name (a plugin by
    /// its name without the marketplace). `None` when this tool's
    /// transcripts don't say, which is never "not used"
    /// (switch-setup-items.md §3). Reads the file only. Default: `None`.
    #[must_use]
    fn used_in(&self, transcript: &Path) -> Option<Vec<(crate::inventory::ItemKind, String)>> {
        let _ = transcript;
        None
    }
    /// How the user finishes `item` on the account in `state_dir`
    /// themselves, in this tool's own words, when it can be set up but
    /// one step is theirs: giving a server the secret that is never
    /// copied (the steps and the command, with a placeholder). What comes
    /// with the account says how to turn it on in
    /// [`crate::inventory::SetUp::TurnOn`] instead. None of it blocks the
    /// switch. Default: no steps.
    #[must_use]
    fn how_to_get(
        &self,
        item: &crate::inventory::Item,
        state_dir: &Path,
    ) -> crate::inventory::GetIt {
        let _ = (item, state_dir);
        crate::inventory::GetIt::default()
    }
    /// AJ-E1542: sets up `item` in this account (only on the user's
    /// approval, after [`crate::ToolInventory::can_set_up`] said it can), and
    /// says how to undo it. Never replaces anything the account has.
    ///
    /// # Errors
    ///
    /// [`AdapterError::Unsupported`] when it can't; the write's error.
    fn set_up(
        &self,
        state_dir: &Path,
        project: Option<&Path>,
        item: &crate::inventory::Item,
    ) -> Result<crate::inventory::Applied, AdapterError> {
        let _ = (state_dir, project);
        Err(AdapterError::Unsupported(format!(
            "{} can't set up {} yet",
            self.id(),
            item.name
        )))
    }
    /// D-51: whether this tool keeps notes of its own about each project
    /// (Claude Code's auto memory), which a switch can offer to copy. A
    /// tool that doesn't: the switch says the notes stay with their own
    /// account. Default: it doesn't.
    #[must_use]
    fn keeps_project_memory(&self) -> bool {
        false
    }
    /// D-51: this account's notes for `project`, read through
    /// [`crate::memory::read`] (plain note files in the account's own
    /// folder, never a link). `None` when it has none. Reads only.
    #[must_use]
    fn project_memory(
        &self,
        state_dir: &Path,
        project: &Path,
    ) -> Option<crate::memory::ProjectMemory> {
        let _ = (state_dir, project);
        None
    }
    /// D-51: copies the notes in `from` that this account lacks for
    /// `project` (only on the user's approval), through
    /// [`crate::memory::add`]: new private files, never replacing a note
    /// that differs, the index merged, with how to undo it.
    ///
    /// # Errors
    ///
    /// [`AdapterError::Unsupported`] when this tool keeps no notes, or
    /// there's nothing to copy; the write's error.
    fn add_project_memory(
        &self,
        state_dir: &Path,
        project: &Path,
        from: &crate::memory::ProjectMemory,
    ) -> Result<crate::memory::MemoryAdded, AdapterError> {
        let _ = (state_dir, project, from);
        Err(AdapterError::Unsupported(format!(
            "{} doesn't keep notes for a project",
            self.id()
        )))
    }
}

/// AJ-E2016: Reading the tool's conversations and subagents, and watching its transcripts.
pub trait ToolTranscripts: ToolIdentity {
    /// AJ-E1303: finds the transcript of a session this Account started
    /// in `cwd` at or after `since_ms` (epoch ms) — the file the vendor
    /// created for it, read-only. Files in `taken` (linked to other
    /// sessions) are never candidates, and more than one remaining match
    /// is an honest `None`: a guess could hand one session another's
    /// conversation. Default: `None` (the switch then asks).
    fn locate_transcript(
        &self,
        state_dir: &Path,
        cwd: &Path,
        since_ms: i64,
        taken: &[std::path::PathBuf],
    ) -> Option<juggler_core::model::TranscriptRef> {
        let _ = (state_dir, cwd, since_ms, taken);
        None
    }
    /// AJ-E1529: the conversation files this account's tool keeps under
    /// `state_dir` (every one, AI Juggler's or not). Lists only; reads
    /// nothing. Default: none (a tool without a readable history).
    #[must_use]
    fn conversation_files(&self, state_dir: &Path) -> crate::conversation::ConversationFiles {
        let _ = state_dir;
        Vec::new()
    }
    /// 0.4.5 (AJ-E805): the folders under `state_dir` that hold every file
    /// [`crate::ToolTranscripts::conversation_files`] lists, each with
    /// everything under it: AI Juggler hears the system's file events there
    /// and reads again only what changed, rather than looking at every file
    /// on a timer. Names folders only; reads nothing. Default: none (the
    /// list looks at this tool's files on every pass, as before).
    #[must_use]
    fn conversation_roots(&self, state_dir: &Path) -> Vec<std::path::PathBuf> {
        let _ = state_dir;
        Vec::new()
    }
    /// AJ-E1703: its transcripts say what a session is working on (the
    /// files it changed, its task list's step), as a pool's context card
    /// reads them. Default: no; the card then says the tool doesn't report
    /// it (SK48-4), never that its transcript is still to be read.
    #[must_use]
    fn reports_activity(&self) -> bool {
        false
    }
    /// 0.4.3: the version of what [`crate::ToolTranscripts::read_conversation`]
    /// reads from a file. Bump it whenever a summary would say something
    /// else of an unchanged file (a new field, a changed rule): AI
    /// Juggler's saved conversation index keeps each file's summary until
    /// the file changes, so a summary read under the old rule stays wrong
    /// otherwise (0.4.2 added who started a session; summaries read before
    /// it put desktop sessions under CLI Apps for good).
    #[must_use]
    fn conversation_reader_version(&self) -> u32 {
        1
    }
    /// AJ-E1529: what one of [`crate::ToolTranscripts::conversation_files`] says
    /// about itself. Read-only; `None` when it isn't a conversation (empty,
    /// damaged beyond reading, another tool's file).
    #[must_use]
    fn read_conversation(&self, path: &Path) -> Option<crate::conversation::ConversationSummary> {
        let _ = path;
        None
    }
    /// 0.4.5 (AJ-E805): a reader for the conversation file at `path` that
    /// reads it as it grows ([`crate::transcript_read`]): the one reader AI
    /// Juggler's conversation list and usage reading both take from, handed
    /// only the lines written since its last read. `account` is the account
    /// its usage is counted under. `None` (the default): the tool's file
    /// isn't an append-only log (a record rewritten whole, or a store);
    /// [`crate::ToolTranscripts::read_conversation`] reads it whole each
    /// time it changes. A tool that gives one reads
    /// [`crate::ToolTranscripts::read_conversation`] through it too.
    #[must_use]
    fn transcript_reader(
        &self,
        path: &Path,
        account: &str,
    ) -> Option<Box<dyn crate::transcript_read::TranscriptReader>> {
        let _ = (path, account);
        None
    }
    /// QA batch 10: a quick read of a large conversation file, from its
    /// start and end only (`conversation::file_ends`): its id, folder,
    /// branch, first and last activity and, when the start has it, its
    /// title, with no tokens (they need the whole file). The index reads
    /// this first, so a running session shows within seconds, and
    /// [`crate::ToolTranscripts::read_conversation`] afterwards. `None`: no quick
    /// read (a small file, or a tool without one), read it whole.
    #[must_use]
    fn read_conversation_quick(
        &self,
        path: &Path,
    ) -> Option<crate::conversation::ConversationSummary> {
        let _ = path;
        None
    }
    /// rc30: whether the conversation kept in `path` holds a turn yet, its
    /// first message, as the file says now (a tool can write its file
    /// before any turn: a Codex rollout opens with its meta). `None` when
    /// this tool's files can't be read for it (nothing is refused then).
    #[must_use]
    fn holds_a_turn(&self, path: &Path) -> Option<bool> {
        match self.read_conversation_quick(path) {
            // A large file's ends: its first message is seen there, or
            // can't be told without reading it all (never refused on that).
            Some(quick) => quick.opening.is_some().then_some(true),
            None => self
                .read_conversation(path)
                .map(|summary| summary.opening.is_some()),
        }
    }
    /// AJ-E2311 6(b): whether conversation `conversation_id` is written
    /// under `state_dir`, where this tool keeps its conversations, so a
    /// resume by that id finds it. A restart asks before it resumes a
    /// session by its id: `Some(false)` (nothing there to resume) starts it
    /// again, saying why, instead of a resume the tool refuses ("No
    /// conversation found") and a terminal that fails the same way. Looks
    /// at names only; reads no file. `None` (the default, and for an id
    /// that isn't one this tool names, or a folder that can't be read):
    /// can't tell, so it is resumed as before.
    #[must_use]
    fn conversation_written(&self, state_dir: &Path, conversation_id: &str) -> Option<bool> {
        let _ = (state_dir, conversation_id);
        None
    }
    /// AJ-E1602: the conversations of a tool that keeps them all in one
    /// store (one database) rather than a file each, read in one pass,
    /// read-only. Each carries a key no file has (`<store>#<id>`) and when
    /// it last changed, so the index reads again only what changed.
    /// Default: none (the tool keeps a file per conversation, listed by
    /// [`crate::ToolTranscripts::conversation_files`]).
    #[must_use]
    fn stored_conversations(
        &self,
        state_dir: &Path,
    ) -> Vec<crate::conversation::StoredConversation> {
        let _ = state_dir;
        Vec::new()
    }
    /// AJ-E1605 Req.6: the turns of the conversation at `transcript` (its
    /// link), for a handover, when this tool keeps them its own way (a
    /// store, not a Claude Code or Codex transcript file): who spoke and
    /// what they said, oldest first, read-only. `None` (the default): the
    /// caller reads the link as a transcript file. An adapter that reads
    /// them also answers `None` when the record isn't in the shape it
    /// knows (never a half-read conversation).
    #[must_use]
    fn conversation_turns(&self, transcript: &Path) -> Option<Vec<crate::handover::TurnText>> {
        let _ = transcript;
        None
    }
    /// AJ-E3705 Part C: the turns of the session a store's link names
    /// (`<store>#<id>`), read-only ([`crate::stored_turns`]), the messages
    /// `window` names. `None` (the default): not a link to
    /// this tool's store, the tool doesn't keep its turns there, or the
    /// rows aren't in the shape the reader knows (never half read). An
    /// adapter that answers declares [`crate::Capabilities::STORED_TURNS`].
    #[must_use]
    fn stored_turns(
        &self,
        reference: &Path,
        window: crate::stored_turns::StoredWindow,
    ) -> Option<crate::stored_turns::StoredTurns> {
        let _ = (reference, window);
        None
    }
    /// AJ-E3705 Part C: what the session a store's link names is now (its
    /// message count and newest change), from one small query, so a read
    /// kept by it is read again only when it changed. `None` as for
    /// [`crate::ToolTranscripts::stored_turns`].
    #[must_use]
    fn stored_turns_stamp(&self, reference: &Path) -> Option<crate::stored_turns::StoreStamp> {
        let _ = reference;
        None
    }
    /// AJ-E3708: which of its tool's records give its feed items their
    /// excerpt ([`crate::excerpts`]); default none (facts only). The
    /// conformance kit holds each claim to its reader.
    #[must_use]
    fn excerpt_sources(&self) -> crate::excerpts::ExcerptSources {
        crate::excerpts::ExcerptSources::empty()
    }
    /// AJ-E3708: the task list a call (`tool`, `input`) wrote, as a count;
    /// `None` (default): none. Answering declares `TASK_LIST`.
    #[must_use]
    fn task_tally(
        &self,
        tool: &str,
        input: &serde_json::Value,
    ) -> Option<crate::excerpts::TaskTally> {
        let _ = (tool, input);
        None
    }
    /// AJ-E3708: the task list the tool keeps beside the session at
    /// `transcript` as it stands now, read-only; `None` (default): none.
    #[must_use]
    fn task_list(&self, transcript: &Path) -> Option<crate::excerpts::TaskTally> {
        let _ = transcript;
        None
    }
    /// AJ-E3706: what a command (`command`, its exit when the tool keeps
    /// it, the head of its output) shipped: a commit it made or a pull
    /// request it opened ([`crate::shipped`]); empty (default): nothing
    /// read. Answering declares [`crate::excerpts::ExcerptSources::SHIPPED`].
    #[must_use]
    fn shipped(
        &self,
        command: &str,
        exit: Option<i64>,
        output: &str,
    ) -> Vec<crate::shipped::Shipped> {
        let _ = (command, exit, output);
        Vec::new()
    }
    /// AJ-E3706: the commit the folder was at when conversation
    /// `conversation` started, as the tool recorded it under `state_dir`
    /// (Codex's `threads.git_sha`), read-only: the exact start of "the
    /// commits since it started". `None` (default): not recorded.
    #[must_use]
    fn start_commit(&self, state_dir: &Path, conversation: &str) -> Option<String> {
        let _ = (state_dir, conversation);
        None
    }
    /// Creates a watcher over the account's transcript root.
    ///
    /// # Errors
    ///
    /// Returns [`AdapterError::Watch`] when the root cannot be observed.
    fn watcher(&self, transcript_root: &Path) -> Result<Box<dyn SessionWatcher>, AdapterError>;
    /// AJ-E1520 (0.2): whether this tool's subagents can be listed, from
    /// which records, or why not. Every adapter answers: the default,
    /// [`crate::subagents::SubagentSupport::Unanswered`], is refused by the
    /// conformance kit (check 11).
    #[must_use]
    fn subagent_support(&self) -> crate::subagents::SubagentSupport {
        crate::subagents::SubagentSupport::Unanswered
    }
    /// AJ-E1520 (0.2): a reader of the subagents the conversation `scope`
    /// names started (and theirs), from the tool's own records, read-only.
    /// `None` when [`Self::subagent_support`] isn't supported, or the
    /// record isn't one of this tool's conversations.
    #[must_use]
    fn subagent_reader(
        &self,
        scope: crate::subagents::SubagentScope<'_>,
    ) -> Option<Box<dyn crate::subagents::SubagentReader>> {
        let _ = scope;
        None
    }
}

/// AJ-E2016: Usage and limits: what the tool spent, its limits and when one was hit.
pub trait ToolQuota: ToolIdentity {
    /// AJ-E1530 Req.1 (ADR-0018 amendment, opt-in): the one change this
    /// tool's own settings take so that its terminal sessions
    /// report their limits too: a top-level key of a settings
    /// file under the account's folder. `None` when the tool reports its
    /// limits some other way (Codex: in its rollouts), or not at all.
    #[must_use]
    fn limits_capture(&self) -> Option<LimitsCapture> {
        None
    }
    /// The value [`crate::ToolQuota::limits_capture`]'s key takes: a call
    /// to AI Juggler's capture (`wrapper`, one shell word) that keeps
    /// what the user's own value (`original`) said, so what they see is
    /// unchanged.
    #[must_use]
    fn limits_capture_value(
        &self,
        wrapper: &str,
        original: Option<&serde_json::Value>,
    ) -> Option<serde_json::Value> {
        let _ = (wrapper, original);
        None
    }
    /// D-39 (needs the maintainer's ruling; AI Juggler keeps it off until
    /// then): a short headless run of the tool's own usage command for the
    /// profile at `state_dir`. The tool asks its vendor with its own
    /// sign-in, which AI Juggler never sees, and keeps the answer where
    /// the tool's limit records are read. No model turn, no transcript.
    /// `None`: the tool has no such command, or isn't installed. The
    /// spec's `cwd` is a folder of AI Juggler's own that the run makes;
    /// asking for the spec writes nothing (it is read to say whether the
    /// probe is offered).
    #[must_use]
    fn limits_probe_spec(&self, state_dir: &Path) -> Option<LaunchSpec> {
        let _ = state_dir;
        None
    }
    /// D-181: when the reading [`Self::limits_probe_spec`]'s command leaves
    /// in the tool's records was taken (epoch ms), read before and after a
    /// run, so a run that left no newer reading says so ("no change")
    /// instead of "it answered". `None`: no such reading there.
    #[must_use]
    fn limits_probe_reading_at(&self, state_dir: &Path) -> Option<i64> {
        let _ = state_dir;
        None
    }
    /// D-181: whether the probe command's error output (`stderr`, read
    /// only to tell this and never kept or logged) says the tool's own
    /// sign-in in that folder has ended, so the run can't measure until
    /// the user signs it in again.
    #[must_use]
    fn limits_probe_signed_out(&self, stderr: &str) -> bool {
        let _ = stderr;
        false
    }
    /// 0.5.9 (usage freshness, the never-a-prompt guard): whether the probe
    /// command's standard output (`stdout`, its counters read only to tell
    /// this, never kept or logged) says the run went to the model, a turn
    /// or tokens spent, instead of the tool's own local command. Then it is
    /// never run again on that build of the tool. Default: `false`.
    #[must_use]
    fn limits_probe_went_to_model(&self, stdout: &str) -> bool {
        let _ = stdout;
        false
    }
    /// AJ-E1602 (ADR-0019 §2, the quota-source building block): usage from
    /// a tool that keeps it in a store queried by time (a database), not in
    /// files tailed by offset: every message changed at or after `since_ms`
    /// (epoch ms; 0 for all), each keyed so a message read twice counts
    /// once, and labelled as honestly as the store allows. `None`: the tool
    /// has no such store. `Some(Err)`: the store couldn't be read this time
    /// (a plain message, never a secret).
    fn usage_since(
        &self,
        account: &Account,
        since_ms: i64,
    ) -> Option<Result<Vec<juggler_core::quota::UsageEvent>, String>> {
        let _ = (account, since_ms);
        None
    }
    /// What the tail of an open session's transcript (`tail`: at most its
    /// last 64 KB, cut at a line start) says of a usage limit: the limit
    /// its last turn stopped at, from the tool's own record of it, when
    /// nothing has answered since. A warning that a limit is near, or a
    /// limit on one model only, is no hit. For a tool whose session stays
    /// open at its limit (an interactive one), so AI Juggler can say so
    /// while it waits. An adapter that answers declares
    /// [`crate::Capabilities::LIMIT_HITS`]. Default: nothing.
    #[must_use]
    fn limit_hit(&self, tail: &str) -> Option<crate::live::LimitHit> {
        let _ = tail;
        None
    }
    /// D-103.10: every limit hit the tool recorded at `path` (a transcript,
    /// or a folder of them: what a move renamed), each with the file it is
    /// in, its window and the reading (its instant and its reset), as the
    /// usage reading stores it. For giving the hits a moved conversation
    /// took along back to the account they happened on. Default: none.
    #[must_use]
    fn limit_hits_at(
        &self,
        path: &Path,
    ) -> Vec<(
        PathBuf,
        juggler_core::quota::WindowKind,
        juggler_core::quota::QuotaSample,
    )> {
        let _ = path;
        Vec::new()
    }
    /// AJ-E1603: the limit hit an open session holds, read by the adapter
    /// from the session's linked transcript `transcript` itself, for a
    /// tool whose record of hits isn't in that file's tail (Kimi Code's
    /// versioned event logs beside its record). `None`: the caller reads
    /// the tail with [`crate::ToolQuota::limit_hit`]. `Some(None)`: no hit
    /// holds. Default: `None`.
    #[must_use]
    fn session_limit_hit(&self, transcript: &Path) -> Option<Option<crate::live::LimitHit>> {
        let _ = transcript;
        None
    }
    /// D-106: whether [`crate::ToolQuota::plan_usage`] is offered for the
    /// account at `state_dir` (its sign-in is one the tool's service
    /// reports on). Reads which files are there, never a secret; starts
    /// nothing. Default: `false`.
    #[must_use]
    fn plan_usage_offered(&self, state_dir: &Path) -> bool {
        let _ = state_dir;
        false
    }
    /// D-106: asks the tool's own service for the account's plan usage
    /// now, bounded in time (it may start the tool's server briefly and
    /// stops it before returning). Called only on the usage cadence or
    /// when the user asks, never in a loop. `None`: not offered.
    /// `Some(Err)`: unknown this time, in plain words (never a secret).
    fn plan_usage(
        &self,
        account: &Account,
    ) -> Option<Result<crate::plan_usage::PlanReading, String>> {
        let _ = account;
        None
    }
    /// 0.5.9 (D-197, the second route): whether this tool's own desktop
    /// app fetches the plan's usage itself when a profile of it opens,
    /// leaving it in the profile's folder ([`Self::limits_app_reading_at`]).
    /// Then a closed profile whose folder can't measure with the tool's own
    /// usage command (its sign-in there ended) may be opened briefly,
    /// hidden, to refresh it. Default: `false`.
    #[must_use]
    fn limits_app_refreshes(&self) -> bool {
        false
    }
    /// When the newest usage reading the desktop app left in its profile
    /// folder `instance_dir` was taken, epoch ms. Default: `None`.
    #[must_use]
    fn limits_app_reading_at(&self, instance_dir: &Path) -> Option<i64> {
        let _ = instance_dir;
        None
    }
    /// 0.5.9 (D-197): whether [`Self::plan_usage`] must wait until no
    /// process of this tool holds the account's folder open (Codex: asking
    /// may renew the sign-in, and two renewals at once can reuse a
    /// single-use token). Default: `false`.
    #[must_use]
    fn plan_usage_waits_for_free_folder(&self) -> bool {
        false
    }
}

/// AJ-E2016: Sessions running now: their processes, live and app session files, and what a session's tail says.
pub trait ToolLive: ToolIdentity {
    /// AJ-E1529: whether a running process (its executable and its
    /// arguments, the first being the program) is one of this tool's
    /// sessions, and which conversation it resumes. Helpers and a desktop
    /// app's internals are not sessions. Default: never.
    #[must_use]
    fn session_process(
        &self,
        exe: Option<&Path>,
        args: &[String],
    ) -> Option<crate::conversation::SessionProcess> {
        let _ = (exe, args);
        None
    }
    /// AJ-E2101 (D-37): the per-session files in the profile at
    /// `profile_dir` that say which sessions are open (Claude Code's
    /// `sessions/<pid>.json`). Lists only; reads nothing. Default: none.
    #[must_use]
    fn live_session_files(&self, profile_dir: &Path) -> Vec<PathBuf> {
        let _ = profile_dir;
        Vec::new()
    }
    /// AJ-E2101: what one of [`crate::ToolLive::live_session_files`] says:
    /// the session, its pid and start time when recorded. Read-only and
    /// tolerant: `None` for a file of another shape. Default: `None`.
    #[must_use]
    fn read_live_session(&self, path: &Path) -> Option<crate::live::LiveSession> {
        let _ = path;
        None
    }
    /// AJ-E2101 (D-37): the sessions open now in the profile at
    /// `profile_dir`, from the tool's own per-session files (never a
    /// process's environment). Each names its pid and start time when the
    /// tool records them; the app checks both against the process table.
    #[must_use]
    fn live_sessions(&self, profile_dir: &Path) -> Vec<crate::live::LiveSession> {
        self.live_session_files(profile_dir)
            .iter()
            .filter_map(|path| self.read_live_session(path))
            .collect()
    }
    /// AJ-E2101: the files in which this tool's desktop app keeps its
    /// sessions, for the instance whose data folder is `instance_dir`.
    /// Lists only. Default: none.
    #[must_use]
    fn app_session_files(&self, instance_dir: &Path) -> Vec<PathBuf> {
        let _ = instance_dir;
        Vec::new()
    }
    /// The folder under which [`Self::app_session_files`] are kept for the
    /// instance at `instance_dir` (watched for file events, so a first
    /// record is heard at once). Default: none.
    #[must_use]
    fn app_session_root(&self, instance_dir: &Path) -> Option<PathBuf> {
        let _ = instance_dir;
        None
    }
    /// AJ-E2101: one of [`crate::ToolLive::app_session_files`], read field
    /// by field: its title, archived, when last in front, and the last
    /// turn's status word, never summary text. Default: `None`.
    #[must_use]
    fn read_app_session(&self, path: &Path) -> Option<crate::live::AppSession> {
        let _ = path;
        None
    }
    /// AJ-E2101: the sessions this tool's desktop app keeps in the
    /// instance at `instance_dir` (its sidebar).
    #[must_use]
    fn app_sessions(&self, instance_dir: &Path) -> Vec<crate::live::AppSession> {
        self.app_session_files(instance_dir)
            .iter()
            .filter_map(|path| self.read_app_session(path))
            .collect()
    }
    /// AJ-E2101: the sessions a running process of this tool holds open,
    /// from the files it has open (`open_files`, as the OS lists them) that
    /// lie in the profile at `profile_dir`. For a tool whose app serves its
    /// sessions from one process (the Codex app's server). Default: none.
    #[must_use]
    fn held_sessions(&self, profile_dir: &Path, open_files: &[PathBuf]) -> Vec<String> {
        let _ = (profile_dir, open_files);
        Vec::new()
    }
    /// AJ-E2101: whether a running process (its executable and arguments)
    /// serves this tool's sessions and holds their files open, so its open
    /// files say which are loaded (the Codex app's server). Default: never.
    #[must_use]
    fn is_session_server(&self, exe: Option<&Path>, args: &[String]) -> bool {
        let _ = (exe, args);
        false
    }
    /// 0.5.16: whether a session's child process is a command its agent ran.
    #[must_use]
    fn runs_command(&self, _exe: Option<&Path>, _args: &[String]) -> bool {
        false
    }
    /// AJ-E2107: what the tail of an open session's transcript says it
    /// waits on (`tail`: at most its last 64 KB, cut at a line start), for
    /// a session whose tool records no such word itself. Default: nothing.
    #[must_use]
    fn pending_ask(&self, tail: &str) -> Option<crate::live::Ask> {
        let _ = tail;
        None
    }
    /// What the tail of an open session's transcript (`tail`: at most its
    /// last 64 KB, cut at a line start) says of its last turn: running,
    /// waiting on the user, or ended. For a session whose tool records no
    /// state for it (the Codex app's threads, its CLI in a terminal).
    /// `None` when the tail doesn't say. Default: nothing.
    #[must_use]
    fn tail_turn(&self, tail: &str) -> Option<crate::live::TailTurn> {
        let _ = tail;
        None
    }
    /// What a session's own record says of its last turn, read from
    /// `transcript` (its link, as
    /// [`crate::ToolTranscripts::locate_transcript`] gave it), for a
    /// session whose tool sends no state reports: running, waiting on the
    /// user, or ended. A session whose last turn ended waits for the
    /// person, so the "probably stuck" guess never calls it stuck,
    /// however quiet it is. `None` when the record doesn't say (the
    /// guess then stands). Default: the tail of [`Self::turn_log`]'s
    /// file, as [`Self::tail_turn`] reads it; a tool whose record isn't
    /// read from a tail (a database, a log read whole) says it itself.
    #[must_use]
    fn last_turn(&self, transcript: &Path) -> Option<crate::live::TailTurn> {
        self.tail_turn(&crate::live::tail(&self.turn_log(transcript)?)?)
    }
    /// The file whose tail says a session's last turn
    /// ([`Self::last_turn`]), from `transcript` (its link): the link
    /// itself, or a log beside it. Default: none.
    #[must_use]
    fn turn_log(&self, transcript: &Path) -> Option<PathBuf> {
        let _ = transcript;
        None
    }
}

/// AJ-E2016: Switching between tools: what a switch keeps, and the state reports a tool's hooks send.
pub trait ToolHandover: ToolIdentity {
    /// AJ-E2306 (D-40): how this tool's terminal launch (arguments `args`)
    /// reports its exact state through the tool's own hooks: the whole new
    /// argument list and the files for `launch.dir`, AI Juggler's own
    /// folder. Never an edit to the user's setup, never a hook that decides
    /// anything for the user. `None` (the default): the tool has no hooks
    /// AI Juggler uses. An adapter that returns `Some` declares
    /// [`crate::Capabilities::STATE_REPORTS`] (the conformance kit holds both).
    #[must_use]
    fn state_reports(
        &self,
        launch: &crate::reports::ReportsLaunch,
        args: &[String],
    ) -> Option<crate::reports::ReportsInjection> {
        let _ = (launch, args);
        None
    }
    /// ADR-0028: this tool's answer for every switching capability
    /// ([`crate::switching::SwitchCapability`]): supported and how, or
    /// not and why. The default leaves them all unanswered, which the
    /// conformance kit (check 14) refuses.
    #[must_use]
    fn switch_capabilities(&self) -> crate::switching::SwitchCapabilities {
        crate::switching::unanswered
    }
    /// ADR-0031 (D-93): this tool's switch by move, where its two accounts
    /// keep conversations on one disk in one format: the adapter plans,
    /// AI Juggler's engine applies. `None` (the default): conversations
    /// only travel as a copy. An adapter that returns `Some` answers
    /// [`crate::switching::SwitchCapability::InPlaceMove`] Supported (the
    /// conformance kit holds both).
    #[must_use]
    fn in_place_move(&self) -> Option<&dyn crate::moving::InPlaceMove> {
        None
    }
}

/// AJ-E2016: Driving the tool and its desktop apps: the driven runtime, host family and host automation.
pub trait ToolRuntime: ToolIdentity {
    /// AJ-E2302 (D-40, ADR-0022): the tool's own protocol, for sessions
    /// AI Juggler drives instead of running its terminal UI. `None` (the
    /// default): the terminal is this tool's only runtime. An adapter that
    /// returns `Some` declares [`crate::Capabilities::PROTOCOL_SERVER`]
    /// (the conformance kit holds both).
    #[must_use]
    fn driven(&self) -> Option<&dyn crate::runtime::DrivenRuntime> {
        None
    }
    /// ADR-0028: the desktop app of this tool that keeps who started which
    /// session in its own records, when it has one (the Claude app); a
    /// switch carries those records so a family nests on the target.
    #[must_use]
    fn host_family(&self) -> Option<&dyn crate::live::HostFamily> {
        None
    }
    /// ADR-0028 (`automation_handover`): what wakes this tool's
    /// conversations by themselves, and how a switch hands it over. `None`
    /// when nothing does.
    #[must_use]
    fn host_automation(&self) -> Option<&dyn crate::automation::HostAutomation> {
        None
    }
    /// D-29: how `text` is typed as the next prompt into this tool's own
    /// terminal UI, for a session AI Juggler runs in its terminal; the app
    /// types it only at the tool's idle prompt, as its hooks report it.
    /// `None` (the default): this tool's terminal is never typed into, and
    /// its messages wait in its inbox until it reads them.
    #[must_use]
    fn typed_prompt(&self, text: &str) -> Option<crate::runtime::typed::TypedPrompt> {
        let _ = text;
        None
    }
    /// AJ-E3403: the commands this tool's `/` takes beyond its own, as
    /// its files name them (a project's in `cwd`, then the account's in
    /// `config_dir`), read-only, for the composer's `/` list. Default:
    /// none (the list is hidden).
    #[must_use]
    fn slash_commands(
        &self,
        config_dir: &Path,
        cwd: Option<&Path>,
    ) -> Vec<crate::runtime::compose::SlashCommand> {
        let _ = (config_dir, cwd);
        Vec::new()
    }
    /// AJ-E3013 (D-116, ADR-0020's D-116 addendum) and AJ-E3015 (D-198):
    /// who a keyless caller is, when it is one of the sessions of this
    /// tool's App of `kind`. `None` (the default): that kind's sessions
    /// can't be attested, and such calls are refused.
    #[must_use]
    fn app_peer(&self, kind: crate::peer::AppKind) -> Option<&dyn crate::peer::AppPeer> {
        let _ = kind;
        None
    }
    /// AJ-E3013 (D-116) and AJ-E3015: AI Juggler's connector in the own
    /// config folder of this tool's App of `kind`, as data. `None` (the
    /// default): no connector for that kind of App.
    #[must_use]
    fn app_connector(
        &self,
        kind: crate::peer::AppKind,
    ) -> Option<&dyn crate::connector::AppConnector> {
        let _ = kind;
        None
    }
}

pub use crate::shell_line::{shell_quote, shell_resume_snippet, shell_snippet, snippet_program};

/// Shared adapter handle type used by the registry and supervisor.
pub type SharedAdapter = Arc<dyn HarnessAdapter>;

/// ADR-0008 vocabulary alias: adapters integrate one *Provider*.
pub type ProviderAdapter = dyn HarnessAdapter;

/// AJ-E1530 Req.1: where a tool takes the opt-in limits capture: `key`,
/// top-level in `file` (relative to the account's folder).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LimitsCapture {
    /// The settings file, relative to the account's folder.
    pub file: &'static str,
    /// The top-level key whose value is set.
    pub key: &'static str,
}
