//! AJ-E1010 integration — the update policy against a fake feed: no
//! request in a build without the signing key or with the check turned
//! off; a check only reports (version + notes); a signature failure
//! never installs and leaves the running version untouched, with Try
//! again; every failure is said in plain words; a backup is written
//! before any install; progress is reported at least every 5 %; install
//! waits while a switch is in flight; "Restart to update" waits while a
//! session is live, a switch is in flight or a bring-in is under way.
//! AJ-E1026, on a fake clock: a running app hears of a new version at the
//! next turn and after a wake, never with checks piling up, never with
//! the setting off, never loudly on a failure.
//! The real updater plugin against local fixtures is `updates_plugin.rs`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use juggler_adapter::AdapterRegistry;
use juggler_app::state::AppState;
use juggler_app::updates::{
    self, AnnouncedInfo, FailureKind, FeedError, UpdateFeed, UpdateManager,
};

#[derive(Default)]
struct FakeFeed {
    checks: AtomicUsize,
    downloads: AtomicUsize,
    installs: AtomicUsize,
    bad_signature: bool,
}

impl UpdateFeed for FakeFeed {
    fn check(&self) -> Result<Option<AnnouncedInfo>, FeedError> {
        self.checks.fetch_add(1, Ordering::SeqCst);
        Ok(Some(AnnouncedInfo {
            version: "0.2.0".into(),
            notes: "Morning triage and History.\n\n## New\n- **History**: find any past session."
                .into(),
            date_ms: Some(1_800_000_000_000),
            severity: "normal".into(),
        }))
    }
    fn download(&self, progress: &mut dyn FnMut(u64, Option<u64>)) -> Result<Vec<u8>, FeedError> {
        self.downloads.fetch_add(1, Ordering::SeqCst);
        for _ in 0..1000 {
            progress(1_000, Some(1_000_000));
        }
        if self.bad_signature {
            Err(FeedError::new(
                FailureKind::Signature,
                "the signature verification failed: Invalid signature",
            ))
        } else {
            Ok(vec![0u8; 16])
        }
    }
    fn install(&self, _bytes: &[u8]) -> Result<(), FeedError> {
        self.installs.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

/// A switch staged just now (in flight until it is confirmed).
fn stage_switch(state: &Arc<AppState>) {
    use juggler_core::model::{
        AccountId, EdgeActor, EdgeState, Epoch, EpochId, HarnessId, SwitchEdge, SwitchEdgeId,
        SwitchMechanism, Timestamp,
    };
    let storage = state.storage.lock().unwrap();
    let project = storage
        .projects()
        .touch(Path::new("/w/p"), None)
        .unwrap()
        .id;
    let work_item = storage.switch_graph().create_work(&project, "w").unwrap();
    storage
        .switch_graph()
        .insert_epoch(&Epoch {
            id: EpochId::new("e1"),
            work: work_item.id.clone(),
            session_ref: None,
            native_id: None,
            account: AccountId::new("a"),
            provider: HarnessId::new("claude-code"),
            resumed_from_epoch: None,
            machine: None,
        })
        .unwrap();
    storage
        .switch_graph()
        .append_edge(&SwitchEdge {
            id: SwitchEdgeId::new("x1"),
            work: work_item.id,
            from_epoch: EpochId::new("e1"),
            to_epoch: None,
            from_account: AccountId::new("a"),
            to_account: AccountId::new("b"),
            from_provider: HarnessId::new("claude-code"),
            to_provider: HarnessId::new("claude-code"),
            mechanism: SwitchMechanism::Transplant,
            pack_id: None,
            fidelity_shown: None,
            manifest_sha256: None,
            state: EdgeState::Staged,
            actor: EdgeActor::User,
            parent_edge_a: None,
            parent_edge_b: None,
            created_at: Timestamp::now(),
            to_machine: None,
        })
        .unwrap();
}

fn app_state(dir: &Path, configured: bool) -> Arc<AppState> {
    let mut state =
        AppState::init_with_registry(dir.to_path_buf(), AdapterRegistry::new()).unwrap();
    state.updates = UpdateManager::for_test(configured);
    Arc::new(state)
}

#[test]
fn no_signing_key_or_check_off_means_no_request_at_all() {
    let work = tempfile::tempdir().unwrap();
    let feed = FakeFeed::default();
    let dev = app_state(&work.path().join("dev"), false);
    assert!(!updates::launch_check(&dev, &feed));
    assert!(updates::update_check_impl(&dev, &feed).is_err());
    assert_eq!(
        feed.checks.load(Ordering::SeqCst),
        0,
        "a development build never asks"
    );
    assert!(!updates::update_status_impl(&dev).configured);

    let release = app_state(&work.path().join("release"), true);
    assert!(
        updates::update_status_impl(&release).check_on_launch,
        "on by default"
    );
    updates::update_set_check_on_launch_impl(&release, false).unwrap();
    assert!(!updates::launch_check(&release, &feed));
    assert_eq!(
        feed.checks.load(Ordering::SeqCst),
        0,
        "turned off means no request"
    );
    updates::update_set_check_on_launch_impl(&release, true).unwrap();
    assert!(updates::launch_check(&release, &feed));
    assert_eq!(feed.checks.load(Ordering::SeqCst), 1);
    let status = updates::update_status_impl(&release);
    assert_eq!(status.state, "available");
    assert_eq!(status.channel, "beta");
    let available = status.available.unwrap();
    assert_eq!(available.version, "0.2.0");
    assert!(
        available.notes.contains("History"),
        "the changes are shown before installing"
    );
    assert_eq!(
        feed.installs.load(Ordering::SeqCst),
        0,
        "a check never installs"
    );
}

#[test]
fn a_bad_signature_never_installs_and_retry_works() {
    let work = tempfile::tempdir().unwrap();
    let state = app_state(work.path(), true);
    let bad = FakeFeed {
        bad_signature: true,
        ..FakeFeed::default()
    };
    assert!(
        updates::update_install_impl(&state, &bad, &mut |_| {}).is_err(),
        "nothing to install before a check"
    );
    updates::update_check_impl(&state, &bad).unwrap();
    let mut seen = Vec::new();
    let status =
        updates::update_install_impl(&state, &bad, &mut |status| seen.push(status.clone()))
            .unwrap();
    assert_eq!(status.state, "failed");
    let error = status.error.unwrap();
    // Plain words first; the technical reason is kept for Details.
    assert!(
        error.contains("didn't pass the signature check")
            && error.contains("wasn't installed")
            && error.contains("untouched"),
        "{error}"
    );
    assert!(!error.contains("Invalid signature"), "{error}");
    assert_eq!(status.error_kind.as_deref(), Some("signature"));
    assert!(
        status
            .error_detail
            .as_deref()
            .is_some_and(|d| d.contains("Invalid signature"))
    );
    assert_eq!(status.restart_wait, None, "nothing installed: no restart");
    assert_eq!(
        bad.installs.load(Ordering::SeqCst),
        0,
        "a package that fails its signature is never installed"
    );
    // A backup came first, and is still there.
    let backup = status.backup_path.expect("backup before install");
    assert!(Path::new(&backup).exists(), "{backup}");
    assert!(seen.first().is_some_and(|s| s.state == "backing_up"));
    // Progress at least every 5 %, only forward.
    let progress: Vec<u8> = seen.iter().filter_map(|s| s.progress).collect();
    assert!(
        progress
            .windows(2)
            .all(|pair| pair[1] > pair[0] && pair[1] - pair[0] <= 5),
        "{progress:?}"
    );
    assert_eq!(progress.last(), Some(&100));
    // Retry with a good package installs; still no restart.
    let good = FakeFeed::default();
    let status = updates::update_install_impl(&state, &good, &mut |_| {}).unwrap();
    assert_eq!(status.state, "installed");
    assert_eq!(status.error, None, "Try again clears the failure");
    assert_eq!(good.installs.load(Ordering::SeqCst), 1);
    assert_eq!(
        updates::restart_blocker(&state).unwrap(),
        None,
        "no Instance live: restart allowed"
    );
}

#[test]
fn install_waits_for_a_switch_in_flight_and_restart_for_live_instances() {
    use juggler_core::model::{
        Account, AccountId, HarnessId, InstanceKind, InstanceRecord, LaunchRecipe, MachineId,
        ProfileId, SessionId, SessionStatus, Timestamp,
    };
    let work = tempfile::tempdir().unwrap();
    let state = app_state(work.path(), true);
    let feed = FakeFeed::default();
    updates::update_check_impl(&state, &feed).unwrap();
    assert!(
        updates::restart_blocker(&state)
            .unwrap()
            .unwrap()
            .contains("nothing has been installed")
    );
    stage_switch(&state);
    let refused = updates::update_install_impl(&state, &feed, &mut |_| {})
        .unwrap_err()
        .to_string();
    assert!(refused.contains("switch is in progress"), "{refused}");
    assert_eq!(feed.downloads.load(Ordering::SeqCst), 0);
    state
        .storage
        .lock()
        .unwrap()
        .raw_conn()
        .execute("UPDATE switch_edges SET state = 'confirmed'", [])
        .unwrap();
    assert_eq!(
        updates::update_install_impl(&state, &feed, &mut |_| {})
            .unwrap()
            .state,
        "installed"
    );

    // A live Instance holds the restart back, with the reason.
    let storage = state.storage.lock().unwrap();
    storage
        .accounts()
        .insert(&Account {
            id: AccountId::new("acc"),
            harness: HarnessId::new("claude-code"),
            label: "W".into(),
            plan: None,
            state_dir: work.path().join("s"),
            cleanup_opt_in: false,
            renewal_date: None,
            preview_opt_in: false,
            import_source_path: None,
            import_origin: None,
            imported_at: None,
            in_place: false,
        })
        .unwrap();
    storage
        .profiles()
        .insert(&LaunchRecipe {
            id: ProfileId::new("r"),
            name: "Main".into(),
            account: AccountId::new("acc"),
            settings_overlay: Default::default(),
            default_cwd: None,
        })
        .unwrap();
    storage
        .sessions()
        .insert(&InstanceRecord {
            id: SessionId::new("live"),
            conversation: None,
            profile: ProfileId::new("r"),
            machine: MachineId::new("this-mac"),
            kind: InstanceKind::Terminal,
            project: None,
            cwd: work.path().to_path_buf(),
            status: SessionStatus::Running,
            started_at: Timestamp::now(),
            last_activity: None,
            usage: Default::default(),
            attention: None,
            running: None,
            transcript_ref: None,
            window: None,
        })
        .unwrap();
    drop(storage);
    let reason = updates::restart_blocker(&state).unwrap().unwrap();
    assert!(reason.contains("1 session is still running"), "{reason}");
    assert_eq!(
        updates::update_status_impl(&state).restart_wait.as_deref(),
        Some(reason.as_str()),
        "the status carries why the restart waits"
    );
}

/// D-20 / D-23: one feed per channel. AI Juggler follows beta until the
/// first stable release and chooses between stable and beta (nightly is
/// the separate AI Juggler Nightly app); the choice persists; anything
/// else is refused; switching forgets what the previous feed announced
/// (nothing downloads until the next check and Install).
#[test]
fn the_channel_is_a_persisted_choice_with_its_own_feed() {
    use juggler_app::updates::Channel;
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path(), true);
    let status = updates::update_status_impl(&state);
    assert_eq!(status.channel, "beta");
    assert_eq!(status.edition, "main");
    assert_eq!(status.app_name, "AI Juggler");
    assert_eq!(status.channels, ["stable", "beta"]);

    for (channel, feed) in [
        (Channel::Stable, "/stable-channel/latest.json"),
        (Channel::Beta, "/beta-channel/latest.json"),
        (Channel::Nightly, "/nightly-channel/latest.json"),
    ] {
        assert!(channel.endpoint().ends_with(feed), "{}", channel.endpoint());
        assert_eq!(Channel::parse(channel.as_str()), Some(channel));
    }
    assert_eq!(Channel::parse("canary"), None);

    // A check on beta finds 0.2.0 …
    let feed = FakeFeed::default();
    let found = updates::update_check_impl(&state, &feed).unwrap();
    assert_eq!(found.state, "available");
    // … switching to stable forgets it, and the choice persists.
    let switched = updates::update_set_channel_impl(&state, "stable").unwrap();
    assert_eq!(switched.channel, "stable");
    assert_eq!(switched.state, "idle");
    assert!(switched.available.is_none());
    assert_eq!(updates::current_channel(), Channel::Stable);
    drop(state);
    let reopened = app_state(dir.path(), true);
    assert_eq!(updates::update_status_impl(&reopened).channel, "stable");

    let refused = updates::update_set_channel_impl(&reopened, "canary").unwrap_err();
    assert!(
        refused.to_string().contains("choose stable or beta"),
        "{refused}"
    );
    let nightly = updates::update_set_channel_impl(&reopened, "nightly").unwrap_err();
    assert!(
        nightly.to_string().contains("AI Juggler Nightly"),
        "{nightly}"
    );
    assert_eq!(updates::update_status_impl(&reopened).channel, "stable");
}

/// Each failure kind has its own plain words, names the running
/// version as untouched where it is, and keeps the technical reason
/// apart; a failed check says what to do.
#[test]
fn every_failure_is_said_in_plain_words_with_the_reason_kept_apart() {
    struct Failing(FailureKind, bool);
    impl UpdateFeed for Failing {
        fn check(&self) -> Result<Option<AnnouncedInfo>, FeedError> {
            if self.1 {
                return Err(FeedError::new(self.0, "error sending request: tcp connect"));
            }
            FakeFeed::default().check()
        }
        fn download(
            &self,
            _progress: &mut dyn FnMut(u64, Option<u64>),
        ) -> Result<Vec<u8>, FeedError> {
            match self.0 {
                FailureKind::Install | FailureKind::NotRestored => Ok(vec![1]),
                kind => Err(FeedError::new(kind, "technical reason")),
            }
        }
        fn install(&self, _bytes: &[u8]) -> Result<(), FeedError> {
            Err(FeedError::new(self.0, "technical reason"))
        }
    }
    let work = tempfile::tempdir().unwrap();
    let state = app_state(work.path(), true);
    let failed = updates::update_check_impl(&state, &Failing(FailureKind::Network, true)).unwrap();
    assert_eq!(failed.state, "failed");
    assert!(
        failed
            .error
            .as_deref()
            .unwrap()
            .starts_with("Couldn't reach the update server"),
        "{failed:?}"
    );
    assert_eq!(failed.error_kind.as_deref(), Some("network"));
    assert!(failed.available.is_none(), "a failed check offers nothing");

    let current = env!("CARGO_PKG_VERSION");
    for (kind, words) in [
        (FailureKind::Network, "download stopped"),
        (FailureKind::Signature, "signature check"),
        (FailureKind::WrongVersion, "signed for a different version"),
        (FailureKind::Install, "couldn't be put in place"),
        (FailureKind::Feed, "couldn't be read"),
    ] {
        let feed = Failing(kind, false);
        updates::update_check_impl(&state, &feed).unwrap();
        let status = updates::update_install_impl(&state, &feed, &mut |_| {}).unwrap();
        let error = status.error.unwrap();
        assert_eq!(status.state, "failed", "{kind:?}");
        assert!(error.contains(words), "{kind:?}: {error}");
        assert!(
            error.contains(&format!("AI Juggler {current}")),
            "{kind:?} names the running version: {error}"
        );
        assert!(!error.contains("technical reason"), "{kind:?}: {error}");
        assert_eq!(status.error_detail.as_deref(), Some("technical reason"));
        assert_eq!(status.error_kind.as_deref(), Some(kind.as_str()));
    }
}

/// AJ-E1010 Req.4: "Restart to update" is held back while a bring-in is
/// under way — including the short gap between two imports of one
/// first-run bring-in — and offered once it is safe. Nothing restarts
/// by itself.
#[test]
fn restart_waits_for_a_bring_in_and_is_offered_once_safe() {
    let work = tempfile::tempdir().unwrap();
    let state = app_state(work.path(), true);
    let feed = FakeFeed::default();
    updates::update_check_impl(&state, &feed).unwrap();
    assert_eq!(
        updates::update_status_impl(&state).restart_wait,
        None,
        "before an install there is no restart to wait for"
    );
    let guard = state.updates.bring_in();
    let installed = updates::update_install_impl(&state, &feed, &mut |_| {}).unwrap();
    assert_eq!(installed.state, "installed");
    let wait = installed.restart_wait.expect("held back during a bring-in");
    assert!(wait.contains("being brought in"), "{wait}");
    drop(guard);
    let wait = updates::restart_blocker(&state).unwrap();
    assert!(
        wait.is_some_and(|w| w.contains("being brought in")),
        "the next import of the same bring-in follows within seconds"
    );
    // A real import goes through the guard too: an unknown tool fails at
    // once, but the bring-in still counted while it ran.
    let _ = juggler_app::features::account::import::account_import_impl(
        &state,
        "no-such-tool",
        "/nowhere",
        "X",
        None,
        None,
        false,
    );
    assert!(updates::restart_blocker(&state).unwrap().is_some());
    // Seconds after the last import, it is safe: the restart is offered.
    let later = juggler_core::model::Timestamp::now().millis() + 11_000;
    assert_eq!(updates::restart_blocker_at(&state, later).unwrap(), None);

    // A switch in flight holds it back again, until it is confirmed.
    stage_switch(&state);
    let wait = updates::restart_blocker_at(&state, later).unwrap().unwrap();
    assert!(wait.contains("switch is in progress"), "{wait}");
    state
        .storage
        .lock()
        .unwrap()
        .raw_conn()
        .execute("UPDATE switch_edges SET state = 'confirmed'", [])
        .unwrap();
    assert_eq!(updates::restart_blocker_at(&state, later).unwrap(), None);
    assert_eq!(
        updates::update_status_impl(&state).state,
        "installed",
        "nothing restarted by itself"
    );
}

/// A feed that only answers whether the stable feed carries this version.
struct StableKnows(Option<bool>);

impl UpdateFeed for StableKnows {
    fn check(&self) -> Result<Option<AnnouncedInfo>, FeedError> {
        Ok(None)
    }
    fn download(&self, _: &mut dyn FnMut(u64, Option<u64>)) -> Result<Vec<u8>, FeedError> {
        unreachable!()
    }
    fn install(&self, _: &[u8]) -> Result<(), FeedError> {
        unreachable!()
    }
    fn carries_this_version(&self, channel: updates::Channel) -> Result<bool, FeedError> {
        assert_eq!(channel, updates::Channel::Stable);
        self.0
            .ok_or_else(|| FeedError::new(FailureKind::Network, "offline"))
    }
}

/// The docs fact-check: a main install follows the channel it was
/// published to. Downloaded as a stable release, it follows stable;
/// installed from a beta release, beta. An install that existed before
/// keeps beta, an offline first check decides nothing yet, and the
/// user's own choice always wins.
#[test]
fn a_fresh_install_follows_the_channel_it_was_published_to() {
    let channel = |dir: &Path, feed: &StableKnows| {
        let state = app_state(dir, true);
        updates::update_check_impl(&state, feed).unwrap();
        updates::update_status_impl(&state).channel
    };
    let stable = tempfile::tempdir().unwrap();
    assert_eq!(
        channel(stable.path(), &StableKnows(Some(true))),
        "stable",
        "downloaded from Latest"
    );
    assert_eq!(
        channel(stable.path(), &StableKnows(Some(false))),
        "stable",
        "recorded once"
    );

    let beta = tempfile::tempdir().unwrap();
    assert_eq!(
        channel(beta.path(), &StableKnows(Some(false))),
        "beta",
        "a beta release"
    );
    assert_eq!(
        channel(beta.path(), &StableKnows(Some(true))),
        "beta",
        "promoted later: still beta"
    );

    let offline = tempfile::tempdir().unwrap();
    assert_eq!(
        channel(offline.path(), &StableKnows(None)),
        "beta",
        "offline: beta for now"
    );
    assert_eq!(
        channel(offline.path(), &StableKnows(Some(true))),
        "stable",
        "decided at the next check"
    );

    // An install already in use before this rule (its data has no
    // default recorded) keeps beta.
    let existing = tempfile::tempdir().unwrap();
    let older = app_state(existing.path(), true);
    older
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set("update_channel_default", "")
        .unwrap();
    drop(older);
    assert_eq!(channel(existing.path(), &StableKnows(Some(true))), "beta");

    // The user's choice wins over what the feeds say.
    let chosen = tempfile::tempdir().unwrap();
    let state = app_state(chosen.path(), true);
    updates::update_set_channel_impl(&state, "beta").unwrap();
    updates::update_check_impl(&state, &StableKnows(Some(true))).unwrap();
    assert_eq!(updates::update_status_impl(&state).channel, "beta");
}

// --- AJ-E1026: checks while AI Juggler runs ---------------------------------

/// A feed whose answer the test changes: no newer version, a version, or
/// unreachable. Counts every request; never expected to download.
#[derive(Default)]
struct LiveFeed {
    answer: std::sync::Mutex<Option<Result<&'static str, ()>>>,
    checks: AtomicUsize,
    downloads: AtomicUsize,
    installs: AtomicUsize,
}

impl LiveFeed {
    fn set(&self, answer: Option<Result<&'static str, ()>>) {
        *self.answer.lock().unwrap() = answer;
    }
    fn checks(&self) -> usize {
        self.checks.load(Ordering::SeqCst)
    }
}

impl UpdateFeed for LiveFeed {
    fn check(&self) -> Result<Option<AnnouncedInfo>, FeedError> {
        self.checks.fetch_add(1, Ordering::SeqCst);
        match *self.answer.lock().unwrap() {
            None => Ok(None),
            Some(Ok(version)) => Ok(Some(AnnouncedInfo {
                version: version.into(),
                notes: format!("What's new in {version}"),
                date_ms: None,
                severity: "normal".into(),
            })),
            Some(Err(())) => Err(FeedError::new(FailureKind::Network, "offline")),
        }
    }
    fn download(&self, _: &mut dyn FnMut(u64, Option<u64>)) -> Result<Vec<u8>, FeedError> {
        self.downloads.fetch_add(1, Ordering::SeqCst);
        Ok(vec![0u8; 16])
    }
    fn install(&self, _: &[u8]) -> Result<(), FeedError> {
        self.installs.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;

/// A running app on a fake clock: the wall clock and the monotonic one
/// move together while awake; only the wall clock moves while asleep.
struct Running {
    state: Arc<AppState>,
    schedule: updates::CheckSchedule,
    wall: i64,
    mono: std::time::Instant,
    asked: Vec<(i64, updates::Asked)>,
}

impl Running {
    fn start(state: Arc<AppState>) -> Self {
        let mono = std::time::Instant::now();
        let wall = juggler_core::model::Timestamp::now().millis();
        Self {
            schedule: updates::CheckSchedule::new(wall, mono, 0x5eed),
            state,
            wall,
            mono,
            asked: Vec::new(),
        }
    }
    /// Awake for `ms`, looking at the clocks every minute (as the loop
    /// does at most).
    fn run(&mut self, feed: &dyn UpdateFeed, ms: i64) {
        let mut left = ms;
        while left > 0 {
            let step = left.min(MINUTE);
            self.wall += step;
            self.mono += std::time::Duration::from_millis(step as u64);
            left -= step;
            let asked = updates::tick(&self.state, feed, &mut self.schedule, self.wall, self.mono);
            if asked != updates::Asked::No {
                self.asked.push((self.wall, asked));
            }
        }
    }
    /// Asleep for `ms`: only the wall clock moves, and nothing looks.
    fn sleep(&mut self, ms: i64) {
        self.wall += ms;
    }
    fn status(&self) -> updates::UpdateStatusInfo {
        updates::update_status_impl(&self.state)
    }
}

/// Req.1/3/6: a version published while the app runs is announced at the
/// next turn (about 6 hours on), with the calm "available" state only; a
/// later turn finding the same version doesn't announce it again; nothing
/// downloads or installs without Install.
#[test]
fn a_running_app_hears_of_a_new_version_at_the_next_turn() {
    let work = tempfile::tempdir().unwrap();
    let mut app = Running::start(app_state(work.path(), true));
    let feed = LiveFeed::default();
    app.run(&feed, MINUTE);
    assert_eq!(feed.checks(), 1, "the check at launch");
    assert_eq!(app.status().state, "up_to_date");
    let launch = app.asked[0].0;

    // Published an hour later; nothing asks until the next turn.
    app.run(&feed, HOUR);
    feed.set(Some(Ok("9.9.0")));
    app.run(&feed, updates::TURN_MS - updates::JITTER_MS - 2 * HOUR);
    assert_eq!(feed.checks(), 1, "no ask before the turn");
    app.run(&feed, 2 * updates::JITTER_MS + 2 * HOUR);
    assert_eq!(feed.checks(), 2, "asked once at the turn: {:?}", app.asked);
    let turn = app.asked[1].0 - launch;
    assert!(
        (updates::TURN_MS - updates::JITTER_MS..=updates::TURN_MS + updates::JITTER_MS + MINUTE)
            .contains(&turn),
        "{turn}"
    );
    let status = app.status();
    assert_eq!(status.state, "available");
    assert_eq!(status.available.as_ref().unwrap().version, "9.9.0");
    assert_eq!(status.error, None);
    assert_eq!(
        juggler_app::features::notifications::sources::update_notice(&status)
            .unwrap()
            .key,
        "update:9.9.0:available",
        "the calm notice, keyed by version so it is told once"
    );

    // The next turn finds the same version: shown as it was, not again.
    let shown = status.available.clone();
    app.run(&feed, updates::TURN_MS + updates::JITTER_MS);
    assert_eq!(feed.checks(), 3);
    let again = app.status();
    assert_eq!(again.state, "available");
    assert_eq!(again.available, shown);

    assert_eq!(feed.downloads.load(Ordering::SeqCst), 0, "never downloads");
    assert_eq!(feed.installs.load(Ordering::SeqCst), 0, "never installs");
    // Only Install installs.
    let installed = updates::update_install_impl(&app.state, &feed, &mut |_| {}).unwrap();
    assert_eq!(installed.state, "installed");
    assert_eq!(feed.installs.load(Ordering::SeqCst), 1);
    // Installed and waiting for a restart: the next turns don't ask.
    app.run(&feed, updates::TURN_MS + updates::JITTER_MS);
    assert_eq!(feed.checks(), 3);
    assert_eq!(app.status().state, "installed");
}

/// Req.1/2/6: a wake (the wall clock jumping ahead of the monotonic one)
/// asks once, after the quiet minute; a wake within the hour of an answer
/// (Check now included) doesn't ask again.
#[test]
fn a_wake_asks_once_after_the_quiet_minute() {
    let work = tempfile::tempdir().unwrap();
    let mut app = Running::start(app_state(work.path(), true));
    let feed = LiveFeed::default();
    app.run(&feed, MINUTE);
    assert_eq!(feed.checks(), 1);

    // Asleep 30 minutes right after the launch check: no second ask.
    app.sleep(30 * MINUTE);
    app.run(&feed, 10 * MINUTE);
    assert_eq!(feed.checks(), 1, "inside the hour: one call");

    // Awake two hours, asleep eight, then the quiet minute.
    app.run(&feed, 2 * HOUR);
    app.sleep(8 * HOUR);
    feed.set(Some(Ok("9.9.1")));
    app.run(&feed, MINUTE);
    assert_eq!(
        feed.checks(),
        1,
        "the jump is seen; the network gets its minute"
    );
    app.run(&feed, updates::WAKE_QUIET_MS);
    assert_eq!(
        feed.checks(),
        2,
        "asked once after the wake: {:?}",
        app.asked
    );
    assert_eq!(app.status().available.unwrap().version, "9.9.1");
    app.run(&feed, 30 * MINUTE);
    assert_eq!(feed.checks(), 2, "once");

    // Check now, then a wake ten minutes later: one call between them.
    app.run(&feed, 3 * HOUR);
    let before = feed.checks();
    updates::update_check_at(&app.state, &feed, app.wall).unwrap();
    app.sleep(10 * MINUTE);
    app.run(&feed, 5 * MINUTE);
    assert_eq!(
        feed.checks(),
        before + 1,
        "two triggers inside an hour: one call"
    );
}

/// Req.4/5/6: with the setting off, no request on any path: launch, the
/// regular turns, wakes; a build without the updater key makes none
/// either, even with the setting on.
#[test]
fn the_switch_off_makes_no_call_on_any_path() {
    let work = tempfile::tempdir().unwrap();
    let state = app_state(&work.path().join("off"), true);
    updates::update_set_check_on_launch_impl(&state, false).unwrap();
    let feed = LiveFeed::default();
    feed.set(Some(Ok("9.9.2")));
    let mut app = Running::start(state);
    app.run(&feed, 2 * MINUTE);
    app.run(&feed, 13 * HOUR);
    app.sleep(9 * HOUR);
    app.run(&feed, 5 * MINUTE);
    assert!(!updates::launch_check(&app.state, &feed));
    assert_eq!(feed.checks(), 0, "off: zero requests");
    assert_eq!(app.status().state, "idle");
    // Turned back on: it asks at the next look (and only once).
    updates::update_set_check_on_launch_impl(&app.state, true).unwrap();
    app.run(&feed, 10 * MINUTE);
    assert_eq!(feed.checks(), 1);

    let dev_feed = LiveFeed::default();
    let mut dev = Running::start(app_state(&work.path().join("dev"), false));
    dev.run(&dev_feed, 13 * HOUR);
    dev.sleep(9 * HOUR);
    dev.run(&dev_feed, 5 * MINUTE);
    assert!(!updates::launch_check(&dev.state, &dev_feed));
    assert_eq!(dev_feed.checks(), 0, "a development build never asks");
}

/// Req.2/6: a failing feed is asked once per turn, never in a loop, stays
/// quiet, and never replaces an update already shown; Check now still
/// reports its own failure.
#[test]
fn a_failing_feed_doesnt_loop_or_replace_an_announced_update() {
    let work = tempfile::tempdir().unwrap();
    let mut app = Running::start(app_state(work.path(), true));
    let feed = LiveFeed::default();
    feed.set(Some(Err(())));
    app.run(&feed, MINUTE);
    assert_eq!(feed.checks(), 1);
    let quiet = app.status();
    assert_eq!(quiet.state, "idle", "a failure while running is quiet");
    assert_eq!(quiet.error, None);
    // Thirteen hours failing: once per turn, no retry loop.
    app.run(&feed, 13 * HOUR);
    assert!((2..=3).contains(&feed.checks()), "{:?}", app.asked);
    assert!(
        app.asked
            .iter()
            .all(|(_, asked)| *asked == updates::Asked::Failed)
    );

    // A version is shown; then the feed fails at every turn after.
    feed.set(Some(Ok("9.9.3")));
    app.run(&feed, updates::TURN_MS + updates::JITTER_MS);
    assert_eq!(app.status().state, "available");
    feed.set(Some(Err(())));
    let asked = feed.checks();
    app.run(&feed, 2 * (updates::TURN_MS + updates::JITTER_MS));
    app.sleep(8 * HOUR);
    app.run(&feed, 2 * MINUTE);
    assert!(feed.checks() > asked, "the failing turns did ask");
    let status = app.status();
    assert_eq!(status.state, "available", "never replaced by an error");
    assert_eq!(status.available.unwrap().version, "9.9.3");
    assert_eq!(status.error, None);

    // Check now reports its own failure, as before.
    let now = updates::update_check_impl(&app.state, &feed).unwrap();
    assert_eq!(now.state, "failed");
    assert!(now.error.is_some());
    assert_eq!(feed.downloads.load(Ordering::SeqCst), 0);
    assert_eq!(feed.installs.load(Ordering::SeqCst), 0);
}

/// Req.2: at most one check in flight — an automatic check doesn't ask
/// while another check is asking.
#[test]
fn an_automatic_check_never_asks_beside_another() {
    struct Nested {
        state: Arc<AppState>,
        inner: LiveFeed,
        nested: std::sync::Mutex<Option<updates::Asked>>,
    }
    impl UpdateFeed for Nested {
        fn check(&self) -> Result<Option<AnnouncedInfo>, FeedError> {
            // While this check asks, an automatic one comes due.
            let now = juggler_core::model::Timestamp::now().millis();
            *self.nested.lock().unwrap() =
                Some(updates::running_check_at(&self.state, &self.inner, now));
            Ok(None)
        }
        fn download(&self, _: &mut dyn FnMut(u64, Option<u64>)) -> Result<Vec<u8>, FeedError> {
            unreachable!()
        }
        fn install(&self, _: &[u8]) -> Result<(), FeedError> {
            unreachable!()
        }
    }
    let work = tempfile::tempdir().unwrap();
    let state = app_state(work.path(), true);
    let feed = Nested {
        state: Arc::clone(&state),
        inner: LiveFeed::default(),
        nested: std::sync::Mutex::new(None),
    };
    // Under Check now …
    updates::update_check_impl(&state, &feed).unwrap();
    assert_eq!(*feed.nested.lock().unwrap(), Some(updates::Asked::No));
    // … and under another automatic check.
    let now = juggler_core::model::Timestamp::now().millis();
    assert_eq!(
        updates::running_check_at(&state, &feed, now),
        updates::Asked::Answered
    );
    assert_eq!(*feed.nested.lock().unwrap(), Some(updates::Asked::No));
    assert_eq!(feed.inner.checks(), 0);
    // Afterwards, checks ask again.
    assert_eq!(
        updates::running_check_at(&state, &feed.inner, now),
        updates::Asked::Answered
    );
}
