//! 0.5.9 (D-197, the second route): a brief hidden launch of a closed
//! desktop-app profile, so the app fetches its plan usage itself and its
//! reading comes in where AI Juggler already reads the app's meter. For a
//! profile whose folder's own usage command can't measure (`signed_out`:
//! a profile used only through the Claude app keeps a CLI sign-in that ends
//! about a month on, D-181), this is the only route to a fresh reading.
//!
//! Its guardrails (the maintainer's ruling):
//! 1. Hidden and behind (`open -n -g -j`), through the one launcher every
//!    door uses (`places::start`), so the profile keeps its account. Our
//!    process is found by `ps` (the app's main program, with that profile's
//!    folder, started after the launch). If it shows itself without being
//!    brought forward, it is quit at once and recorded (`window_shown`).
//! 2. Only that process is quit: when the reading arrives, or at [`CAP`].
//!    An app that comes forward is quit as well (`came_forward`): its own
//!    activation can't be told from the user's click (the Claude app
//!    activates itself on launch, the lab found), so nothing is ever left
//!    in front. Handing it over to a user who opens it meanwhile waits for
//!    a way to tell the two apart.
//!
//! No tool offers this route today: the Claude app, the one it was ruled
//! for, shows its window and comes forward when opened, whatever `open`
//! asks (D-197's lab, 2026-12-11).
//! 3. Never for a profile that runs, that Keep alive is on for, or that a
//!    move holds; never on low battery, with the lid closed or the screen
//!    locked.
//! 4. At most every [`EVERY_MS`] per Account, one launch at a time, and only
//!    when the Account's freshest reading is older than the probe's cadence.
//! 5. Nothing is read but the app's usage history (the adapter's
//!    `limits_app_reading_at`): never a sign-in, a cookie, or another
//!    process's environment (D-37).
//! 6. On unless turned off in Settings › Accounts (`SETTING_KEY`). It causes
//!    no macOS prompt: starting an app the user already opened asks nothing
//!    (`open_app` refuses one never opened, AJ-E1547), and the checks read
//!    `ps`, `ioreg` and the app's own running state.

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
/// A launch is quit after this, reading or not.
pub const CAP: Duration = Duration::from_secs(30);
/// How long the launched app has to show up in `ps`.
const FIND: Duration = Duration::from_secs(10);
/// Between two looks.
const LOOK: Duration = Duration::from_millis(500);

/// How the app looks now: hidden (as launched) and in front (the user
/// brought it forward).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    /// Still hidden.
    pub hidden: bool,
    /// The frontmost app.
    pub active: bool,
}

/// What a launch needs from the Mac beyond starting and quitting (a seam:
/// the tests script it).
pub trait Watch: Starter {
    /// Why not now (low battery, lid closed, screen locked), if so.
    fn not_now(&self) -> Option<&'static str>;
    /// The app `app_id` running on `instance` that started at or after
    /// `since_ms`: its pid and start (by `ps`).
    fn find(
        &self,
        hosts: &HostRegistry,
        app_id: &str,
        instance: &Path,
        since_ms: i64,
    ) -> Option<(u32, Option<i64>)>;
    /// Whether the app `app_id` runs on `instance` now (any process).
    fn runs(&self, hosts: &HostRegistry, app_id: &str, instance: &Path) -> bool;
    /// How process `pid` looks now; `None` when it can't be told.
    fn seen(&self, pid: u32) -> Option<Seen>;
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
/// `window_shown` (it showed itself; quit at once, and a test fails),
/// `came_forward` (it came to the front; quit at once, and a test fails),
/// `not_started` (refused, or never seen in `ps`).
pub type Outcome = &'static str;

fn launches() -> &'static Mutex<HashMap<String, (i64, Outcome)>> {
    static LAUNCHES: OnceLock<Mutex<HashMap<String, (i64, Outcome)>>> = OnceLock::new();
    LAUNCHES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// A launch is under way (one at a time).
static LAUNCHING: AtomicBool = AtomicBool::new(false);

/// The last launch for Account `account`: when, and how it ended.
#[must_use]
pub fn last(account: &str) -> Option<(i64, Outcome)> {
    launches().lock().ok()?.get(account).copied()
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

/// Runs one launch to its end (on the caller's thread) and records it.
pub fn launch(
    state: &Arc<AppState>,
    plan: &Planned,
    hosts: &HostRegistry,
    mac: &dyn Watch,
) -> Outcome {
    let outcome = run(plan, hosts, mac, state);
    if let Ok(mut all) = launches().lock() {
        let before = all.insert(plan.account.clone(), (mac.now_ms(), outcome));
        if before.is_none_or(|(_, was)| was != outcome) {
            tracing::info!(outcome, "hidden launch for a usage reading");
        }
    }
    if matches!(outcome, "window_shown" | "came_forward") {
        tracing::warn!(
            outcome,
            "a hidden launch for a usage reading showed itself; it was quit"
        );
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
    let since = mac.now_ms();
    if crate::features::places::start::start_hidden(state, &plan.place, hosts, mac).is_err() {
        return "not_started";
    }
    let mut waited = Duration::ZERO;
    let found = loop {
        if let Some(found) = mac.find(hosts, &plan.place.app_id, &instance, since - 2_000) {
            break found;
        }
        if waited >= FIND {
            return "not_started";
        }
        mac.pause(LOOK);
        waited += LOOK;
    };
    let (pid, start) = found;
    watch(mac, pid, start, || newer(plan, &instance, before))
}

/// Watches our process `pid` (started at `start`) until its reading comes
/// in (`arrived`), it comes forward or shows itself, it ends, or [`CAP`];
/// quits it unless it ended by itself.
pub fn watch(mac: &dyn Watch, pid: u32, start: Option<i64>, arrived: impl Fn() -> bool) -> Outcome {
    let quit = |outcome: Outcome| {
        if mac.alive(pid, start) {
            let _ = mac.quit(pid);
        }
        outcome
    };
    let mut waited = Duration::ZERO;
    loop {
        if let Some(seen) = mac.seen(pid) {
            if seen.active {
                return quit("came_forward");
            }
            if !seen.hidden {
                return quit("window_shown");
            }
        }
        if !mac.alive(pid, start) {
            return if arrived() { "refreshed" } else { "no_change" };
        }
        if arrived() {
            return quit("refreshed");
        }
        if waited >= CAP {
            return quit("no_change");
        }
        mac.pause(LOOK);
        waited += LOOK;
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
/// that the app starts by its own folder. Nothing on low battery, with the
/// lid closed or the screen locked.
pub fn due(
    state: &Arc<AppState>,
    folders: &[super::probe::Weighed],
    now_ms: i64,
    hosts: &HostRegistry,
    mac: &dyn Watch,
) -> Option<Planned> {
    let key = |f: &super::probe::Weighed| f.account.clone().unwrap_or_else(|| f.id.clone());
    let mut freshest: HashMap<String, Option<i64>> = HashMap::new();
    for folder in folders {
        let slot = freshest.entry(key(folder)).or_insert(None);
        *slot = (*slot).max(folder.newest_ms);
    }
    let older = |at: Option<i64>, span: i64| at.is_none_or(|at| now_ms.saturating_sub(at) >= span);
    let mut candidates: Vec<(i64, &super::probe::Weighed)> = folders
        .iter()
        .filter(|f| f.on && super::probe::outcome_of(&f.id) == Some("signed_out"))
        .filter(|f| older(last(&key(f)).map(|(at, _)| at), EVERY_MS))
        .filter_map(|f| {
            let at = freshest.get(&key(f)).copied().flatten();
            older(at, super::probe::EVERY_MS).then_some((at.unwrap_or(i64::MIN), f))
        })
        .collect();
    if candidates.is_empty() || mac.not_now().is_some() {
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
            apps.contains(&place.app_id)
                && place.given.is_some()
                && !place.keep_alive
                && crate::features::places::tool_folder(state, place).as_deref()
                    == Some(account.state_dir.as_path())
                && place
                    .instance_dir
                    .as_deref()
                    .or(place.given.as_deref())
                    .is_some_and(|instance| !mac.runs(hosts, &place.app_id, instance))
        })?;
        Some(Planned {
            folder: folder.id.clone(),
            account: key(folder),
            place: place.clone(),
            adapter,
        })
    })
}

/// The cadence's turn (the probe's pass, when no probe run is due): the
/// launch [`due`] names, on its own thread, one at a time.
pub(crate) fn tick(state: &Arc<AppState>, folders: &[super::probe::Weighed], now_ms: i64) {
    if !on(state) || LAUNCHING.load(Ordering::Acquire) {
        return;
    }
    let hosts = HostRegistry::of(&state.registry);
    let mac = System {
        state: Arc::clone(state),
    };
    let Some(plan) = due(state, folders, now_ms, &hosts, &mac) else {
        return;
    };
    LAUNCHING.store(true, Ordering::Release);
    let state = Arc::clone(state);
    std::thread::spawn(move || {
        launch(&state, &plan, &hosts, &mac);
        LAUNCHING.store(false, Ordering::Release);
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
        if crate::features::schedule::idle::facts(&self.state).battery_low {
            return Some("the battery is low");
        }
        if lid_closed() {
            return Some("the lid is closed");
        }
        // Can't tell counts as locked: never launch on a guess.
        if crate::focus::screen_locked().unwrap_or(true) {
            return Some("the screen is locked");
        }
        None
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
    fn runs(&self, hosts: &HostRegistry, app_id: &str, instance: &Path) -> bool {
        let Some(home) = juggler_platform::user::home() else {
            return true;
        };
        let table = crate::features::conversations::procs::table();
        crate::features::conversations::places::running_apps(&table, hosts, &home)
            .iter()
            .any(|app| app.runs(app_id, Some(instance)))
    }
    fn seen(&self, pid: u32) -> Option<Seen> {
        #[cfg(target_os = "macos")]
        {
            let pid = i32::try_from(pid).ok()?;
            let app =
                objc2_app_kit::NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?;
            Some(Seen {
                hidden: app.isHidden(),
                active: app.isActive(),
            })
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = pid;
            None
        }
    }
}

/// Whether the Mac's lid is closed (`ioreg`'s `AppleClamshellState`);
/// can't tell counts as closed.
fn lid_closed() -> bool {
    let Ok(out) = juggler_adapter::process::helper("/usr/sbin/ioreg")
        .args(["-r", "-k", "AppleClamshellState", "-d", "1"])
        .output()
    else {
        return true;
    };
    clamshell_closed(&String::from_utf8_lossy(&out.stdout))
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
