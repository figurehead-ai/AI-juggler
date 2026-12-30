//! 0.5.9 (D-197): the launch while away, on a scripted Mac.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

thread_local! {
    /// The lab list this thread's test set ([`lab_list`]).
    static LAB: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// The lab list a Dev build's gate reads in a unit test: the one this
/// thread's test set, else none (as with no list).
#[cfg_attr(not(aij_dev_identity), allow(dead_code))]
pub(super) fn lab_list() -> Option<String> {
    LAB.with(|lab| lab.borrow().clone())
}

/// A scripted Mac: who is at it at each look, and what was quit.
struct Script {
    /// From which look on the user is back.
    back_from: Option<u32>,
    /// Whether it can tell at all.
    tells: bool,
    looks: AtomicU32,
    quit: Mutex<Vec<u32>>,
    alive: bool,
}

impl Script {
    fn new() -> Self {
        Self {
            back_from: None,
            tells: true,
            looks: AtomicU32::new(0),
            quit: Mutex::new(Vec::new()),
            alive: true,
        }
    }
    fn quit_pids(&self) -> Vec<u32> {
        self.quit.lock().unwrap().clone()
    }
}

impl Starter for Script {
    fn trusted(&self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn start(&self, _: &crate::features::places::start::Launch) -> Result<(), String> {
        Ok(())
    }
    fn detached(&self, _: u32, _: Option<i64>) -> bool {
        false
    }
    fn quit(&self, pid: u32) -> Result<(), String> {
        self.quit.lock().unwrap().push(pid);
        Ok(())
    }
    fn alive(&self, _: u32, _: Option<i64>) -> bool {
        self.alive && self.quit.lock().unwrap().is_empty()
    }
}

impl Watch for Script {
    fn not_now(&self) -> Option<&'static str> {
        None
    }
    fn find(&self, _: &HostRegistry, _: &str, _: &Path, _: i64) -> Option<(u32, Option<i64>)> {
        Some((42, Some(1)))
    }
    fn runs(&self, _: &HostRegistry, _: &str, _: &Path) -> bool {
        false
    }
    fn here(&self) -> Option<Here> {
        let look = self.looks.fetch_add(1, Ordering::SeqCst);
        let is_back = self.back_from.is_some_and(|from| look >= from);
        self.tells.then_some(Here {
            locked: !is_back,
            idle_ms: if is_back { 2_000 } else { 600_000 },
        })
    }
    fn pause(&self, _: Duration) {}
}

#[test]
fn the_reading_arriving_quits_only_our_process() {
    let mac = Script::new();
    let looks = AtomicU32::new(0);
    let outcome = watch(&mac, 42, Some(1), || {
        looks.fetch_add(1, Ordering::SeqCst) >= 3
    });
    assert_eq!(outcome, "refreshed");
    assert_eq!(mac.quit_pids(), [42]);
}

#[test]
fn no_reading_by_the_cap_is_quit_as_no_change() {
    let mac = Script::new();
    assert_eq!(watch(&mac, 42, Some(1), || false), "no_change");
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
    assert_eq!(watch(&mac, 42, Some(1), || false), "user_returned");
    assert_eq!(mac.quit_pids(), [42]);
}

/// Can't tell whether anyone is there: counted as back, so quit.
#[test]
fn not_telling_who_is_there_counts_as_back() {
    let mut mac = Script::new();
    mac.tells = false;
    assert_eq!(watch(&mac, 42, Some(1), || false), "user_returned");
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
    mac.tells = false;
    assert!(!may_start_now(&mac), "can't tell counts as here");
}

/// D-197: on unless turned off, and off means off: the switch in
/// Settings › Accounts › Usage readings writes this key
/// (`UsageReadingsSwitch.tsx`), and the cadence's turn does nothing.
#[test]
fn off_means_off() {
    let dir = tempfile::tempdir().unwrap();
    let state = Arc::new(
        AppState::init_with_registry(dir.path().join("data"), crate::state::default_registry())
            .unwrap(),
    );
    assert_eq!(SETTING_KEY, "limits_app_launch");
    assert!(on(&state), "on unless turned off");
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set(SETTING_KEY, "off")
        .unwrap();
    assert!(!on(&state));
    tick(&state, &[], 0);
    assert!(!LAUNCHING.load(Ordering::Acquire), "nothing was launched");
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
    assert_eq!(watch(&mac, 42, Some(1), || true), "refreshed");
    assert_eq!(watch(&mac, 42, Some(1), || false), "no_change");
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
