//! 0.5.9 (D-197): the launch while away, on a scripted Mac.

use std::sync::Mutex;
use std::sync::atomic::{AtomicI64, AtomicU32, Ordering};

use super::*;

thread_local! {
    /// The lab list this thread's test set, read by `lab_list`.
    static LAB: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// The lab list a Dev build's gate reads in a unit test: the one this
/// thread's test set, else none (as with no list). Only a Dev build has
/// that gate; elsewhere every profile is allowed and nothing reads it.
#[cfg(aij_dev_identity)]
pub(super) fn lab_list() -> Option<String> {
    LAB.with(|lab| lab.borrow().clone())
}

/// When a scripted launch starts, epoch ms (a whole second).
const T0: i64 = 1_000_000_000_000;

/// A scripted Mac on its own clock (a pause moves it on; nothing waits):
/// who is at it at each look, when the app shows up, and what was quit.
struct Script {
    /// From which look on the user is back.
    back_from: Option<u32>,
    /// From when on (epoch ms) the user is back.
    back_at: Option<i64>,
    /// From which look on it can't tell who is there.
    untold_from: Option<u32>,
    looks: AtomicU32,
    /// The pids quit, and when.
    quit: Mutex<Vec<(u32, i64)>>,
    /// Every quit asked, failed ones too.
    quits: AtomicU32,
    /// The first quit asked fails (the app stays).
    fail_first: bool,
    alive: bool,
    clock: AtomicI64,
    /// From when on (epoch ms) `ps` shows the app, and as what.
    found_at: Option<i64>,
    found: (u32, Option<i64>),
    /// The profile runs already.
    runs: bool,
    /// Reading which apps run fails (`ps` unread): not known.
    runs_unread: bool,
    /// The read of whether our process lives fails at this call (counted
    /// from 1): not known, though it runs on.
    alive_unread_at: Option<u32>,
    alive_reads: AtomicU32,
    starts: AtomicU32,
    /// The start panics (a fault in the launch's thread).
    panics: bool,
}

impl Script {
    fn new() -> Self {
        Self {
            back_from: None,
            back_at: None,
            untold_from: None,
            looks: AtomicU32::new(0),
            quit: Mutex::new(Vec::new()),
            quits: AtomicU32::new(0),
            fail_first: false,
            alive: true,
            clock: AtomicI64::new(T0),
            found_at: None,
            found: (42, Some(1)),
            runs: false,
            runs_unread: false,
            alive_unread_at: None,
            alive_reads: AtomicU32::new(0),
            starts: AtomicU32::new(0),
            panics: false,
        }
    }
    fn quit_pids(&self) -> Vec<u32> {
        self.quit
            .lock()
            .unwrap()
            .iter()
            .map(|(pid, _)| *pid)
            .collect()
    }
    /// When the first quit that took was asked, epoch ms.
    fn quit_at(&self) -> Option<i64> {
        self.quit.lock().unwrap().first().map(|(_, at)| *at)
    }
}

impl Starter for Script {
    fn trusted(&self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn start(&self, _: &crate::features::places::start::Launch) -> Result<(), String> {
        self.starts.fetch_add(1, Ordering::SeqCst);
        assert!(!self.panics, "a scripted fault in the launch");
        Ok(())
    }
    fn detached(&self, _: u32, _: Option<i64>) -> bool {
        false
    }
    fn quit(&self, pid: u32) -> Result<(), String> {
        let asked = self.quits.fetch_add(1, Ordering::SeqCst);
        if self.fail_first && asked == 0 {
            return Err("it didn't answer".to_owned());
        }
        let now = self.clock.load(Ordering::SeqCst);
        self.quit.lock().unwrap().push((pid, now));
        Ok(())
    }
    fn alive(&self, pid: u32, start: Option<i64>) -> bool {
        self.lives(pid, start) == Some(true)
    }
}

impl Watch for Script {
    fn not_now(&self) -> Option<&'static str> {
        None
    }
    fn find(&self, _: &HostRegistry, _: &str, _: &Path, _: i64) -> Option<(u32, Option<i64>)> {
        let now = self.clock.load(Ordering::SeqCst);
        self.found_at
            .is_none_or(|at| now >= at)
            .then_some(self.found)
    }
    fn runs(&self, _: &HostRegistry, _: &str, _: &Path) -> Option<bool> {
        (!self.runs_unread).then_some(self.runs)
    }
    fn lives(&self, _: u32, _: Option<i64>) -> Option<bool> {
        let read = self.alive_reads.fetch_add(1, Ordering::SeqCst) + 1;
        if self.alive_unread_at == Some(read) {
            return None;
        }
        Some(self.alive && self.quit.lock().unwrap().is_empty())
    }
    fn here(&self) -> Option<Here> {
        let look = self.looks.fetch_add(1, Ordering::SeqCst);
        let now = self.clock.load(Ordering::SeqCst);
        let is_back = self.back_from.is_some_and(|from| look >= from)
            || self.back_at.is_some_and(|at| now >= at);
        let tells = self.untold_from.is_none_or(|from| look < from);
        tells.then_some(Here {
            locked: !is_back,
            idle_ms: if is_back { 2_000 } else { 600_000 },
        })
    }
    fn pause(&self, span: Duration) {
        let span = i64::try_from(span.as_millis()).unwrap();
        self.clock.fetch_add(span, Ordering::SeqCst);
    }
    fn now_ms(&self) -> i64 {
        self.clock.load(Ordering::SeqCst)
    }
}

/// A launch made now on `mac`, its app (pid 42) found at the first look,
/// followed to its end; its reading in once `arrived` says so.
fn launched(mac: &Script, arrived: impl Fn() -> bool) -> Outcome {
    let found = mac.found;
    follow(mac, mac.now_ms(), || Some(found), arrived)
}

#[test]
fn the_reading_arriving_quits_only_our_process() {
    let mac = Script::new();
    let looks = AtomicU32::new(0);
    let outcome = launched(&mac, || looks.fetch_add(1, Ordering::SeqCst) >= 3);
    assert_eq!(outcome, "refreshed");
    assert_eq!(mac.quit_pids(), [42]);
}

#[test]
fn no_reading_by_the_cap_is_quit_as_no_change() {
    let mac = Script::new();
    assert_eq!(launched(&mac, || false), "no_change");
    assert_eq!(mac.quit_pids(), [42]);
    // Looked about every half second for 30 seconds, then stopped.
    let looks = mac.looks.load(Ordering::SeqCst);
    assert!((55..=65).contains(&looks), "{looks}");
}

/// The maintainer's ruling: back at the Mac during our launch, it's quit
/// at once (it's ours; they haven't touched it yet).
#[test]
fn the_user_coming_back_quits_it_at_once() {
    let mut mac = Script::new();
    mac.back_from = Some(3);
    assert_eq!(launched(&mac, || false), "user_returned");
    assert_eq!(mac.quit_pids(), [42]);
}

/// Can't tell whether anyone is there once the app is found: counted as
/// back, so quit.
#[test]
fn not_telling_who_is_there_counts_as_back() {
    let mut mac = Script::new();
    mac.untold_from = Some(1);
    assert_eq!(launched(&mac, || false), "user_returned");
    assert_eq!(mac.quit_pids(), [42]);
}

#[test]
fn away_is_locked_or_five_idle_minutes_and_back_is_input_unlocked() {
    let here = |locked, idle_ms| Some(Here { locked, idle_ms });
    assert!(away(here(true, 0)));
    assert!(away(here(false, 5 * 60_000)));
    assert!(!away(here(false, 4 * 60_000)));
    assert!(!away(None), "can't tell is here");
    assert!(back(here(false, 10_000)));
    assert!(
        !back(here(true, 10_000)),
        "input on the lock screen isn't back"
    );
    assert!(!back(here(false, 60_000)));
    assert!(back(None), "can't tell is back");
}

/// D-197: a launch starts only while the user is away; can't tell is
/// here, so nothing starts.
#[test]
fn a_launch_starts_only_while_the_user_is_away() {
    let mut mac = Script::new();
    // Locked and idle ten minutes: away.
    assert!(may_start_now(&mac));
    // Unlocked, with input two seconds ago: here.
    mac.back_from = Some(0);
    assert!(!may_start_now(&mac));
    // It can't tell who is there: counted as here.
    mac.back_from = None;
    mac.untold_from = Some(0);
    assert!(!may_start_now(&mac), "can't tell counts as here");
}

/// D-197: on unless turned off, and off means off: the switch in
/// Settings › Accounts › Usage readings writes this key
/// (`UsageReadingsSwitch.tsx`), and the cadence's turn opens nothing, for
/// a profile that is due; turned on again, the same turn opens it.
#[test]
fn off_means_off() {
    let _one = one_turn_at_a_time();
    let lab = lab("off");
    assert_eq!(SETTING_KEY, "limits_app_launch");
    assert!(on(&lab.state), "on unless turned off");
    lab.set(SETTING_KEY, "off");
    assert!(!on(&lab.state));
    let mac = Arc::new(Script::new());
    lab.turn(&mac);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(mac.starts.load(Ordering::SeqCst), 0, "nothing was opened");
    assert!(!LAUNCHING.load(Ordering::Acquire));
    // The same profile is due: turned on, the same turn opens it.
    lab.set(SETTING_KEY, "on");
    lab.turn(&mac);
    wait_until("the profile to be opened", || {
        mac.starts.load(Ordering::SeqCst) == 1
    });
    wait_until("the launch to end", || !LAUNCHING.load(Ordering::Acquire));
}

/// The figures the Privacy page names: at most 30 seconds, away after 5
/// idle minutes, once every 30 minutes for each account.
#[test]
fn the_page_names_these_figures() {
    assert_eq!(CAP, Duration::from_secs(30));
    assert_eq!(AWAY_IDLE, Duration::from_secs(5 * 60));
    assert_eq!(EVERY_MS, 30 * 60_000);
}

#[test]
fn one_that_ended_on_its_own_is_not_quit() {
    let mut mac = Script::new();
    mac.alive = false;
    assert_eq!(launched(&mac, || true), "refreshed");
    assert_eq!(launched(&mac, || false), "no_change");
    assert!(mac.quit_pids().is_empty());
}

#[test]
fn the_lid_is_read_from_ioreg() {
    let closed = "+-o AppleACPIPlatformExpert\n    |   \"AppleClamshellState\" = Yes\n";
    let open = "    |   \"AppleClamshellState\" = No\n";
    assert!(clamshell_closed(closed));
    assert!(!clamshell_closed(open));
    assert!(!clamshell_closed(""));
}

/// An `ioreg` that didn't run, or ran and failed, can't tell: counted as
/// a closed lid, so nothing opens.
#[test]
fn an_ioreg_that_fails_counts_as_a_closed_lid() {
    let closed = "    |   \"AppleClamshellState\" = Yes\n";
    assert!(lid_says_closed(None), "didn't run");
    assert!(lid_says_closed(Some((false, ""))), "ran and failed");
    assert!(lid_says_closed(Some((true, closed))));
    assert!(!lid_says_closed(Some((true, ""))), "no lid, or open");
}

/// The battery that can't be read counts as low: nothing opens.
#[test]
fn a_battery_that_cant_be_read_means_not_now() {
    assert_eq!(battery_not_now(Some(false)), None);
    assert_eq!(battery_not_now(Some(true)), Some("the battery is low"));
    assert_eq!(battery_not_now(None), Some("the battery can't be read"));
}

/// D-197's lab guard: a Dev-identity build (a test build is one) opens no
/// Claude app profile for a usage reading unless the lab's list names it,
/// so a Dev walk on the real HOME never opens the user's own profiles.
#[cfg(aij_dev_identity)]
#[test]
fn a_dev_build_opens_no_profile_without_the_lab_list() {
    assert!(
        std::env::var("AIJ_USAGE_LAB_APPS").is_err(),
        "this test runs with no lab list"
    );
    let place: crate::features::places::book::KnownPlace =
        serde_json::from_value(serde_json::json!({
            "app_id": "claude-app",
            "name": "Claude app",
            "bundle": "/Applications/Claude.app",
            "given": "/p/Work",
            "instance_dir": "/p/Work",
            "seen_ms": 0
        }))
        .unwrap();
    assert!(!super::dev_lab_allows(&place));
}

/// A Claude app place: `given` when started by its own folder.
fn place(given: Option<&str>, users: bool, keep_alive: bool) -> KnownPlace {
    let mut place: KnownPlace = serde_json::from_value(serde_json::json!({
        "app_id": "claude-app",
        "name": "Claude app",
        "bundle": "/Applications/Claude.app",
        "seen_ms": 0
    }))
    .unwrap();
    place.given = given.map(std::path::PathBuf::from);
    place.instance_dir = place.given.clone();
    place.users = users;
    place.keep_alive = keep_alive;
    place
}

/// AJ-E3876 (D-127 amended): the switch says why it can't act, by the
/// same rule the launch picks a profile with: one of the user's Apps (an
/// offer they never added doesn't count, D-84), started by its own folder,
/// with Keep alive off.
#[test]
fn the_switch_says_why_it_cannot_act() {
    let apps = vec!["claude-app".to_owned()];
    // No Claude app at all, the app's default profile only, an offer, or
    // another app's profile: none to open.
    assert_eq!(blocked_by(&[], &apps), Some(AppLaunchBlock::NoProfile));
    assert_eq!(
        blocked_by(&[place(None, true, false)], &apps),
        Some(AppLaunchBlock::NoProfile)
    );
    assert_eq!(
        blocked_by(&[place(Some("/p/Work"), false, false)], &apps),
        Some(AppLaunchBlock::NoProfile)
    );
    assert_eq!(
        blocked_by(&[place(Some("/p/Work"), true, false)], &[]),
        Some(AppLaunchBlock::NoProfile)
    );
    // Every profile kept alive: each stays open, none is closed to open.
    assert_eq!(
        blocked_by(
            &[
                place(Some("/p/Work"), true, true),
                place(Some("/p/Home"), true, true)
            ],
            &apps
        ),
        Some(AppLaunchBlock::AllKeptAlive)
    );
    // One closed-able profile: it can act.
    assert_eq!(
        blocked_by(
            &[
                place(Some("/p/Work"), true, true),
                place(Some("/p/Home"), true, false)
            ],
            &apps
        ),
        None
    );
}

/// The registry's own adapters: the Claude app is the one whose usage
/// comes in by opening it, so a fresh Mac with nothing added says none.
#[test]
fn a_fresh_mac_has_no_profile_to_open() {
    let dir = tempfile::tempdir().unwrap();
    let state = Arc::new(
        AppState::init_with_registry(dir.path().join("data"), crate::state::default_registry())
            .unwrap(),
    );
    assert!(
        refreshing_apps(&state)
            .iter()
            .any(|app| app == "claude-app")
    );
    assert_eq!(blocked(&state), Some(AppLaunchBlock::NoProfile));
}

// ---------------------------------------------------------------------
// A launch end to end, on a real app state and the scripted Mac

/// A Claude app profile `place_id` on its own Account's folder, whose
/// last usage check there ended `signed_out` and whose Account has no
/// reading: due for a launch while away.
struct Lab {
    _dir: tempfile::TempDir,
    state: Arc<AppState>,
    folder: super::super::probe::Weighed,
    place_id: String,
    account: String,
}

/// A [`Lab`] whose Account is named after `name` (each test its own: the
/// outcomes and launches are kept per Account for the whole run).
fn lab(name: &str) -> Lab {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let state = Arc::new(
        AppState::init_with_registry(root.join("data"), crate::state::default_registry()).unwrap(),
    );
    let account = format!("away-launch-{name}");
    let folder = root.join("claude");
    std::fs::create_dir_all(&folder).unwrap();
    state
        .storage
        .lock()
        .unwrap()
        .accounts()
        .insert(&crate::test_support::account(
            &account,
            juggler_adapters::CLAUDE_CODE_ID,
            "Work",
            folder,
        ))
        .unwrap();
    let bundle = root.join("Claude.app");
    std::fs::create_dir_all(bundle.join("Contents/MacOS")).unwrap();
    let profile = root.join("Profiles/work");
    std::fs::create_dir_all(&profile).unwrap();
    let mut place = crate::test_support::claude_profile(&profile.to_string_lossy());
    place.bundle.clone_from(&bundle);
    place.exe = bundle.join("Contents/MacOS/Claude");
    place.account_id = Some(account.clone());
    let place_id = crate::features::places::book::place_id("claude-app", Some(&profile));
    crate::features::places::with_book(&state, |book| {
        book.places.insert(place_id.clone(), place);
    })
    .unwrap();
    super::super::probe::ran_as(&account, "signed_out");
    let lab = Lab {
        _dir: dir,
        state,
        folder: super::super::probe::Weighed {
            id: account.clone(),
            account: None,
            on: true,
            askable: true,
            asked_ms: None,
            newest_ms: None,
        },
        place_id,
        account,
    };
    lab.allow();
    lab
}

impl Lab {
    /// A Dev build opens only what the lab names: this lab's profile, on
    /// this thread.
    fn allow(&self) {
        LAB.with(|lab| *lab.borrow_mut() = Some(self.place_id.clone()));
    }
    fn set(&self, key: &str, value: &str) {
        self.state
            .storage
            .lock()
            .unwrap()
            .app_settings()
            .set(key, value)
            .unwrap();
    }
    fn hosts(&self) -> HostRegistry {
        HostRegistry::of(&self.state.registry)
    }
    /// The launch due now on `mac`, if any.
    fn due(&self, mac: &Script) -> Option<Planned> {
        due(
            &self.state,
            std::slice::from_ref(&self.folder),
            mac.now_ms(),
            &self.hosts(),
            mac,
        )
    }
    /// One launch, the one due now, run to its end on `mac`.
    fn launch(&self, mac: &Script) -> Outcome {
        let plan = self.due(mac).expect("the profile is due");
        launch(&self.state, &plan, &self.hosts(), mac)
    }
    /// The cadence's turn on `mac`.
    fn turn(&self, mac: &Arc<Script>) {
        tick_on(
            &self.state,
            std::slice::from_ref(&self.folder),
            mac.now_ms(),
            self.hosts(),
            Arc::clone(mac),
        );
    }
    fn keep_alive(&self) {
        crate::features::places::with_book(&self.state, |book| {
            book.places.get_mut(&self.place_id).unwrap().keep_alive = true;
        })
        .unwrap();
    }
}

/// The cadence's turns share one flag ([`LAUNCHING`]): one test's at a
/// time, starting from none under way.
fn one_turn_at_a_time() -> std::sync::MutexGuard<'static, ()> {
    static TURNS: Mutex<()> = Mutex::new(());
    let guard = TURNS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    LAUNCHING.store(false, Ordering::Release);
    guard
}

/// Waits (for real, at most 5 s) for `what` on another thread.
fn wait_until(what: &str, done: impl Fn() -> bool) {
    let until = std::time::Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(std::time::Instant::now() < until, "waited for {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The app's process as `ps` shows it: started `after_ms` after the
/// launch (to the second, as `ps` tells it).
fn started(after_ms: i64) -> (u32, Option<i64>) {
    (42, Some((T0 + after_ms) / 1000))
}

/// The ruling (N4): the 30 seconds count from the launch, not from when
/// the app shows up in `ps`.
#[test]
fn a_slow_find_still_ends_by_thirty_seconds_from_the_launch() {
    let lab = lab("slow-find");
    let mut mac = Script::new();
    mac.found_at = Some(T0 + 8_000);
    mac.found = started(0);
    assert_eq!(lab.launch(&mac), "no_change");
    assert_eq!(mac.quit_pids(), [42]);
    let at = mac.quit_at().unwrap();
    assert!(at <= T0 + 30_500, "quit {} ms after the launch", at - T0);
}

/// The user coming back before the app shows up: it's still looked for,
/// and quit as soon as it shows (it's ours: it started before they came
/// back), here 40 seconds after the launch.
#[test]
fn coming_back_during_the_find_quits_it_as_soon_as_it_shows() {
    let lab = lab("back-in-find");
    let mut mac = Script::new();
    mac.back_at = Some(T0 + 5_000);
    mac.found_at = Some(T0 + 40_000);
    mac.found = started(0);
    assert_eq!(lab.launch(&mac), "user_returned");
    assert_eq!(mac.quit_pids(), [42]);
    let at = mac.quit_at().unwrap();
    assert!(
        (T0 + 40_000..=T0 + 40_500).contains(&at),
        "quit {} ms after the launch",
        at - T0
    );
}

/// Not shown by 30 seconds: still looked for, and quit when it shows up.
#[test]
fn found_late_and_ours_it_is_quit() {
    let lab = lab("late-ours");
    let mut mac = Script::new();
    mac.found_at = Some(T0 + 40_000);
    mac.found = started(0);
    assert_eq!(lab.launch(&mac), "no_change");
    assert_eq!(mac.quit_pids(), [42]);
}

/// Never an app the user opened themselves: one that started after they
/// came back is theirs, and stays open.
#[test]
fn found_late_and_started_after_the_user_came_back_it_stays_open() {
    let lab = lab("late-theirs");
    let mut mac = Script::new();
    mac.back_at = Some(T0 + 3_000);
    mac.found_at = Some(T0 + 12_000);
    mac.found = started(5_000);
    assert_eq!(lab.launch(&mac), "user_returned");
    assert!(mac.quit_pids().is_empty());
    assert_eq!(mac.quits.load(Ordering::SeqCst), 0, "no quit was asked");
}

/// A quit that doesn't take is checked, asked once more, and logged.
#[test]
fn a_quit_that_fails_the_first_time_is_tried_again_and_logged() {
    let lines = Arc::new(Mutex::new(Vec::new()));
    let mut mac = Script::new();
    mac.fail_first = true;
    let outcome = caught(&lines, || launched(&mac, || true));
    assert_eq!(outcome, "refreshed");
    assert_eq!(mac.quits.load(Ordering::SeqCst), 2, "asked twice");
    assert_eq!(mac.quit_pids(), [42]);
    let lines = lines.lock().unwrap();
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("WARN") && line.contains("quit")),
        "{lines:?}"
    );
}

/// The 30 minutes between two launches for an Account are kept with AI
/// Juggler's data: forgetting what's in memory (as a restart does) doesn't
/// open the profile again at once.
#[test]
fn the_wait_survives_a_restart() {
    let lab = lab("restart");
    let mac = Script::new();
    assert_eq!(lab.launch(&mac), "no_change");
    // A restart keeps nothing in memory.
    launches().lock().unwrap().remove(&lab.account);
    mac.pause(Duration::from_mins(1));
    assert!(lab.due(&mac).is_none(), "opened again a minute later");
}

/// due() never names a profile that runs now.
#[test]
fn due_never_names_a_running_profile() {
    let lab = lab("runs");
    let mut mac = Script::new();
    assert!(lab.due(&mac).is_some(), "due while closed");
    mac.runs = true;
    assert!(lab.due(&mac).is_none());
}

/// due() never names a profile Keep alive is on for.
#[test]
fn due_never_names_a_profile_kept_alive() {
    let lab = lab("kept");
    let mac = Script::new();
    assert!(lab.due(&mac).is_some(), "due with Keep alive off");
    lab.keep_alive();
    assert!(lab.due(&mac).is_none());
}

/// due() names a profile only when the folder's own usage check can't
/// read it there (its sign-in there ended).
#[test]
fn due_names_a_profile_only_when_its_usage_check_is_signed_out() {
    let lab = lab("signed-out");
    let mac = Script::new();
    assert!(lab.due(&mac).is_some(), "due when signed out");
    super::super::probe::ran_as(&lab.account, "refreshed");
    assert!(lab.due(&mac).is_none());
}

/// A launch whose thread fails still lets the next one run.
#[test]
fn a_launch_that_panics_lets_the_next_one_run() {
    let _one = one_turn_at_a_time();
    let lab = lab("panics");
    let mut script = Script::new();
    script.panics = true;
    let mac = Arc::new(script);
    lab.turn(&mac);
    wait_until("the launch to start", || {
        mac.starts.load(Ordering::SeqCst) == 1
    });
    let let_go = {
        let until = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            if !LAUNCHING.load(Ordering::Acquire) {
                break true;
            }
            if std::time::Instant::now() >= until {
                break false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    LAUNCHING.store(false, Ordering::Release);
    assert!(let_go, "a failed launch kept the next one from running");
}

/// What `body` logged, one line each (level, then its fields), into
/// `lines`.
fn caught<T>(lines: &Arc<Mutex<Vec<String>>>, body: impl FnOnce() -> T) -> T {
    use tracing_subscriber::layer::SubscriberExt as _;
    struct Catch(Arc<Mutex<Vec<String>>>);
    struct Fields(String);
    impl tracing::field::Visit for Fields {
        fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
            self.0.push_str(&format!(" {}={value:?}", field.name()));
        }
    }
    impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Catch {
        fn on_event(
            &self,
            event: &tracing::Event<'_>,
            _: tracing_subscriber::layer::Context<'_, S>,
        ) {
            let mut fields = Fields(event.metadata().level().to_string());
            event.record(&mut fields);
            self.0.lock().unwrap().push(fields.0);
        }
    }
    let subscriber = tracing_subscriber::registry().with(Catch(Arc::clone(lines)));
    tracing::subscriber::with_default(subscriber, body)
}

/// A read of whether our process lives that fails once, mid-watch, says
/// nothing: the app is still watched and quit, never taken as ended and
/// left open. Red until the read can say "not known" (`alive` taking the
/// process table's read as seen or unread, as PR 335 does elsewhere).
#[test]
fn a_failed_read_while_watching_never_counts_as_ended() {
    let mut mac = Script::new();
    mac.alive_unread_at = Some(3);
    assert_eq!(launched(&mac, || false), "no_change");
    assert_eq!(mac.quit_pids(), [42], "left open after one failed read");
}

/// A failed read of which apps run never says a profile is closed: not
/// known means it isn't opened. Red until `runs` can say "not known".
#[test]
fn due_never_opens_a_profile_whose_running_cant_be_read() {
    let lab = lab("runs-unread");
    let mut mac = Script::new();
    assert!(lab.due(&mac).is_some(), "due while closed");
    mac.runs = true;
    mac.runs_unread = true;
    assert!(lab.due(&mac).is_none(), "opened a profile that runs");
}

/// AI Juggler quitting while a launch watches its app: that app is quit.
#[test]
fn the_app_open_at_exit_is_quit() {
    let mac = Script::new();
    quit_open(&mac, Some((42, Some(1))));
    assert_eq!(mac.quit_pids(), [42]);
}

/// AI Juggler quitting with nothing open quits nothing and reads nothing.
#[test]
fn nothing_open_at_exit_does_nothing() {
    let mac = Script::new();
    quit_open(&mac, None);
    assert_eq!(mac.quits.load(Ordering::SeqCst), 0);
    assert_eq!(mac.alive_reads.load(Ordering::SeqCst), 0);
}

/// A quit at exit that doesn't take is asked once more, and logged.
#[test]
fn a_quit_at_exit_that_fails_is_asked_again() {
    let lines = Arc::new(Mutex::new(Vec::new()));
    let mut mac = Script::new();
    mac.fail_first = true;
    caught(&lines, || quit_open(&mac, Some((42, Some(1)))));
    assert_eq!(mac.quits.load(Ordering::SeqCst), 2, "asked twice");
    assert_eq!(mac.quit_pids(), [42]);
    let lines = lines.lock().unwrap();
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("WARN") && line.contains("quit")),
        "{lines:?}"
    );
}
