//! 0.3.5: a switch continues where the user picks, in the desktop app or
//! in a terminal: "Desktop" or "CLI".
//!
//! Desktop hands the session to the App the user picked in the switch
//! list, by its place id (AJ-E2317: never one found from the account; two
//! profiles on one account are each pickable),
//! the way Claude Code's own `--desktop` and the user's own launcher do:
//! the app takes a session of its tool by a link
//! ([`HostApp::handoff_link`](juggler_adapter::live::HostApp::handoff_link)),
//! reading it from the profile's tool folder, where the switch put it. The
//! link goes to that profile's own process, never to the app at large
//! (macOS hands an app's links to whichever instance it picks, and with
//! one instance per profile that can be another account's). A profile that
//! isn't running is started first, on its tool folder. The switch says
//! "switched" only once the profile recorded the session
//! ([`HostApp::handoff_record`](juggler_adapter::live::HostApp::handoff_record)).
//!
//! A profile that's running is never started a second time: a second
//! process on one profile folder doesn't hand anything over (the walk of
//! 2026-11-02 found the running one only came forward) and two processes
//! on one folder put its data at risk. 0.3.8: nor is one that runs on but
//! lost its window when the system restarted the display; the switch says so,
//! and Open offers the restart.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::book::KnownPlace;
use super::{named, running_now, start, with_book};
use crate::features::conversations::goto;
use crate::features::conversations::places::HostRegistry;
use crate::state::AppState;

/// Where a switch can continue (the confirm step's two choices).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct DestinationsInfo {
    /// `desktop` or `cli`: where the source ran, so the usual choice is
    /// to stay there.
    pub suggested: String,
    /// The target account's profile of a desktop app that takes its
    /// sessions, when AI Juggler knows one.
    pub desktop: Option<DesktopDestinationInfo>,
    /// Why Desktop can't be picked, in words, when there's none.
    pub desktop_why_not: Option<String>,
    /// Why CLI can't be picked, in words: the target signs in through its
    /// desktop app (a Claude app profile used in its Code tab), and the
    /// tool in a terminal there isn't signed in (0.4: never ask for a
    /// terminal sign-in to switch into an app that's signed in).
    pub cli_why_not: Option<String>,
}

/// The desktop profile a switch can continue in.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct DesktopDestinationInfo {
    /// The remembered place's id.
    pub place_id: String,
    /// Its name on screen ("Claude app · Work Max").
    pub name: String,
    /// The app's registry id (its icon).
    pub app_id: String,
    /// Running now; when not, the switch starts it.
    pub running: bool,
}

/// The two choices for a switch to `account` (its id and label) of a
/// session that `ran_in_desktop`, Desktop being the App the user picked in
/// the switch list (`picked`, its place id).
#[must_use]
pub fn destinations(
    state: &Arc<AppState>,
    account: &str,
    label: &str,
    ran_in_desktop: bool,
    terminal_signed_in: bool,
    picked: Option<&str>,
) -> DestinationsInfo {
    let apps = apps_on(state, account);
    let many = apps.len() > 1;
    let desktop = picked_app(apps, picked).map(|(id, place)| DesktopDestinationInfo {
        running: running_now(state, &id).is_some(),
        name: named(state, &place),
        app_id: place.app_id.clone(),
        place_id: id,
    });
    let desktop_why_not = desktop.is_none().then(|| match picked {
        Some(_) => {
            format!("The app you picked isn't on {label} any more: pick again from the list.")
        }
        None if many => format!(
            "{label} has more than one desktop app: pick the one to continue in from the list."
        ),
        None => why_no_desktop(state, account, label),
    });
    // 0.4: signed in through its app and not in a terminal: CLI says why
    // not, and the confirm step picks Desktop (`suggested` stays where the
    // original ran, its "Same as the original").
    let cli_why_not = desktop
        .as_ref()
        .filter(|_| !terminal_signed_in)
        .map(|desktop| cli_not_signed_in(label, &desktop.name));
    DestinationsInfo {
        suggested: if ran_in_desktop && desktop.is_some() {
            "desktop"
        } else {
            "cli"
        }
        .to_owned(),
        desktop,
        desktop_why_not,
        cli_why_not,
    }
}

/// 0.4: why a terminal can't take a switch into `label`, which signs in
/// through `app` (its desktop profile, "Claude app · Work Max").
#[must_use]
pub fn cli_not_signed_in(label: &str, app: &str) -> String {
    format!(
        "{label} signs in through {app}, and the tool in a terminal here isn't signed in: continue in {app}, where it is."
    )
}

/// 0.4: whether `account` (a config folder) signs in through a desktop
/// app profile AI Juggler knows (a Claude app profile used in its Code
/// tab), so its tool in a terminal not being signed in doesn't hold it
/// back: a switch continues in that profile.
#[must_use]
pub fn signs_in_through_app(state: &Arc<AppState>, account: &str) -> bool {
    !apps_on(state, account).is_empty()
}

/// 0.4: every folder [`signs_in_through_app`] says yes to, at once, for a
/// list (the ranking reads it before it locks storage: the book loads
/// from storage, so asking under that lock would wait on itself).
#[must_use]
pub fn folders_signed_in_through_apps(state: &Arc<AppState>) -> std::collections::BTreeSet<String> {
    let hosts = HostRegistry::of(&state.registry);
    with_book(state, |book| {
        book.places
            .values()
            .filter(|place| {
                hosts.by_id(&place.app_id).is_some_and(|host| {
                    host.handoff_link.is_some() && host.handoff_record.is_some()
                })
            })
            .filter_map(|place| place.account_id.clone())
            .collect()
    })
    .unwrap_or_default()
}

/// Why `account` has no Desktop: its app can't take a session (`ChatGPT`
/// today), or AI Juggler hasn't seen a profile of an app that can.
fn why_no_desktop(state: &Arc<AppState>, account: &str, label: &str) -> String {
    let hosts = HostRegistry::of(&state.registry);
    let app = with_book(state, |book| {
        book.places
            .values()
            .filter(|place| place.account_id.as_deref() == Some(account))
            .find_map(|place| hosts.by_id(&place.app_id))
            .map(|host| host.shown_name().to_owned())
    })
    .ok()
    .flatten();
    app.map_or_else(
        || format!("No desktop app profile on {label} yet. Open a session on it in the app once, and Desktop is offered here."),
        |app| format!("{app} can't pick up a switched session yet."),
    )
}

/// The remembered profiles on `account` of an app that takes sessions,
/// each a desktop App the switch list offers on a row of its own. Listed,
/// never one picked from the account (AJ-E2317).
pub(crate) fn apps_on(state: &Arc<AppState>, account: &str) -> Vec<(String, KnownPlace)> {
    super::places_on(state, account, |_, host| {
        host.handoff_link.is_some() && host.handoff_record.is_some()
    })
    .unwrap_or_default()
}

/// AJ-E2317: the App a Copy hand-off continues in: the one the user picked
/// in the switch list, by its place id (it must still be one of the
/// account's `apps`). With no pick (a caller that carries none), only an
/// account's sole App: two are never chosen between.
fn picked_app(
    mut apps: Vec<(String, KnownPlace)>,
    picked: Option<&str>,
) -> Option<(String, KnownPlace)> {
    match picked {
        Some(picked) => apps.into_iter().find(|(id, _)| id == picked),
        None if apps.len() == 1 => apps.pop(),
        None => None,
    }
}

/// A profile's main process, as found now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Running {
    /// Its pid.
    pub pid: u32,
    /// 0.3.8: it runs on but lost its window when macOS restarted its
    /// display: it takes no link, and a second process beside it is
    /// never started.
    pub lost: bool,
}

/// What a hand-off needs from the system (a seam: the tests script it).
pub trait System: Send + Sync {
    /// The profile's main process, when it runs.
    fn running(&self, state: &Arc<AppState>, place_id: &str) -> Option<Running>;
    /// Starts the profile on its tool folder.
    ///
    /// # Errors
    ///
    /// Why it didn't start, in words.
    fn start(&self, state: &Arc<AppState>, place: &KnownPlace) -> Result<(), String>;
    /// Sends `link` to process `pid` alone, a process of the App `app`
    /// (the host registry's id: our sheet before the system's names it,
    /// 0.5.4 H30).
    ///
    /// # Errors
    ///
    /// Why it couldn't, in words.
    fn send(&self, app: &str, pid: u32, link: &str) -> Result<(), String>;
}

/// The real system.
#[derive(Clone, Copy, Debug, Default)]
pub struct Real;

impl System for Real {
    fn running(&self, state: &Arc<AppState>, place_id: &str) -> Option<Running> {
        running_now(state, place_id).map(|(pid, start)| Running {
            pid,
            lost: juggler_platform::apps::detached(pid, start),
        })
    }

    fn start(&self, state: &Arc<AppState>, place: &KnownPlace) -> Result<(), String> {
        let hosts = HostRegistry::of(&state.registry);
        super::start_place(state, place, &hosts, &start::System, false)
    }

    /// AJ-E1548: through AJ-E1547's gate, at the user's click: our sheet
    /// first for an entry not primed, naming the App (0.5.4 H30); Not now
    /// sends nothing.
    fn send(&self, app: &str, pid: u32, link: &str) -> Result<(), String> {
        use juggler_platform::os_prompt::Gated;
        match crate::os_prompts::send_app_link(app, pid, link) {
            Gated::Called { value, .. } => value.map_err(|error| error.to_string()),
            Gated::NotNow | Gated::Waiting => Err(NOT_SENT.to_owned()),
        }
    }
}

/// A link the user chose not to let AI Juggler send yet.
const NOT_SENT: &str = "not sent: AI Juggler may not send links to apps yet";

/// How long a hand-off waits: for a started profile to come up, and for
/// the profile to record the session.
#[derive(Clone, Copy, Debug)]
pub struct Waits {
    /// For the profile's process after starting it.
    pub start: Duration,
    /// For the profile's record of the session.
    pub arrive: Duration,
    /// 0.4.1 (the rc12 walk: S-F5 on a profile started under load): how
    /// long one link is given before it's sent again. An app just started
    /// can miss a link sent before it's ready for links; the same link
    /// again is harmless (the session's record is named by its id, so
    /// it's never taken twice).
    pub resend: Duration,
    /// Between looks.
    pub every: Duration,
}

impl Default for Waits {
    fn default() -> Self {
        Self {
            start: Duration::from_secs(20),
            arrive: Duration::from_secs(30),
            resend: Duration::from_secs(5),
            every: Duration::from_millis(250),
        }
    }
}

/// Hands session `session_id` (in the profile's tool folder already) to
/// profile `place_id`: its process, started first when it isn't running.
/// Returns that process once the profile recorded the session.
///
/// # Errors
///
/// In words: the profile isn't remembered or takes no sessions, it didn't
/// start, the link couldn't be sent, or the profile didn't record it.
pub fn hand_off(
    state: &Arc<AppState>,
    place_id: &str,
    session_id: &str,
    system: &dyn System,
    waits: Waits,
) -> Result<u32, String> {
    let place = with_book(state, |book| book.places.get(place_id).cloned())
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "AI Juggler doesn't remember that app profile any more".to_owned())?;
    let name = named(state, &place);
    let hosts = HostRegistry::of(&state.registry);
    let host = hosts
        .by_id(&place.app_id)
        .ok_or_else(|| format!("AI Juggler doesn't know {name} any more"))?;
    let link = host
        .handoff_link_for(session_id)
        .ok_or_else(|| format!("{name} can't take a session from AI Juggler"))?;
    let records = match (&place.instance_dir, &host.handoff_record) {
        (Some(dir), Some(record)) => dir.join(record),
        _ => return Err(format!("{name} can't take a session from AI Juggler")),
    };
    let pid = match system.running(state, place_id) {
        Some(Running { lost: true, .. }) => return Err(lost(&name)),
        Some(Running { pid, .. }) => pid,
        None => {
            system.start(state, &place)?;
            wait_for(waits.start, waits.every, || {
                system
                    .running(state, place_id)
                    .filter(|running| !running.lost)
                    .map(|running| running.pid)
            })
            .ok_or_else(|| format!("{name} didn't finish starting"))?
        }
    };
    let app = place.app_id.as_str();
    send_until_taken(system, (app, pid), &link, &name, waits, || {
        taken(&records, session_id)
    })?;
    Ok(pid)
}

/// Sends `link` to process `pid` of the App `app`, and again every
/// `waits.resend` while the profile hasn't recorded the session (`taken`),
/// for at most `waits.arrive`.
fn send_until_taken(
    system: &dyn System,
    (app, pid): (&str, u32),
    link: &str,
    name: &str,
    waits: Waits,
    taken: impl Fn() -> bool,
) -> Result<(), String> {
    let until = Instant::now() + waits.arrive;
    loop {
        system
            .send(app, pid, link)
            .map_err(|why| format!("Couldn't hand it to {name}: {why}"))?;
        let left = until.saturating_duration_since(Instant::now());
        if wait_for(waits.resend.min(left), waits.every, || {
            taken().then_some(())
        })
        .is_some()
        {
            return Ok(());
        }
        if Instant::now() >= until {
            return Err(format!(
                "{name} got the session but hasn't opened it yet: look at its window"
            ));
        }
    }
}

/// The switch's words for a profile that lost its window: what happened,
/// and where its restart is.
fn lost(name: &str) -> String {
    format!(
        "{}. Restart it from Home or Settings › Desktop apps, then switch again",
        goto::lost_happened(name)
    )
}

/// Looks every `every` until `look` finds it, for at most `limit`.
pub(crate) fn wait_for<T>(
    limit: Duration,
    every: Duration,
    mut look: impl FnMut() -> Option<T>,
) -> Option<T> {
    let until = Instant::now() + limit;
    loop {
        if let Some(found) = look() {
            return Some(found);
        }
        if Instant::now() >= until {
            return None;
        }
        std::thread::sleep(every);
    }
}

/// The most folders looked into, and how deep, for a profile's record.
const LOOK_MOST: usize = 2_000;
const LOOK_DEPTH: usize = 4;

/// Whether the profile recorded session `id`: a `local_{id}.json` below
/// `records`. Only names are read, links are never followed, and the
/// walk is bounded.
pub(crate) fn taken(records: &Path, id: &str) -> bool {
    let wanted = format!("local_{id}.json");
    let mut folders: Vec<(PathBuf, usize)> = vec![(records.to_path_buf(), 0)];
    let mut looked = 0_usize;
    while let Some((folder, depth)) = folders.pop() {
        looked += 1;
        if looked > LOOK_MOST {
            return false;
        }
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_file() && entry.file_name().to_str() == Some(wanted.as_str()) {
                return true;
            }
            if kind.is_dir() && depth < LOOK_DEPTH {
                folders.push((entry.path(), depth + 1));
            }
        }
    }
    false
}

#[cfg(test)]
#[path = "handoff_tests.rs"]
mod tests;
