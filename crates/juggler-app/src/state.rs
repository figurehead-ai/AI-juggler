//! Application state: storage, adapter registry, supervisor — the single
//! backend instance behind every Tauri command (spec §2).

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use juggler_adapter::AdapterRegistry;
use juggler_core::model::SessionId;
use juggler_core::storage::Storage;
use juggler_supervisor::tree::LedgerStore as _;
use juggler_supervisor::{HeuristicEngine, HeuristicThresholds, LiveStatsCollector, Supervisor};

/// Everything the commands operate on. `storage` is `Mutex`-wrapped:
/// rusqlite connections are `Send` but not `Sync`.
pub struct AppState {
    /// AJ-E2907 R3: the launches under way, per launch settings.
    pub launches: crate::features::launch::in_flight::InFlight,
    /// What happened while this launch opened (AJ-E1103 counts it once
    /// stats start).
    pub launch_facts: LaunchFacts,
    /// App data directory (databases, managed accounts, packs).
    pub data_dir: PathBuf,
    /// SQLite persistence (accounts, profiles, sessions).
    pub storage: crate::held::Held<Storage>,
    /// Registered harness adapters.
    pub registry: AdapterRegistry,
    /// Process supervisor owning launched sessions.
    pub supervisor: Supervisor,
    /// Batched live process stats for the Instance read model (AJ-E401):
    /// owns the persistent process table so CPU% deltas survive ticks.
    /// Lock ordering: never held together with `storage`.
    pub resources: Mutex<LiveStatsCollector>,
    /// The machine's own signals (AJ-E1401): CPU, memory and pressure,
    /// swap, disks in use, power, thermal — sampled on the same 2 s tick —
    /// and the observed AI tools (AJ-E1402).
    /// Lock ordering: never held together with `resources` or `storage`;
    /// held only for the cheap part of a tick (the disk work, the storage
    /// read and the running-tools scan run outside it).
    pub machine: Mutex<crate::machine_health::MachineWatch>,
    /// The persistent spawn ledger handle (AJ-E501): queries + prune.
    pub ledger: std::sync::Arc<juggler_supervisor::tree::CoreLedgerStore>,
    /// The append-only cleanup audit (AJ-E509): intent before signal.
    pub audit: std::sync::Arc<juggler_core::storage::CleanupAuditRepo>,
    /// Per-Account cleanup tier opt-ins (AJ-E508, D-08): TWO separate
    /// toggles on their own WAL connection.
    pub cleanup_settings: std::sync::Arc<juggler_core::storage::CleanupSettingsRepo>,
    /// Live Tier-2 notices (AJ-E508 Req.1): one per crash-orphan, the
    /// Undo window's state. Entries exist only while a window is open.
    pub tier2_pending:
        Mutex<std::collections::HashMap<u32, crate::features::cleanup::dto::Tier2Notice>>,
    /// The one live preview session (AJ-E415 Req.5: one at a time).
    /// Lock ordering: never held together with `storage`.
    pub preview: Mutex<Option<crate::features::preview::PreviewSession>>,
    /// Per-Instance transcript parse offsets for running-model
    /// detection (AJ-E412): how many bytes each tail-scan has consumed,
    /// so the 2 s tick only ever parses NEW lines.
    pub model_offsets: Mutex<std::collections::HashMap<SessionId, u64>>,
    /// What this run told and saw of pull requests (the feed's shipped
    /// notices). Lock ordering: may be taken while `storage` is held;
    /// `storage` is never taken while it is.
    pub shipped: Mutex<crate::features::feed::shipped::Memory>,
    /// AJ-E1520 (0.2): each session's subagent reader, shared by its
    /// Subagents tab (the pages opened last) and the rail's count (the
    /// live sessions), and the count each live session last read.
    pub subagents: crate::features::subagents::Readers,
    /// AJ-E1703: what each live session is working on (its context card),
    /// read on the same tick.
    pub pool_activity: crate::features::pools::cards::Activity,
    /// AJ-E1704: the agent bridge — the sessions' keys (as hashes), the
    /// agents' status lines, and its socket once served.
    pub agent_bridge: crate::features::agent_bridge::Bridge,
    /// AJ-E2302 (D-40): the runtimes of the hosted sessions —
    /// the drivers of driven sessions, and why a session fell back to the
    /// terminal. Held in memory only.
    pub runtime: crate::features::runtime::Runtimes,
    /// E18: messages between agents — the delivery worker, who is typing
    /// where, and the last note each session got. The rest is storage.
    pub messages: crate::features::messages::Messages,
    /// 0.5.9 (D-196): the progress notes Bot asked of agents, by their
    /// turn (ids and times): every activity reader skips a note's turn.
    pub notes: crate::features::reports::note_turns::NoteTurns,
    /// AJ-E2401: the Processes view's one model of apps, sessions and
    /// their processes, rebuilt on the 2 s tick. Lock ordering: its own
    /// lock is never held while another is taken.
    pub processes: crate::features::processes::Processes,
    /// The Floor's snapshot, kept current once first asked for (AJ-E3505).
    pub floor: crate::features::floor::Floor,
    /// E19: tasks shared by pools — what tells the window. The rest is
    /// storage.
    pub tasks: crate::features::tasks::Tasks,
    /// 0.3: open sessions at their limit — each transcript's tail as last
    /// read, and driven sessions' marks. Held in memory only.
    pub limits: crate::features::sessions::limits::LimitWatch,
    /// F-rc3g-1: the last limits reading each folder's driven sessions
    /// stored, so the same one is stored again at most once a minute.
    /// Held in memory only.
    pub driven_readings: crate::features::quota::driven::DrivenReadings,
    /// Stuck/waiting/quota heuristics (AJ-E405); thresholds user-tunable
    /// via `heuristics.json`.
    pub heuristics: HeuristicEngine,
    /// AJ-E1004 Req.1: per-Provider no-output thresholds (seconds) by
    /// harness id, from `heuristics.json`'s `providers` map; a Provider
    /// without one uses the global threshold.
    pub provider_stuck_secs: std::collections::BTreeMap<String, u64>,
    /// AJ-E1010: where updating stands (in memory; the launch-check
    /// setting lives in app settings).
    pub updates: crate::updates::UpdateManager,
    /// AJ-E1205: held while a Cloud backup uploads (one at a time).
    pub cloud_uploading: Mutex<()>,
    /// AJ-E1007: held for the length of a transcript-indexing pass.
    pub indexing: Mutex<()>,
    /// AJ-E1206: the account's Mac directory and when it was read (read
    /// at most once a minute).
    pub account_directory: Mutex<Option<(i64, juggler_account::DeviceDirectory)>>,
    /// AJ-E1207: every file the last backup export opened (the guardrail
    /// audit: never an Account folder or Provider credential).
    pub export_reads: Mutex<Vec<std::path::PathBuf>>,
    /// Terminal ids with a live output forwarder (dedup: one forwarder per
    /// terminal no matter how often the UI re-attaches).
    pub terminal_taps: Mutex<std::collections::HashSet<String>>,
    /// AJ-E1553: the sign-ins running, finished or ended early.
    pub sign_ins: crate::features::sign_ins::SignIns,
    /// Live kill-ladder cancel flags by attempt id (AJ-E507 Req.3:
    /// the grace window is cancellable). Entries exist only while a
    /// ladder runs; flipped by `kill_cancel`.
    pub kill_cancels:
        Mutex<std::collections::HashMap<String, std::sync::Arc<std::sync::atomic::AtomicBool>>>,
    /// Fleet identity + signed peer registry (AJ-E702), loaded on first
    /// use. Lock ordering: never held together with `storage`.
    pub fleet: crate::fleet::FleetCell,
    /// The Fleet link (AJ-E704): off until the user turns it on.
    pub link: crate::link::LinkManager,
    /// The optional Figurehead account (AJ-E1202): silent until linked.
    pub figurehead: crate::figurehead::FigureheadManager,
    /// AJ-E808: installed Provider versions from the last discovery, so
    /// a fidelity-register PASS recorded on other versions reads
    /// UNVALIDATED (the upgrade resets it by itself).
    pub provider_versions: Mutex<std::collections::HashMap<String, String>>,
    /// Whether this run may start a tool to ask its version (F19 of the
    /// 0.2 walk): off under the read-only test bridge, where discovery
    /// reads files only. The one seam: `features::tools::discover`.
    pub tool_programs: crate::features::tools::ToolPrograms,
    /// Sessions a switch or switch-back is running for right now: one at
    /// a time per session (re-review of #132: off the main thread, two
    /// could run at once and transplant the same source twice).
    pub switching: Mutex<std::collections::HashSet<String>>,
    /// Sessions a switch is stopping (the rc27 P1 walk): their exit ends
    /// them "stopped by the switch", not "stopped by you"
    /// ([`Self::take_switch_stop`]).
    pub switch_stops: Mutex<std::collections::HashSet<SessionId>>,
    /// Sessions AI Juggler is stopping because their start without a
    /// terminal failed (F-rc3f-3): their exit ends them with that, not
    /// "stopped by you" ([`Self::take_failed_start`]).
    pub failed_starts: Mutex<std::collections::HashSet<SessionId>>,
    /// The first read of the tools' history, while it runs (the 0.2 walk,
    /// F6): what the screens say instead of a zero.
    pub usage_reading: std::sync::Arc<crate::usage_pipeline::Reading>,
    /// 0.5.3 (AJ-E805 R3): the usage pipeline's state between its passes
    /// (stored when it changed, at most every 30 s; see `usage_pipeline`).
    pub usage_kept: Mutex<crate::usage_pipeline::Kept>,
    /// AJ-E1529: every account's conversations, read from the tools' own
    /// files (kept in memory; rebuilt from the files after a restart).
    pub conversations: crate::features::conversations::ConversationIndex,
    /// 0.4.5 (AJ-E805): one reader per transcript, which the conversation
    /// list and the usage reading both take from.
    pub transcripts: crate::transcript_readers::Readers,
    /// AJ-E1538: the opt-in index of outside sessions' words, while on.
    pub outside_search: crate::features::outside_search::OutsideSearch,
    /// AJ-E1532: the icon each project's mark uses, as the project list
    /// last found it: the only files `projects_icon_read` reads.
    pub project_icons: std::sync::Mutex<std::collections::HashMap<String, PathBuf>>,
    /// D-38: the apps' icons read from their bundles, in memory and under
    /// `icons/` in the data folder.
    pub app_icons: crate::features::app_icons::IconCache,
    /// ADR-0023: the local caches' registry, budget and switch, as
    /// Settings left them.
    pub cache: crate::features::cache::Manager,
    /// AJ-E3102: every page's counts, kept in memory as one of the local
    /// caches and invalidated by stamp.
    pub relations: crate::features::relations::Relations,
    /// 0.3.3: the apps and profiles remembered (Open starts one; Keep
    /// alive starts it again).
    pub places: crate::features::places::Places,
    /// AJ-E1509: the restarts of crashed sessions so far, by lineage.
    pub restarts: std::sync::Mutex<crate::features::sessions::restart::Restarts>,
    /// AJ-E1509: what keeps the Mac awake and App Nap off for the sessions.
    pub awake: std::sync::Mutex<crate::features::app::awake::Awake>,
    /// AJ-E1509: sessions the last run's crash ended, to resume (where
    /// restarting is on) once the app is up.
    pub ended_by_crash: std::sync::Mutex<Vec<SessionId>>,
    /// AJ-E1509: the watchdog that reopens AI Juggler after a crash.
    pub watchdog: std::sync::Mutex<Option<std::process::Child>>,
    /// AJ-E1510: system notifications — what is due, and where a click goes.
    pub notifier: crate::features::notifications::Notifier,
    /// AJ-E3704 G3: each Account's share left as last published on the
    /// observation bus (in memory only).
    pub runway_left: crate::features::alerts::runway::Published,
    /// AJ-E1601 (D-34): where the keys of accounts through another service
    /// are kept (the Keychain, installed at startup).
    pub service_keys: crate::features::service_accounts::ServiceKeys,
    /// D-62: the Accounts by folder the last read gave, for a read that
    /// fails ([`crate::features::subscriptions::folder_accounts`]).
    pub folder_accounts: crate::features::subscriptions::LastRead,
    /// ADR-0037 §1.1: the memory store's writers, taken at start.
    pub memory_writers: crate::features::ai::memory::MemoryWriters,
    /// ADR-0038 (AJ-E3832): Bot's world model, its index built lazily.
    pub world: crate::features::ai::world::WorldModel,
    /// AJ-E3814: the watches at run time (the engine on the observation
    /// bus, and what fired for the notification path).
    pub watches: crate::features::watches::Watches,
    /// AJ-E3712: the agent digest at run time (its scheduler on the
    /// observation bus, its thread started on the first observation).
    pub digests: crate::features::digest::Digests,
    /// AJ-E2027 (ADR-0039): the one scheduler at run time.
    pub schedules: crate::features::schedule::Scheduler,
}

impl Drop for AppState {
    /// The state closed as asked (tests; the app itself marks a quit in
    /// its exit path, where nothing is dropped): not a crash, and its
    /// watchdog ends with it.
    fn drop(&mut self) {
        crate::features::app::crash::before_exit(self);
    }
}

/// Why a session that ran when AI Juggler quit ended, beside its "Ended
/// with AI Juggler" (rc30: the chip read alone, its reason nowhere).
pub const ENDED_WITH_THE_QUIT: &str = "AI Juggler quit while it ran";

/// Ends the sessions recorded live (running, starting, waiting or stuck)
/// whose processes didn't survive the restart: stopped after a quit;
/// after a crash, failed with the reason. Returns the crash's.
fn reconcile_after_restart(
    storage: &Storage,
    supervisor: &juggler_supervisor::Supervisor,
    crashed: bool,
) -> Vec<SessionId> {
    use juggler_core::model::SessionStatus;
    let adopted = supervisor.alive_adopted_sessions();
    let mut ended = Vec::new();
    for record in storage.sessions().list(None).unwrap_or_default() {
        let live = matches!(
            record.status,
            SessionStatus::Starting
                | SessionStatus::Running
                | SessionStatus::WaitingUser
                | SessionStatus::Stuck
        );
        if !live || adopted.contains(&record.id) {
            continue;
        }
        let mut reconciled = record;
        reconciled.last_activity = Some(juggler_core::model::Timestamp::now());
        // AJ-E2310: a driven session comes back (or says its turn was cut
        // off) once the app is up: `features::runtime::pickup`.
        if crate::features::runtime::pickup::is_marked(storage, &reconciled.id) {
            reconciled.status = SessionStatus::Starting;
            // Room again holds while it comes back: open, it still waits.
            reconciled.attention = reconciled
                .attention
                .take()
                .filter(|reason| reason.rule == crate::features::sessions::limits::ROOM_RULE);
            let _ = storage.sessions().update(&reconciled);
            continue;
        }
        if crashed {
            reconciled.status = SessionStatus::Failed;
            reconciled.attention = Some(juggler_core::model::AttentionReason {
                rule: crate::features::app::crash::QUIT_UNEXPECTEDLY_RULE.to_owned(),
                inputs: vec!["AI Juggler quit unexpectedly while it ran".to_owned()],
                since_ms: juggler_core::model::Timestamp::now().millis(),
            });
            ended.push(reconciled.id.clone());
        } else {
            reconciled.status = SessionStatus::Stopped;
            reconciled.attention = None;
            // The rc29 walk: it said a bare "Ended"; it ended with the quit,
            // and says so beside it (rc30: the chip read alone).
            // AJ-E3704 G7: through the one helper. At start no status is
            // cached yet, so it keeps no count of files left (never 0).
            let _ = crate::features::sessions::ended::record(
                storage,
                &reconciled.id,
                juggler_core::model::Ending::WithApp,
                Some(ENDED_WITH_THE_QUIT),
            );
        }
        let _ = storage.sessions().update(&reconciled);
    }
    ended
}
/// An open nobody watches (tests, and every open but the app's first).
struct NoWatch;
impl juggler_core::storage::OpenWatch for NoWatch {}

impl AppState {
    /// An app setting's value; `None` when unset or the store can't be
    /// read.
    #[must_use]
    pub fn app_setting(&self, key: &str) -> Option<String> {
        self.storage
            .lock()
            .ok()
            .and_then(|storage| storage.app_settings().get(key).ok().flatten())
    }

    /// Stores an app setting's value.
    ///
    /// # Errors
    ///
    /// Storage errors.
    pub fn set_app_setting(&self, key: &str, value: &str) -> crate::error::AppResult<()> {
        self.storage
            .lock()
            .map_err(|_| crate::error::AppError::StatePoisoned)?
            .app_settings()
            .set(key, value)?;
        Ok(())
    }

    /// Marks `session` as stopped by a switch: its exit, when it comes,
    /// ends it "stopped by the switch" (`sessions::lifecycle::forward`).
    pub fn mark_switch_stop(&self, session: &SessionId) {
        if let Ok(mut stops) = self.switch_stops.lock() {
            stops.insert(session.clone());
        }
    }

    /// Forgets a switch's stop that didn't happen (the switch failed
    /// before the session ended).
    pub fn forget_switch_stop(&self, session: &SessionId) {
        if let Ok(mut stops) = self.switch_stops.lock() {
            stops.remove(session);
        }
    }

    /// Whether a switch stopped `session`, taken once (at its exit).
    pub fn take_switch_stop(&self, session: &SessionId) -> bool {
        self.switch_stops
            .lock()
            .is_ok_and(|mut stops| stops.remove(session))
    }

    /// Marks `session` as stopped because its start without a terminal
    /// failed: its exit, when it comes, ends it with that
    /// (`sessions::lifecycle::forward`).
    pub fn mark_failed_start(&self, session: &SessionId) {
        if let Ok(mut stops) = self.failed_starts.lock() {
            stops.insert(session.clone());
        }
    }

    /// Whether `session` was stopped as its start failed, taken once (at
    /// its exit).
    pub fn take_failed_start(&self, session: &SessionId) -> bool {
        self.failed_starts
            .lock()
            .is_ok_and(|mut stops| stops.remove(session))
    }

    /// Builds the state rooted at `data_dir` with the built-in adapters.
    ///
    /// # Errors
    ///
    /// Returns [`crate::error::AppError`] when storage or the supervision
    /// journal cannot be opened.
    pub fn init(data_dir: PathBuf) -> Result<Self, crate::error::AppError> {
        Self::init_watched(data_dir, &mut NoWatch)
    }

    /// [`Self::init`], telling `watch` each long step of opening the data
    /// (the first open after an update: the startup window).
    ///
    /// # Errors
    ///
    /// As [`Self::init`].
    pub fn init_watched(
        data_dir: PathBuf,
        watch: &mut dyn juggler_core::storage::OpenWatch,
    ) -> Result<Self, crate::error::AppError> {
        let registry = default_registry_with_overlays(data_dir.join(OVERLAYS_DIR));
        Self::assemble(data_dir, registry, watch)
    }

    /// Builds the state with an explicit adapter registry (tests inject
    /// stub-backed adapters here).
    ///
    /// # Errors
    ///
    /// Returns [`crate::error::AppError`] when storage or the supervision
    /// journal cannot be opened.
    pub fn init_with_registry(
        data_dir: PathBuf,
        registry: AdapterRegistry,
    ) -> Result<Self, crate::error::AppError> {
        Self::assemble(data_dir, registry, &mut NoWatch)
    }

    #[allow(clippy::too_many_lines)] // one assembly of the app's state, field by field
    fn assemble(
        data_dir: PathBuf,
        registry: AdapterRegistry,
        watch: &mut dyn juggler_core::storage::OpenWatch,
    ) -> Result<Self, crate::error::AppError> {
        std::fs::create_dir_all(&data_dir)
            .map_err(|error| crate::error::AppError::io("create app data dir", &error))?;
        let fresh = !data_dir.join("juggler.sqlite").exists();
        let storage = Storage::open_watched(&data_dir.join("juggler.sqlite"), watch)?;
        crate::updates::note_install(&storage, fresh);
        // D-103.10: once, after the upgrade and before anything reads
        // usage, limit hits an earlier version credited to the wrong
        // Account go back to the one each happened on.
        let _ = crate::features::quota::past_hits::once_at_start(&storage, &data_dir, &registry);
        // 0.5.5 J26: then, once, a hit two folders hold (a transcript seen
        // in both) is kept only where it was spent, or on no one.
        let _ = crate::features::quota::copied_hits::once_at_start(&storage, &data_dir, &registry);
        // An Account that never had launch settings starts with "Main".
        if let Err(error) = crate::features::profile::ensure_defaults(&storage) {
            tracing::warn!("default launch settings weren't made: {error}");
        }
        // AJ-E501: the persistent spawn ledger — its OWN connection to
        // the same WAL store (spawn threads + reconciler ticks write
        // without the app's storage mutex), attached to the supervisor
        // (intent-before-spawn, helper upserts, exit patches).
        let ledger = std::sync::Arc::new(juggler_supervisor::tree::CoreLedgerStore::new(
            juggler_core::storage::ProcessLedgerRepo::open(&data_dir.join("juggler.sqlite"))?,
        ));
        // Retention (Req.5): exited rows older than 7 days at startup;
        // running rows are never pruned. The recurring job rides the
        // E504 reconciler tick.
        let cutoff = juggler_core::model::Timestamp::now().millis() - 7 * 24 * 3_600_000;
        let _ = ledger.prune(cutoff);
        // AJ-E509: the append-only cleanup audit — its OWN WAL
        // connection (the intent write must not queue behind the
        // storage mutex: ≤5 ms p95 in front of the ladder); 7-day
        // retention mirrors the ledger's.
        let audit = std::sync::Arc::new(juggler_core::storage::CleanupAuditRepo::open(
            &data_dir.join("juggler.sqlite"),
        )?);
        let _ = audit.prune(cutoff);
        // AJ-E508: per-Account tier opt-ins — own connection, seeded
        // from the E410 prototype flag by the v15 migration.
        let cleanup_settings = std::sync::Arc::new(
            juggler_core::storage::CleanupSettingsRepo::open(&data_dir.join("juggler.sqlite"))?,
        );
        let supervisor =
            Supervisor::with_journal(&data_dir.join("supervision"))?.with_ledger(ledger.clone());
        // Orphan grace (AJ-E504 Req.3): the user-tunable default, from
        // settings; per-Provider overrides land with the Cleanup
        // Centre's settings surface (AJ-E506). 30 s when unset — the
        // false-alert budget, never lowered for demos.
        if let Some(secs) = storage
            .app_settings()
            .get("orphan_grace_secs")
            .ok()
            .flatten()
            .and_then(|value| value.parse::<u64>().ok())
        {
            supervisor.set_orphan_grace("", secs);
        }
        // SK-10: the reconciler checks this Mac's left-behind rows from
        // earlier runs too (their sessions have no spawn context now).
        supervisor.set_machine(juggler_app_machine_id(&storage));
        // AJ-E510: the startup recovery pass (pass2 §11.2) — BEFORE
        // reconciliation, so verified survivors get handles (stoppable
        // through the E507 path, F-3 closed) and the marker set drives
        // everything downstream.
        let report = run_startup_recovery(&ledger, &supervisor, &storage, &audit);
        let launch_facts = LaunchFacts {
            migrated: storage.migrated_on_open(),
            recovered: !(report.adopted.is_empty()
                && report.left_behind.is_empty()
                && report.unverifiable.is_empty()),
        };
        // Crash/restart reconciliation: sessions recorded live whose
        // processes did not survive the restart are ended — never a
        // permanently fake "live" dot (survivors stay running). AJ-E1509:
        // after a quit they're stopped; after a crash (the run marker
        // never said "clean") they're ended with that reason, and resumed
        // once the app is up where restarting is on.
        let crashed = crate::features::app::crash::begin_run(&data_dir);
        let ended_by_crash = reconcile_after_restart(&storage, &supervisor, crashed);
        // AJ-E508 Req.5 (per AJ-E510): after a crash, any recovery
        // finding suspends Tiers 1-2 for 24 h until the user re-confirms
        // in the Cleanup Centre — identity data is least trustworthy right
        // after a crash, so the suspension is mandatory, not a nicety.
        // rc30: only after a crash (the run marker never said "clean"):
        // sessions that outlive a Quit anyway are picked up as asked, and
        // the banner said "AI Juggler closed unexpectedly" after one.
        if crashed
            && (!report.adopted.is_empty()
                || !report.left_behind.is_empty()
                || !report.unverifiable.is_empty())
        {
            let suspended_until = now_epoch_ms() + 24 * 3_600_000;
            let _ = storage
                .app_settings()
                .set("cleanup_suspended_until", &suspended_until.to_string());
        }
        // AJ-E1505: Settings › Sessions' "Stuck after", over the file.
        let heuristics = HeuristicEngine::new(crate::settings_policy::with_stored_stuck_after(
            load_thresholds(&data_dir),
            &storage,
        ));
        let cache = crate::features::cache::Manager::from_settings(data_dir.clone(), &storage);
        Ok(Self {
            launches: crate::features::launch::in_flight::InFlight::default(),
            audit,
            cleanup_settings,
            tier2_pending: Mutex::new(std::collections::HashMap::new()),
            supervisor,
            ledger,
            registry,
            storage: crate::held::Held::new(storage),
            resources: Mutex::new(LiveStatsCollector::new()),
            machine: Mutex::new(crate::machine_health::MachineWatch::default()),
            model_offsets: Mutex::new(std::collections::HashMap::new()),
            shipped: Mutex::new(crate::features::feed::shipped::Memory::default()),
            subagents: crate::features::subagents::Readers::default(),
            pool_activity: crate::features::pools::cards::Activity::default(),
            agent_bridge: crate::features::agent_bridge::Bridge::default(),
            runtime: crate::features::runtime::Runtimes::default(),
            messages: crate::features::messages::Messages::default(),
            notes: crate::features::reports::note_turns::NoteTurns::default(),
            processes: crate::features::processes::Processes::default(),
            floor: crate::features::floor::Floor::default(),
            tasks: crate::features::tasks::Tasks::default(),
            limits: crate::features::sessions::limits::LimitWatch::default(),
            driven_readings: crate::features::quota::driven::DrivenReadings::default(),
            heuristics,
            provider_stuck_secs: load_provider_thresholds(&data_dir),
            updates: crate::updates::UpdateManager::default(),
            cloud_uploading: Mutex::new(()),
            indexing: Mutex::new(()),
            account_directory: Mutex::new(None),
            export_reads: Mutex::new(Vec::new()),
            terminal_taps: Mutex::new(std::collections::HashSet::new()),
            sign_ins: crate::features::sign_ins::SignIns::default(),
            kill_cancels: Mutex::new(std::collections::HashMap::new()),
            fleet: Mutex::new(None),
            link: crate::link::LinkManager::default(),
            figurehead: crate::figurehead::FigureheadManager::default(),
            provider_versions: Mutex::new(std::collections::HashMap::new()),
            tool_programs: crate::features::tools::ToolPrograms::default(),
            switching: Mutex::default(),
            switch_stops: Mutex::default(),
            failed_starts: Mutex::default(),
            usage_reading: std::sync::Arc::default(),
            usage_kept: Mutex::default(),
            conversations: crate::features::conversations::ConversationIndex::default(),
            transcripts: crate::transcript_readers::Readers::default(),
            outside_search: crate::features::outside_search::OutsideSearch::default(),
            project_icons: std::sync::Mutex::default(),
            app_icons: crate::features::app_icons::IconCache::of(&cache),
            cache,
            relations: crate::features::relations::Relations::default(),
            places: crate::features::places::Places::default(),
            restarts: std::sync::Mutex::default(),
            awake: std::sync::Mutex::default(),
            ended_by_crash: std::sync::Mutex::new(ended_by_crash),
            watchdog: std::sync::Mutex::default(),
            notifier: crate::features::notifications::Notifier::default(),
            runway_left: crate::features::alerts::runway::Published::default(),
            memory_writers: crate::features::ai::memory::MemoryWriters::taken_at_start(),
            world: crate::features::ai::world::WorldModel::new(),
            watches: crate::features::watches::Watches::default(),
            digests: crate::features::digest::Digests::default(),
            schedules: crate::features::schedule::Scheduler::default(),
            service_keys: crate::features::service_accounts::ServiceKeys::default(),
            folder_accounts: crate::features::subscriptions::LastRead::default(),
            preview: Mutex::new(None),
            launch_facts,
            data_dir,
        })
    }

    /// Directory holding managed harness account state.
    #[must_use]
    pub fn accounts_dir(&self) -> PathBuf {
        self.data_dir.join("accounts")
    }

    /// ADR-0018: AI Juggler's own files for in-place accounts (launch
    /// settings, status line capture) — never the user's folder.
    #[must_use]
    pub fn overlays_dir(&self) -> PathBuf {
        self.data_dir.join(OVERLAYS_DIR)
    }

    /// Registers a kill-ladder attempt's cancel flag (AJ-E507): the
    /// UI generates the attempt id, `kill_execute` polls the flag
    /// through the grace window, `kill_cancel` flips it.
    pub fn register_kill_cancel(
        &self,
        attempt: &str,
    ) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
        let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        if let Ok(mut cancels) = self.kill_cancels.lock() {
            cancels.insert(attempt.to_string(), std::sync::Arc::clone(&flag));
        }
        flag
    }

    /// Flips a registered attempt's cancel flag (idempotent; unknown
    /// attempts are no-ops — the ladder already finished).
    pub fn flip_kill_cancel(&self, attempt: &str) {
        if let Ok(cancels) = self.kill_cancels.lock()
            && let Some(flag) = cancels.get(attempt)
        {
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// Drops a finished attempt's flag (the registry stays the size
    /// of the live ladders, never a leak).
    pub fn unregister_kill_cancel(&self, attempt: &str) {
        if let Ok(mut cancels) = self.kill_cancels.lock() {
            cancels.remove(attempt);
        }
    }
}

/// What happened while this launch opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LaunchFacts {
    /// Opening the database ran a migration.
    pub migrated: bool,
    /// The startup recovery pass found Instances or helpers that outlived
    /// the previous run (it didn't shut down cleanly).
    pub recovered: bool,
}

/// Where in-place accounts' overlays live, under the data dir.
pub const OVERLAYS_DIR: &str = "overlays";

/// The built-in adapter set (community manifests arrive post-v1).
#[must_use]
pub fn default_registry() -> AdapterRegistry {
    registry_with(juggler_adapters::ClaudeCodeAdapter::new())
}

/// The built-in adapters, with in-place accounts' launch overlays under
/// `overlays_root` (ADR-0018).
#[must_use]
pub fn default_registry_with_overlays(overlays_root: PathBuf) -> AdapterRegistry {
    registry_with(juggler_adapters::ClaudeCodeAdapter::new().with_overlays_root(overlays_root))
}

fn registry_with(claude: juggler_adapters::ClaudeCodeAdapter) -> AdapterRegistry {
    let mut registry = AdapterRegistry::new();
    let claude = std::sync::Arc::new(claude);
    registry.register(claude.clone());
    // AJ-E204: the same adapter, coerced to the optional handover
    // sub-trait (transplant mechanics live behind it).
    registry.register_handover(claude);
    // AJ-E1301: Codex, the second Provider; AJ-E1304: its transplant
    // and prime support (every Codex pair stays unvalidated, beta).
    let codex = std::sync::Arc::new(juggler_adapters::CodexAdapter::new());
    registry.register(codex.clone());
    registry.register_handover(codex);
    // AJ-E1602: OpenCode (1.x and 2.x). No handover support yet: no
    // transplant; a switch to it can only start it with a briefing.
    registry.register(std::sync::Arc::new(juggler_adapters::OpenCodeAdapter::new()));
    // AJ-E1603: Kimi Code (2.x). No handover support, and it takes no
    // first message, so nothing is switched to or from it.
    registry.register(std::sync::Arc::new(juggler_adapters::KimiCodeAdapter::new()));
    // AJ-E1604: Grok Build. No handover support (no transplant); it takes
    // a first message, so a switch to it starts it with a briefing.
    registry.register(std::sync::Arc::new(
        juggler_adapters::GrokBuildAdapter::new(),
    ));
    // AJ-E1605: ZCode, through the engine inside its app. No handover
    // support, and its terminal takes no first message, so nothing is
    // switched to it; a ZCode session's chat goes into a saved handover
    // (its adapter reads it from its store), and switching from it waits
    // for the live check (AJ-E1612).
    registry.register(std::sync::Arc::new(juggler_adapters::ZCodeAdapter::new()));
    // AJ-E1608: Meta's Muse Code, driven over `muse serve`. No handover
    // support yet, so nothing is switched to or from it.
    registry.register(std::sync::Arc::new(juggler_adapters::MuseAdapter::new()));
    // AJ-E1607: Nous Research's Hermes Agent, one HERMES_HOME per account,
    // kept away from Codex's and Claude's homes. No handover support yet,
    // so nothing is switched to or from it.
    registry.register(std::sync::Arc::new(juggler_adapters::HermesAdapter::new()));
    registry
}

/// The AJ-E510 startup recovery pass (pass2 §11.2): identity-verify the
/// durable ledger's live rows, re-adopt verified survivors (handles with
/// a working verified stop, F-3 closed), mark helpers of roots that died
/// while Juggler was down `Orphaned` with their original attribution,
/// and — when anything was found — persist the ONE-time summary and
/// audit it as `actor=system:recovery`. Identity failures become
/// `Unverifiable` (listed, never killed).
fn run_startup_recovery(
    ledger: &std::sync::Arc<juggler_supervisor::tree::CoreLedgerStore>,
    supervisor: &juggler_supervisor::Supervisor,
    storage: &Storage,
    audit: &std::sync::Arc<juggler_core::storage::CleanupAuditRepo>,
) -> juggler_supervisor::supervisor::RecoveryReport {
    let machine = juggler_app_machine_id(storage);
    // Candidate SESSIONS come from the live-row scan, but the pass
    // reads each session's FULL rows — a root that died while Juggler
    // was down is already `exited` (detached watcher threads patch the
    // durable ledger), and its still-running helpers need that root
    // context to be classified as left-behind.
    let rows_by_session = {
        use juggler_supervisor::tree::LedgerStore as _;
        let mut sessions: Vec<juggler_core::model::SessionId> = Vec::new();
        if let Ok(candidates) = ledger.candidates(&machine) {
            for row in candidates {
                let session = juggler_core::model::SessionId::new(row.session_id.clone());
                if !sessions.contains(&session) {
                    sessions.push(session);
                }
            }
        }
        sessions
            .into_iter()
            .filter_map(|session| {
                ledger
                    .session_rows(&session)
                    .ok()
                    .map(|rows| (session, rows))
            })
            .collect::<Vec<_>>()
    };
    // A driven session's process can't be picked up: its connection to
    // AI Juggler ended with the last run. One that outlived the quit is
    // stopped here, and its session comes back by its own start
    // (`features::runtime::pickup`), or ends with words.
    let driven = crate::features::runtime::pickup::marks(storage);
    let report = supervisor.recover(&rows_by_session, &|session| {
        driven.contains_key(session.as_str())
    });
    if !report.adopted.is_empty()
        || !report.left_behind.is_empty()
        || !report.unverifiable.is_empty()
    {
        // Req.3: ONE summary, exact template, shown once, audited as
        // actor=system:recovery.
        // AJ-E1535: plain words ("picked up again", never "re-adopted").
        let count =
            |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        let summary = format!(
            "{} picked up again, {} left behind, {} could not be checked and {} left alone.",
            count(report.adopted.len(), "session", "sessions"),
            count(report.left_behind.len(), "helper", "helpers"),
            count(report.unverifiable.len(), "process", "processes"),
            if report.unverifiable.len() == 1 {
                "was"
            } else {
                "were"
            }
        );
        let _ = storage.app_settings().set("recovery_summary", &summary);
        let _ = storage.app_settings().set("recovery_summary_consumed", "0");
        let _ = audit.intent(&juggler_core::storage::CleanupAuditRecord {
            id: 0,
            at_ms: juggler_core::model::Timestamp::now().millis(),
            actor: "system:recovery".into(),
            pid: 0,
            pgid: None,
            exe_path: "(recovery)".into(),
            cmdline_hash: "(recovery)".into(),
            cmdline_trunc: summary.clone(),
            session_id: "(restart)".into(),
            provider: "system".into(),
            account_id: None,
            project_id: None,
            machine_id: machine.as_str().to_string(),
            identity: "startup recovery pass (AJ-E510 §11.2)".into(),
            scope: "summary".into(),
            outcome: summary,
            ports_before: None,
            ports_after: None,
        });
    }
    report
}

/// The local `MachineId` (generated + persisted on first read).
fn juggler_app_machine_id(storage: &Storage) -> juggler_core::model::MachineId {
    use juggler_core::model::MachineId;
    if let Ok(Some(existing)) = storage.app_settings().get("local_machine_id")
        && !existing.is_empty()
    {
        return MachineId::new(existing);
    }
    let generated = format!(
        "machine-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default()
    );
    let _ = storage.app_settings().set("local_machine_id", &generated);
    MachineId::new(generated)
}

/// Current epoch milliseconds (the suspension stamp).
fn now_epoch_ms() -> i64 {
    juggler_core::model::Timestamp::now().millis()
}

/// Resolves the per-platform app data directory (spec §11 layout): one
/// per edition (D-23), so AI Juggler Nightly and AI Juggler Dev never
/// open AI Juggler's data.
///
/// # Errors
///
/// Returns a message string when no OS data directory can be determined.
pub fn resolve_data_dir() -> Result<PathBuf, String> {
    dirs::data_dir()
        .map(|base| base.join(crate::edition::current().data_dir_name()))
        .ok_or_else(|| "no OS data directory available".to_string())
}

/// Loads the user-tunable heuristic thresholds from `heuristics.json`;
/// missing/corrupt files fall back to the SPEC §5.1 defaults (never a
/// crash — the Settings screen lands with its own task and writes here).
fn load_thresholds(data_dir: &Path) -> HeuristicThresholds {
    std::fs::read_to_string(data_dir.join("heuristics.json"))
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

/// AJ-E1004 Req.1: `heuristics.json`'s optional per-Provider overrides,
/// `{"providers": {"codex": {"stuck_no_output_secs": 900}}}`. A missing
/// or malformed map is empty: every Provider uses the global threshold.
fn load_provider_thresholds(data_dir: &Path) -> std::collections::BTreeMap<String, u64> {
    #[derive(serde::Deserialize)]
    struct Override {
        stuck_no_output_secs: u64,
    }
    #[derive(serde::Deserialize)]
    struct File {
        #[serde(default)]
        providers: std::collections::BTreeMap<String, Override>,
    }
    std::fs::read_to_string(data_dir.join("heuristics.json"))
        .ok()
        .and_then(|raw| serde_json::from_str::<File>(&raw).ok())
        .map(|file| {
            file.providers
                .into_iter()
                .map(|(harness, row)| (harness, row.stuck_no_output_secs))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::{load_provider_thresholds, load_thresholds};

    #[test]
    fn provider_thresholds_ride_alongside_the_global_ones() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load_provider_thresholds(dir.path()).is_empty());
        std::fs::write(
            dir.path().join("heuristics.json"),
            r#"{"stuck_no_output_secs":300,"stuck_cpu_max_pct":5.0,"stuck_transcript_stale_secs":300,"waiting_prompt_secs":120,"providers":{"codex":{"stuck_no_output_secs":900}}}"#,
        )
        .unwrap();
        assert_eq!(load_provider_thresholds(dir.path())["codex"], 900);
        assert_eq!(load_thresholds(dir.path()).stuck_no_output_secs, 300);
    }
}
