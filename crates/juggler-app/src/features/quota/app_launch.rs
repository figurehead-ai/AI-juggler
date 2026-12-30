//! 0.5.9 (D-197, the second route): a brief launch of a closed
//! desktop-app profile while the user is away, so the app fetches its plan
//! usage itself and its reading comes in where AI Juggler already reads the
//! app's meter. For a profile whose folder's own usage command can't
//! measure (`signed_out`: a profile used only through the Claude app keeps
//! a CLI sign-in that ends about a month on, D-181), this is the only route
//! to a fresh reading.
//!
//! The maintainer's ruling, after the lab (2026-12-11: the Claude app
//! comes to the front when opened, whatever `open` asks): "open it only
//! when you're away". So:
//! 1. Only while the user is away ([`away`]: the screen locked, or no
//!    keyboard or mouse input for [`AWAY_IDLE`]), checked right before the
//!    launch; can't tell counts as here. It may come to the front: nobody
//!    is at the screen. It still starts behind when it can (`open -n -g
//!    -j`), through the one launcher every door uses (`places::start`), so
//!    the profile keeps its account; our process is found by `ps` (the
//!    app's main program, with that profile's folder, started after the
//!    launch).
//! 2. Only that process is quit: when the reading arrives, at [`CAP`] from
//!    the launch, or at once when the user comes back ([`back`]: unlocked,
//!    with input in the last [`BACK_IDLE`]; `user_returned`), watched from
//!    the first look: it's ours and they haven't touched it yet. One not
//!    found by then is looked for [`LATE`] more and quit when it shows, but
//!    only if it's ours ([`ours`]): never an app the user opened
//!    themselves. A quit that doesn't take is asked once more, and logged.
//!    AI Juggler quitting quits it first ([`before_exit`]); after a crash
//!    it's left alone.
//! 3. Never for a profile that runs, that Keep alive is on for, or that a
//!    move holds; never on low battery or with the lid closed.
//! 4. At most every [`EVERY_MS`] per Account (kept with AI Juggler's data,
//!    so a restart doesn't launch again at once), one launch at a time, and
//!    only when the Account's freshest reading is older than the probe's
//!    cadence.
//! 5. Nothing is read but the app's usage history (the adapter's
//!    `limits_app_reading_at`): never a sign-in, a cookie, or another
//!    process's environment (D-37).
//! 6. On unless turned off in Settings › Accounts (`SETTING_KEY`). It causes
//!    no macOS prompt: starting an app the user already opened asks nothing
//!    (`open_app` refuses one never opened, AJ-E1547), and the checks read
//!    `ps` and `ioreg`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use crate::features::conversations::places::HostRegistry;
use crate::features::places::book::KnownPlace;
use crate::features::places::start::Starter;
use crate::state::AppState;

/// `off` turns the hidden launch off; anything else (or unset) is on.
pub const SETTING_KEY: &str = "limits_app_launch";
/// The least time between two launches for one Account.
pub const EVERY_MS: i64 = 30 * 60_000;
/// A launch is quit this long after it started, reading or not.
pub const CAP: Duration = Duration::from_secs(30);
/// An app not found by [`CAP`], or by the user's return, is looked for
/// this long more, and quit when it shows (if it's ours).
pub const LATE: Duration = Duration::from_mins(2);
/// A process found late is ours only if it started within this of the
/// launch.
const CLOSE: Duration = Duration::from_secs(10);
/// How long a quit has to take before it's asked again.
const ENDS: Duration = Duration::from_secs(5);
/// Between two looks.
const LOOK: Duration = Duration::from_millis(500);
/// The app setting that keeps an Account's last launch, epoch ms (after
/// this prefix, the Account).
const LAST_PREFIX: &str = "limits_app_launch_at:";

/// No input for this long is away.
pub const AWAY_IDLE: Duration = Duration::from_mins(5);
/// Input within this long, unlocked, is back.
pub const BACK_IDLE: Duration = Duration::from_secs(30);

/// Whether the user is at the Mac: the screen's lock and the time since
/// the last keyboard or mouse input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Here {
    /// The screen is locked.
    pub locked: bool,
    /// Since the last input, ms.
    pub idle_ms: i64,
}

/// Away: locked, or idle for [`AWAY_IDLE`]; can't tell is here.
#[must_use]
pub fn away(here: Option<Here>) -> bool {
    here.is_some_and(|h| h.locked || h.idle_ms >= ms(AWAY_IDLE))
}

/// Back: unlocked with input within [`BACK_IDLE`]; can't tell is back.
#[must_use]
pub fn back(here: Option<Here>) -> bool {
    here.is_none_or(|h| !h.locked && h.idle_ms < ms(BACK_IDLE))
}

fn ms(span: Duration) -> i64 {
    i64::try_from(span.as_millis()).unwrap_or(i64::MAX)
}

/// What a launch needs from the Mac beyond starting and quitting (a seam:
/// the tests script it).
pub trait Watch: Starter {
    /// Why not now (low battery, lid closed), if so.
    fn not_now(&self) -> Option<&'static str>;
    /// Whether the user is at the Mac; `None` when it can't be told.
    fn here(&self) -> Option<Here>;
    /// The app `app_id` running on `instance` that started at or after
    /// `since_ms`: its pid and start (by `ps`).
    fn find(
        &self,
        hosts: &HostRegistry,
        app_id: &str,
        instance: &Path,
        since_ms: i64,
    ) -> Option<(u32, Option<i64>)>;
    /// Whether the app `app_id` runs on `instance` now (any process);
    /// `None` when the read failed.
    fn runs(&self, hosts: &HostRegistry, app_id: &str, instance: &Path) -> Option<bool>;
    /// Whether our process `pid` (started at `start`) still runs, as read
    /// now: `Some(false)` once it has ended, `None` when the read failed.
    fn lives(&self, pid: u32, start: Option<i64>) -> Option<bool>;
    /// Waits `span`.
    fn pause(&self, span: Duration) {
        std::thread::sleep(span);
    }
    /// Now, epoch ms.
    fn now_ms(&self) -> i64 {
        juggler_core::model::Timestamp::now().millis()
    }
}

/// One launch's plan: the folder it refreshes, its Account, the profile and
/// the adapter that reads the app's usage history.
pub struct Planned {
    /// The folder (a core account row) whose reading is old.
    pub folder: String,
    /// Its Account (else the folder).
    pub account: String,
    /// The profile to open.
    pub place: KnownPlace,
    /// The tool's adapter.
    pub adapter: juggler_adapter::SharedAdapter,
}

/// How one launch ended: `refreshed`, `no_change` (quit at the cap),
/// `user_returned` (the user came back; quit at once), `not_started`
/// (refused, or never seen in `ps`).
pub type Outcome = &'static str;

fn launches() -> &'static Mutex<HashMap<String, (i64, Outcome)>> {
    static LAUNCHES: OnceLock<Mutex<HashMap<String, (i64, Outcome)>>> = OnceLock::new();
    LAUNCHES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// A launch is under way (one at a time).
static LAUNCHING: AtomicBool = AtomicBool::new(false);

/// Lets go of [`LAUNCHING`] however the launch's thread ends, a panic too.
struct Launching;

impl Drop for Launching {
    fn drop(&mut self) {
        LAUNCHING.store(false, Ordering::Release);
    }
}

/// The process a launch opened and watches now (its pid and start), for
/// [`before_exit`].
static OPEN: Mutex<Option<(u32, Option<i64>)>> = Mutex::new(None);

/// Forgets [`OPEN`] when the watch ends, however it ends.
struct Watched;

impl Drop for Watched {
    fn drop(&mut self) {
        if let Ok(mut open) = OPEN.lock() {
            *open = None;
        }
    }
}

/// The last launch for Account `account`: when, and how it ended.
#[must_use]
pub fn last(account: &str) -> Option<(i64, Outcome)> {
    launches().lock().ok()?.get(account).copied()
}

/// When the last launch for Account `account` started, kept with AI
/// Juggler's data or, newer, in memory.
fn launched_at(state: &Arc<AppState>, account: &str) -> Option<i64> {
    let kept = state.storage.lock().ok().and_then(|storage| {
        storage
            .app_settings()
            .get(&format!("{LAST_PREFIX}{account}"))
            .ok()
            .flatten()
            .and_then(|at| at.parse::<i64>().ok())
    });
    kept.max(last(account).map(|(at, _)| at))
}

/// Keeps that a launch for Account `account` started at `at`.
fn keep_launched(state: &Arc<AppState>, account: &str, at: i64) {
    let kept = state.storage.lock().map(|storage| {
        storage
            .app_settings()
            .set(&format!("{LAST_PREFIX}{account}"), &at.to_string())
    });
    if !matches!(kept, Ok(Ok(()))) {
        tracing::warn!("a launch for a usage reading couldn't be kept with AI Juggler's data");
    }
}

/// Whether it is on (D-197: on unless turned off).
#[must_use]
pub fn on(state: &Arc<AppState>) -> bool {
    state.storage.lock().is_ok_and(|storage| {
        storage
            .app_settings()
            .get(SETTING_KEY)
            .ok()
            .flatten()
            .is_none_or(|value| value != "off")
    })
}

/// AJ-E3876 (D-127 amended): why the switch can't act on this Mac, so it
/// is drawn disabled with its reason instead of as a choice that does
/// nothing. Only what lasts counts (no profile, every one kept alive),
/// never a passing state (the user here, a profile running now).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum AppLaunchBlock {
    /// No Claude app profile is one of the user's Apps: there is none to
    /// open (added in Settings › Desktop apps).
    NoProfile,
    /// Keep alive is on for every one: each stays open and reads its own
    /// usage, so none is closed to open.
    AllKeptAlive,
}

/// A profile this route may ever open (D-197, D-84): one of the user's
/// Apps (never an offer they haven't added), of a desktop app whose
/// adapter refreshes usage by being opened (`apps`), started by its own
/// folder.
fn a_profile(place: &KnownPlace, apps: &[String]) -> bool {
    place.users && place.given.is_some() && apps.contains(&place.app_id)
}

/// The desktop apps whose adapter refreshes its usage when opened.
fn refreshing_apps(state: &Arc<AppState>) -> Vec<String> {
    let registry = &state.registry;
    registry
        .ids()
        .iter()
        .filter_map(|id| registry.get(id))
        .filter(|adapter| adapter.limits_app_refreshes())
        .flat_map(|adapter| adapter.host_apps())
        .filter(|app| app.kind == juggler_adapter::live::HostKind::Desktop)
        .map(|app| app.id)
        .collect()
}

/// Why it can't act, of `places` and the `apps` that refresh by opening.
#[must_use]
pub fn blocked_by(places: &[KnownPlace], apps: &[String]) -> Option<AppLaunchBlock> {
    let mut profiles = places
        .iter()
        .filter(|place| a_profile(place, apps))
        .peekable();
    if profiles.peek().is_none() {
        return Some(AppLaunchBlock::NoProfile);
    }
    profiles
        .all(|place| place.keep_alive)
        .then_some(AppLaunchBlock::AllKeptAlive)
}

/// Why it can't act on this Mac now (`None`: it can).
#[must_use]
pub fn blocked(state: &Arc<AppState>) -> Option<AppLaunchBlock> {
    let places: Vec<KnownPlace> =
        crate::features::places::with_book(state, |book| book.places.values().cloned().collect())
            .unwrap_or_default();
    blocked_by(&places, &refreshing_apps(state))
}

/// Runs one launch to its end (on the caller's thread) and records it.
pub fn launch(
    state: &Arc<AppState>,
    plan: &Planned,
    hosts: &HostRegistry,
    mac: &dyn Watch,
) -> Outcome {
    keep_launched(state, &plan.account, mac.now_ms());
    let outcome = run(plan, hosts, mac, state);
    if let Ok(mut all) = launches().lock() {
        let before = all.insert(plan.account.clone(), (mac.now_ms(), outcome));
        if before.is_none_or(|(_, was)| was != outcome) {
            tracing::info!(outcome, "a launch while away for a usage reading");
        }
    }
    if outcome == "refreshed" {
        super::records::read_soon();
    }
    outcome
}

fn run(plan: &Planned, hosts: &HostRegistry, mac: &dyn Watch, state: &Arc<AppState>) -> Outcome {
    let Some(instance) = plan
        .place
        .instance_dir
        .clone()
        .or_else(|| plan.place.given.clone())
    else {
        return "not_started";
    };
    let before = plan.adapter.limits_app_reading_at(&instance);
    let launched = mac.now_ms();
    if crate::features::places::start::start_hidden(state, &plan.place, hosts, mac).is_err() {
        return "not_started";
    }
    let find = || mac.find(hosts, &plan.place.app_id, &instance, launched - 2_000);
    follow(mac, launched, find, || newer(plan, &instance, before))
}

/// Follows the launch made at `launched` (epoch ms) to its end, from the
/// first look: the app `find` looks for is watched until its reading comes
/// in (`arrived`), the user comes back, it ends, or [`CAP`] from the
/// launch. One not found by then, or by the user's return, is looked for
/// [`LATE`] more and quit when it shows, if it's [`ours`]; else (or never
/// found) it's left alone, and the log says so.
pub fn follow(
    mac: &dyn Watch,
    launched: i64,
    find: impl Fn() -> Option<(u32, Option<i64>)>,
    arrived: impl Fn() -> bool,
) -> Outcome {
    let cap = launched.saturating_add(ms(CAP));
    // Up to when every look found the user not back: due() found them
    // away right before the launch.
    let mut quiet = launched;
    let mut came_back = false;
    let mut late_until: Option<i64> = None;
    loop {
        let now = mac.now_ms();
        if !came_back {
            if back(mac.here()) {
                came_back = true;
            } else {
                quiet = now;
            }
        }
        if let Some((pid, start)) = find() {
            if !came_back && late_until.is_none() {
                return watch_until(mac, pid, start, cap, &arrived);
            }
            let outcome = if arrived() {
                "refreshed"
            } else if came_back {
                "user_returned"
            } else {
                "no_change"
            };
            match ours(start, launched, quiet) {
                Some(true) => quit(mac, pid, start),
                Some(false) => tracing::info!(
                    "the app found after a usage reading's launch started after you came back or long after the launch: left open"
                ),
                None => tracing::warn!(
                    "whether the app found after a usage reading's launch is the one it opened can't be told: left open"
                ),
            }
            return outcome;
        }
        if late_until.is_none() && (came_back || now >= cap) {
            late_until = Some(now.saturating_add(ms(LATE)));
        }
        if late_until.is_some_and(|until| now >= until) {
            tracing::warn!("the app opened for a usage reading never showed up: nothing was quit");
            return "not_started";
        }
        mac.pause(LOOK);
    }
}

/// Whether a process found late, started at `start` (epoch seconds, as
/// `ps` tells it), is the one the launch at `launched` opened: it started
/// close to the launch ([`CLOSE`]) and surely by `quiet`, up to when every
/// look found the user not back, so before they could have opened it
/// themselves. `None`: its start isn't known.
#[must_use]
pub fn ours(start: Option<i64>, launched: i64, quiet: i64) -> Option<bool> {
    let from = start?.checked_mul(1000)?;
    // Started within the second `ps` names.
    let by = from.saturating_add(1000);
    Some(by > launched - 2_000 && from <= launched.saturating_add(ms(CLOSE)) && by <= quiet)
}

/// Watches our process `pid` (started at `start`) until its reading comes
/// in (`arrived`), the user comes back, it ends, or `cap` (epoch ms);
/// quits it unless it ended by itself.
fn watch_until(
    mac: &dyn Watch,
    pid: u32,
    start: Option<i64>,
    cap: i64,
    arrived: &dyn Fn() -> bool,
) -> Outcome {
    if let Ok(mut open) = OPEN.lock() {
        *open = Some((pid, start));
    }
    let _watched = Watched;
    let end = |outcome: Outcome| {
        quit(mac, pid, start);
        outcome
    };
    loop {
        if back(mac.here()) {
            return end("user_returned");
        }
        // A read that failed says nothing: it's looked at again.
        if mac.lives(pid, start) == Some(false) {
            return if arrived() { "refreshed" } else { "no_change" };
        }
        if arrived() {
            return end("refreshed");
        }
        if mac.now_ms() >= cap {
            return end("no_change");
        }
        mac.pause(LOOK);
    }
}

/// Quits our process `pid` (started at `start`) and checks that it ended:
/// one that didn't is asked once more, and each miss is logged. A read
/// that failed is never taken as ended: it's read again, and one that
/// still can't tell by [`ENDS`] isn't asked to quit, and says so.
fn quit(mac: &dyn Watch, pid: u32, start: Option<i64>) {
    for attempt in 1..=2 {
        match known(mac, pid, start) {
            Some(true) => {}
            Some(false) => return,
            None => {
                tracing::warn!(
                    attempt,
                    "couldn't tell whether the app opened for a usage reading still runs, so it wasn't asked to quit"
                );
                return;
            }
        }
        let asked = mac.quit(pid);
        let until = mac.now_ms().saturating_add(ms(ENDS));
        let ended = loop {
            if mac.lives(pid, start) == Some(false) {
                break true;
            }
            if mac.now_ms() >= until {
                break false;
            }
            mac.pause(LOOK);
        };
        if ended {
            if attempt > 1 {
                tracing::info!("the app opened for a usage reading quit when asked again");
            }
            return;
        }
        match asked {
            Ok(()) => tracing::warn!(
                attempt,
                "the app opened for a usage reading was still running after it was asked to quit"
            ),
            Err(error) => tracing::warn!(
                attempt,
                %error,
                "the app opened for a usage reading didn't quit when asked"
            ),
        }
    }
}

/// Whether our process `pid` (started at `start`) still runs, read again
/// while a read fails, for up to [`ENDS`]; `None`: still not known.
fn known(mac: &dyn Watch, pid: u32, start: Option<i64>) -> Option<bool> {
    let until = mac.now_ms().saturating_add(ms(ENDS));
    loop {
        let lives = mac.lives(pid, start);
        if lives.is_some() || mac.now_ms() >= until {
            return lives;
        }
        mac.pause(LOOK);
    }
}

/// AI Juggler quitting: the app a launch opened and watches now is quit
/// first, by the same rule ([`quit`]). After a crash nothing runs here,
/// and it's left alone.
pub fn before_exit(state: &Arc<AppState>) {
    let open = OPEN.lock().ok().and_then(|open| *open);
    let mac = System {
        state: Arc::clone(state),
    };
    quit_open(&mac, open);
}

/// Quits the app a launch opened and watches now (`open`: its pid and
/// start) on `mac`, by [`quit`]'s rule; with nothing open, nothing is done.
fn quit_open(mac: &dyn Watch, open: Option<(u32, Option<i64>)>) {
    if let Some((pid, start)) = open {
        quit(mac, pid, start);
    }
}

fn newer(plan: &Planned, instance: &Path, before: Option<i64>) -> bool {
    plan.adapter
        .limits_app_reading_at(instance)
        .is_some_and(|after| before.is_none_or(|before| after > before))
}

/// The launch due now, if any: a folder whose own usage command can't
/// measure (`signed_out`), turned on, whose Account's freshest reading is
/// older than the probe's cadence and that wasn't launched for in
/// [`EVERY_MS`], the stalest first; through a profile of the tool's
/// desktop app on that folder that doesn't run, Keep alive is off for, and
/// that the app starts by its own folder. Only while the user is away;
/// nothing on low battery or with the lid closed.
pub fn due(
    state: &Arc<AppState>,
    folders: &[super::probe::Weighed],
    now_ms: i64,
    hosts: &HostRegistry,
    mac: &dyn Watch,
) -> Option<Planned> {
    let key = super::probe::Weighed::key;
    let freshest = super::probe::freshest(folders);
    let older = |at: Option<i64>, span: i64| at.is_none_or(|at| now_ms.saturating_sub(at) >= span);
    let mut candidates: Vec<(i64, &super::probe::Weighed)> = folders
        .iter()
        .filter(|f| f.on && super::probe::outcome_of(&f.id) == Some("signed_out"))
        .filter(|f| older(launched_at(state, &key(f)), EVERY_MS))
        .filter_map(|f| {
            let at = freshest.get(&key(f)).copied().flatten();
            older(at, super::probe::EVERY_MS).then_some((at.unwrap_or(i64::MIN), f))
        })
        .collect();
    if candidates.is_empty() || !may_start_now(mac) {
        return None;
    }
    candidates.sort_by_key(|(at, _)| *at);
    let places: Vec<KnownPlace> =
        crate::features::places::with_book(state, |book| book.places.values().cloned().collect())
            .ok()?;
    candidates.into_iter().find_map(|(_, folder)| {
        let account = state
            .storage
            .lock()
            .ok()?
            .accounts()
            .get(&juggler_core::model::AccountId::new(folder.id.clone()))
            .ok()?;
        let adapter = state.registry.get(&account.harness)?;
        if !adapter.limits_app_refreshes() {
            return None;
        }
        let apps: Vec<String> = adapter
            .host_apps()
            .into_iter()
            .filter(|app| app.kind == juggler_adapter::live::HostKind::Desktop)
            .map(|app| app.id)
            .collect();
        let place = places.iter().find(|place| {
            a_profile(place, &apps)
                && dev_lab_allows(place)
                && !place.keep_alive
                && crate::features::places::tool_folder(state, place).as_deref()
                    == Some(account.state_dir.as_path())
                && place
                    .instance_dir
                    .as_deref()
                    .or(place.given.as_deref())
                    // Not known is never "not running".
                    .is_some_and(|instance| mac.runs(hosts, &place.app_id, instance) == Some(false))
        })?;
        Some(Planned {
            folder: folder.id.clone(),
            account: key(folder),
            place: place.clone(),
            adapter,
        })
    })
}

/// Whether a launch may start now: the Mac allows it (no low battery, the
/// lid open) and the user is away; can't tell is here ([`away`]).
fn may_start_now(mac: &dyn Watch) -> bool {
    mac.not_now().is_none() && away(mac.here())
}

/// D-197's lab guard (as D-196's for the progress note): a Dev-identity
/// build (AI Juggler Dev, debug or release-mode, on the real HOME beside
/// the installed Nightly) opens only the profiles named in
/// `AIJ_USAGE_LAB_APPS` (App ids, `app:claude-app:<folder>`), and with no
/// list none, so a Dev walk never opens the user's own Claude app
/// profiles while they're away. Nightly, Beta and Stable builds compile
/// none of it (the runtime guardrails test holds it).
#[cfg(aij_dev_identity)]
fn dev_lab_allows(place: &crate::features::places::book::KnownPlace) -> bool {
    let id = crate::features::places::book::place_id(&place.app_id, place.instance_dir.as_deref());
    // A unit test names its lab's profiles itself, on its own thread, and
    // never through the environment.
    #[cfg(test)]
    let list = tests::lab_list();
    #[cfg(not(test))]
    let list = std::env::var("AIJ_USAGE_LAB_APPS").ok();
    crate::features::reports::notes::dev_lab::allows_in(list.as_deref(), Some(id.as_str()))
}

/// A shipped edition's build: every profile the rules allow.
#[cfg(not(aij_dev_identity))]
const fn dev_lab_allows(_place: &crate::features::places::book::KnownPlace) -> bool {
    true
}

/// The cadence's turn (the probe's pass, when no probe run is due): the
/// launch [`due`] names, on its own thread, one at a time.
pub(crate) fn tick(state: &Arc<AppState>, folders: &[super::probe::Weighed], now_ms: i64) {
    let mac = Arc::new(System {
        state: Arc::clone(state),
    });
    tick_on(
        state,
        folders,
        now_ms,
        HostRegistry::of(&state.registry),
        mac,
    );
}

/// [`tick`] on the Mac `mac` (the tests' scripted one).
fn tick_on<M: Watch + 'static>(
    state: &Arc<AppState>,
    folders: &[super::probe::Weighed],
    now_ms: i64,
    hosts: HostRegistry,
    mac: Arc<M>,
) {
    if !on(state) || LAUNCHING.load(Ordering::Acquire) {
        return;
    }
    let Some(plan) = due(state, folders, now_ms, &hosts, mac.as_ref()) else {
        return;
    };
    LAUNCHING.store(true, Ordering::Release);
    let state = Arc::clone(state);
    std::thread::spawn(move || {
        let _launching = Launching;
        launch(&state, &plan, &hosts, mac.as_ref());
    });
}

/// The real Mac.
struct System {
    state: Arc<AppState>,
}

impl Starter for System {
    fn trusted(&self, exe: &Path) -> Result<(), String> {
        crate::features::places::start::System.trusted(exe)
    }
    fn start(&self, launch: &crate::features::places::start::Launch) -> Result<(), String> {
        crate::features::places::start::System.start(launch)
    }
    fn detached(&self, pid: u32, start: Option<i64>) -> bool {
        crate::features::places::start::System.detached(pid, start)
    }
    fn quit(&self, pid: u32) -> Result<(), String> {
        crate::features::places::start::System.quit(pid)
    }
    fn alive(&self, pid: u32, start: Option<i64>) -> bool {
        crate::features::places::start::System.alive(pid, start)
    }
}

impl Watch for System {
    fn not_now(&self) -> Option<&'static str> {
        let battery_low = self
            .state
            .machine
            .lock()
            .ok()
            .and_then(|watch| watch.sampler.snapshot().power)
            .map(|power| power.battery_low);
        if let Some(why) = battery_not_now(battery_low) {
            return Some(why);
        }
        if lid_closed() {
            return Some("the lid is closed");
        }
        None
    }
    fn here(&self) -> Option<Here> {
        Some(Here {
            locked: crate::focus::screen_locked().ok()?,
            idle_ms: crate::features::notifications::presence::idle_ms()?,
        })
    }
    fn find(
        &self,
        hosts: &HostRegistry,
        app_id: &str,
        instance: &Path,
        since_ms: i64,
    ) -> Option<(u32, Option<i64>)> {
        let home = juggler_platform::user::home()?;
        let table = crate::features::conversations::procs::table();
        crate::features::conversations::places::running_apps(&table, hosts, &home)
            .into_iter()
            .find(|app| {
                app.runs(app_id, Some(instance))
                    && app
                        .start
                        .is_some_and(|start| start.saturating_mul(1000) >= since_ms)
            })
            .map(|app| (app.pid, app.start))
    }
    fn runs(&self, hosts: &HostRegistry, app_id: &str, instance: &Path) -> Option<bool> {
        let home = juggler_platform::user::home()?;
        let table = crate::features::conversations::procs::table();
        // A listing without this app in it failed: no look at what runs.
        if !crate::features::conversations::procs::sees(&table, std::process::id()) {
            return None;
        }
        Some(
            crate::features::conversations::places::running_apps(&table, hosts, &home)
                .iter()
                .any(|app| app.runs(app_id, Some(instance))),
        )
    }
    fn lives(&self, pid: u32, start: Option<i64>) -> Option<bool> {
        use crate::features::processes::stop::{Seen, read_now};
        match read_now(pid) {
            Seen::Running(now) => {
                Some(!now.zombie && juggler_adapter::live::same_start(start, Some(now.start_time)))
            }
            Seen::Gone => Some(false),
            Seen::Unread => None,
        }
    }
}

/// Why the battery says not now: the low-battery warning shows, or the
/// battery can't be read (`battery_low` is `None`: not sampled yet), which
/// counts as low.
fn battery_not_now(battery_low: Option<bool>) -> Option<&'static str> {
    match battery_low {
        Some(false) => None,
        Some(true) => Some("the battery is low"),
        None => Some("the battery can't be read"),
    }
}

/// Whether the Mac's lid is closed (`ioreg`'s `AppleClamshellState`);
/// can't tell counts as closed.
fn lid_closed() -> bool {
    let out = juggler_adapter::process::helper("/usr/sbin/ioreg")
        .args(["-r", "-k", "AppleClamshellState", "-d", "1"])
        .output();
    match out {
        Ok(out) => lid_says_closed(Some((
            out.status.success(),
            &String::from_utf8_lossy(&out.stdout),
        ))),
        Err(_) => lid_says_closed(None),
    }
}

/// Whether `ioreg`'s read (whether it succeeded, and its listing) says the
/// lid is closed: one that didn't run (`None`) or failed can't tell, and
/// counts as closed.
fn lid_says_closed(read: Option<(bool, &str)>) -> bool {
    match read {
        Some((true, listing)) => clamshell_closed(listing),
        _ => true,
    }
}

/// `true` when `ioreg`'s listing says `"AppleClamshellState" = Yes`.
#[must_use]
pub fn clamshell_closed(listing: &str) -> bool {
    listing
        .lines()
        .any(|line| line.contains("\"AppleClamshellState\"") && line.trim_end().ends_with("Yes"))
}

#[cfg(test)]
#[path = "app_launch_tests.rs"]
mod tests;
