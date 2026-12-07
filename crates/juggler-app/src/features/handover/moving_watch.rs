//! D-179 / 1h: the **format watch**. What a move relies on (the app's
//! session records and its worktree file) is checked on disk, read only,
//! at every start of AI Juggler, whenever an app's version changes, whenever
//! Settings › Desktop apps opens, and (by the planner itself) before every
//! move. No version number gates anything: a new Claude app version whose
//! formats still fit moves with no step of the user's.
//!
//! Each app's last check is kept (version, when, what didn't fit) so
//! Settings says when its formats were last checked. When an app's
//! formats stop fitting, one notice says so, in plain words, once per
//! app version: Move waits, Copy still works.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use super::{MovesCheckedInfo, app_word, hosts_of, version_of};
use crate::state::AppState;

/// Where the last checks are kept (app settings).
const KEY: &str = "moves.format_checks";

/// How often the watch looks whether an app's version changed (reading a
/// bundle's version only; the check itself runs only on a change).
pub const LOOK_EVERY: std::time::Duration = std::time::Duration::from_mins(10);

/// One app's last check, as kept.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Checked {
    /// The version it ran when checked (`None`: unreadable).
    pub version: Option<String>,
    /// When, in ms since the epoch.
    pub at_ms: i64,
    /// What didn't fit, in words: empty when it all fits.
    pub drift: Vec<String>,
    /// The parts it was in, as usage statistics name them (D-183).
    #[serde(default)]
    pub parts: Vec<String>,
    /// Its tool, as usage statistics name it (D-183).
    #[serde(default)]
    pub provider: String,
}

/// One app's profiles as found now.
struct Found {
    app_id: String,
    provider: &'static str,
    app: String,
    version: Option<String>,
    mover: juggler_adapter::adapter::SharedAdapter,
    dirs: Vec<PathBuf>,
}

fn found(state: &Arc<AppState>) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::new();
    for hosts in hosts_of(state) {
        for (_, place) in &hosts.places {
            let Some(dir) = place.instance_dir.clone() else {
                continue;
            };
            if let Some(app) = out.iter_mut().find(|f| f.app_id == place.app_id) {
                app.dirs.push(dir);
                continue;
            }
            out.push(Found {
                app_id: place.app_id.clone(),
                provider: crate::usage_stats::provider(hosts.adapter.id().as_str()),
                app: app_word(state, place),
                version: version_of(place),
                mover: hosts.adapter.clone(),
                dirs: vec![dir],
            });
        }
    }
    out
}

fn kept(state: &Arc<AppState>) -> BTreeMap<String, Checked> {
    state
        .storage
        .lock()
        .ok()
        .and_then(|storage| storage.app_settings().get(KEY).ok().flatten())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn keep(state: &Arc<AppState>, checks: &BTreeMap<String, Checked>) {
    let Ok(text) = serde_json::to_string(checks) else {
        return;
    };
    if let Ok(storage) = state.storage.lock() {
        let _ = storage.app_settings().set(KEY, &text);
    }
}

/// Whether `app`'s formats must be checked again: `force` (a start, the
/// Settings page), never checked, or its version changed since.
#[must_use]
pub fn due(force: bool, last: Option<&Checked>, version: Option<&str>) -> bool {
    force || last.is_none_or(|last| last.version.as_deref() != version)
}

/// Whether a check's result is news to tell: it doesn't fit, and the last
/// check (on another version, or none) did or wasn't made.
#[must_use]
pub fn newly_drifted(last: Option<&Checked>, now: &Checked) -> bool {
    !now.drift.is_empty()
        && last.is_none_or(|last| last.drift.is_empty() || last.version != now.version)
}

/// Each app's formats, checked now where [`due`], else as last checked;
/// keeps the results and tells a new drift once. Reads the apps' folders
/// only.
pub fn check(state: &Arc<AppState>, now_ms: i64, force: bool) -> Vec<MovesCheckedInfo> {
    let mut checks = kept(state);
    let mut out = Vec::new();
    let mut changed = false;
    for app in found(state) {
        let last = checks.get(&app.app_id).cloned();
        let now = if due(force, last.as_ref(), app.version.as_deref()) {
            let Some(mover) = app.mover.in_place_move() else {
                continue;
            };
            let (mut drift, mut parts): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
            let mut gated = false;
            for dir in &app.dirs {
                if let Some(found) = mover.formats_drift(dir) {
                    gated = true;
                    for what in found {
                        let part = what.part.wire().to_owned();
                        if !parts.contains(&part) {
                            parts.push(part);
                        }
                        if !drift.contains(&what.words) {
                            drift.push(what.words);
                        }
                    }
                }
            }
            if !gated {
                continue;
            }
            let now = Checked {
                version: app.version.clone(),
                at_ms: now_ms,
                drift,
                parts,
                provider: app.provider.to_owned(),
            };
            if newly_drifted(last.as_ref(), &now) {
                tell(state, &app.app_id, &app.app, &now, now_ms);
            }
            counted(&now, false);
            tracing::info!(
                target: "juggler::move",
                app = %app.app_id,
                version = now.version.as_deref().unwrap_or("unknown"),
                fits = now.drift.is_empty(),
                "move formats checked"
            );
            checks.insert(app.app_id.clone(), now.clone());
            changed = true;
            now
        } else if let Some(last) = last {
            last
        } else {
            continue;
        };
        out.push(MovesCheckedInfo {
            app_id: app.app_id,
            app: app.app,
            version: app.version,
            checked: now.drift.is_empty(),
            drift: now.drift,
            checked_at_ms: Some(now.at_ms),
        });
    }
    if changed {
        keep(state, &checks);
    }
    out
}

/// D-183 (1h.2, approved 2026-12-06): one `moves.format_check` count per
/// check (per part that drifted), or per Move anyway (`anyway`) over the
/// app's last check. Its tool, the App kind, fits or drift, the part and
/// the override only: no name, path, content or id. Nothing while usage
/// statistics are off (`count` is a no-op then). The version goes as the
/// week's `moves.format_check_version` gauge ([`gauges`]).
pub(crate) fn counted(now: &Checked, anyway: bool) {
    if !crate::usage_stats::recording() {
        return;
    }
    let verdict = if now.drift.is_empty() {
        "fits"
    } else {
        "drift"
    };
    let none = ["none".to_owned()];
    let parts = if now.parts.is_empty() {
        &none[..]
    } else {
        &now.parts[..]
    };
    for format in parts {
        crate::usage_stats::count(
            "moves.format_check",
            &[
                ("provider", now.provider.as_str()),
                ("app_kind", "desktop"),
                ("verdict", verdict),
                ("format", format.as_str()),
                ("override", if anyway { "move_anyway" } else { "none" }),
            ],
        );
    }
}

/// D-183: a Move anyway ran over the formats of `from` (a desktop App's
/// profile): counted once, with its App's last check.
pub(crate) fn moved_anyway(
    state: &Arc<AppState>,
    from: Option<&(String, crate::features::places::book::KnownPlace)>,
) {
    if let Some(last) = from.and_then(|(_, place)| kept(state).remove(&place.app_id)) {
        counted(&last, true);
    }
}

/// D-183: each checked App's version, `major.minor` only, by its tool and
/// whether its formats fit, for the week's report.
#[cfg(feature = "stats")]
#[must_use]
pub fn gauges(state: &Arc<AppState>) -> Vec<juggler_stats::StatGauge> {
    use juggler_stats::{
        AppVersion, MovesFormatCheckVersionAppKind, MovesFormatCheckVersionVerdict, Provider,
        StatGauge,
    };
    kept(state)
        .into_values()
        .filter_map(|last| {
            Some(StatGauge::MovesFormatCheckVersion {
                provider: Provider::from_wire(&last.provider)?,
                app_kind: MovesFormatCheckVersionAppKind::Desktop,
                verdict: if last.drift.is_empty() {
                    MovesFormatCheckVersionVerdict::Fits
                } else {
                    MovesFormatCheckVersionVerdict::Drift
                },
                version: AppVersion::parse(last.version.as_deref().unwrap_or_default()),
            })
        })
        .collect()
}

/// One notice, once per app and version: Move waits for an update, Copy
/// still works, Move anyway is there for one that can't wait.
fn tell(state: &Arc<AppState>, app_id: &str, app: &str, now: &Checked, now_ms: i64) {
    use crate::features::notifications::centre::{NoticeFacts, NoticeTarget, data_of, record};
    let target = NoticeTarget {
        page: Some("moves".to_owned()),
        ..Default::default()
    };
    let notice = juggler_core::storage::NewNotice {
        key: format!(
            "move-formats:{app_id}:{}",
            now.version.as_deref().unwrap_or("unknown")
        ),
        kind: "move-formats".to_owned(),
        title: format!("Moving conversations in the {app} waits for an AI Juggler update"),
        detail: format!(
            "The {app} now keeps its conversations in a way AI Juggler doesn't know yet. Copy still works; Move anyway takes a backup first, and Undo puts it back."
        ),
        data: data_of(&target, &NoticeFacts::default()),
        ..Default::default()
    };
    if let Ok(storage) = state.storage.lock() {
        let _ = record(&storage, &notice, now_ms);
    }
}

/// At start: the formats checked once the window has painted, then a look
/// every [`LOOK_EVERY`] for a changed version (checked again only then).
pub fn at_startup(state: &Arc<AppState>) {
    let state = Arc::clone(state);
    let mut first = true;
    crate::ticks::every_after(
        "move-formats",
        std::time::Duration::from_secs(30),
        LOOK_EVERY,
        move || {
            let _ = check(&state, crate::commands::now_millis(), first);
            first = false;
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(version: &str, drift: &[&str]) -> Checked {
        Checked {
            version: Some(version.to_owned()),
            at_ms: 1,
            drift: drift.iter().map(|d| (*d).to_owned()).collect(),
            ..Checked::default()
        }
    }

    #[test]
    fn a_start_a_new_app_and_a_new_version_are_checked() {
        let last = on("5.11492.5", &[]);
        assert!(due(true, Some(&last), Some("5.11492.5")), "a start");
        assert!(due(false, None, Some("5.11492.5")), "never checked");
        assert!(due(false, Some(&last), Some("18.35363.2")), "an update");
        assert!(!due(false, Some(&last), Some("5.11492.5")), "unchanged");
    }

    #[test]
    fn a_drift_is_told_once_per_version() {
        let fits = on("5.11492.5", &[]);
        let drifts = on("18.35363.2", &["a records field it doesn't know"]);
        assert!(newly_drifted(Some(&fits), &drifts));
        assert!(newly_drifted(None, &drifts));
        assert!(!newly_drifted(Some(&drifts), &drifts), "told already");
        let next = on("18.4", &["a records field it doesn't know"]);
        assert!(newly_drifted(Some(&drifts), &next), "a new version");
        // D-179 regression: a new version whose formats fit tells nothing
        // and Move stays on.
        assert!(!newly_drifted(Some(&fits), &on("18.35363.2", &[])));
    }
}
