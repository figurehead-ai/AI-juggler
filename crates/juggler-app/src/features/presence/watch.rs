//! ADR-0032 amendment 4: what runs reaches the window within the bound.
//! A full look at the process table at least every
//! [`RECONCILE_EVERY_MS`] (the places tick) and at once when an app
//! launches or quits (`NSWorkspace`, `places::spawn`).

use std::sync::Arc;

use crate::features::conversations::places::HostRegistry;
use crate::features::conversations::procs;
use crate::state::AppState;

/// ADR-0032: the longest between two full looks at what runs (an app's
/// launch and quit come sooner, by `NSWorkspace`'s notifications).
pub const RECONCILE_EVERY_MS: i64 = 5_000;

/// ADR-0032: looks at what runs now, and tells the window when the set
/// of running desktop Apps changed (`force`: look now, whenever the last
/// look was). Returns whether it changed.
pub fn reconcile(state: &Arc<AppState>, now: i64, force: bool) -> bool {
    {
        let Ok(last) = state.places.presence.lock() else {
            return false;
        };
        if !force && now.saturating_sub(last.1) < RECONCILE_EVERY_MS {
            return false;
        }
    }
    let hosts = HostRegistry::of(&state.registry);
    let home = juggler_platform::user::home().unwrap_or_default();
    let running: std::collections::BTreeSet<String> =
        crate::features::presence::running(&procs::table(), &hosts, &home)
            .into_keys()
            .collect();
    saw(state, running, now)
}

/// What a look at `now` found `running`: kept for the next, and the
/// window told when the set changed. D-103.5: an App that stopped since
/// the last look was last seen running at that look, written once, as it
/// stops (a running one's time moves only by the hour, with the full
/// scan). Returns whether the set changed.
pub(crate) fn saw(
    state: &Arc<AppState>,
    running: std::collections::BTreeSet<String>,
    now: i64,
) -> bool {
    saw_checked(state, running, now).unwrap_or(false)
}

/// [`saw`], or why what it saw couldn't be kept.
///
/// # Errors
///
/// [`crate::error::AppError::StatePoisoned`] when the last look's lock is
/// poisoned.
fn saw_checked(
    state: &Arc<AppState>,
    running: std::collections::BTreeSet<String>,
    now: i64,
) -> crate::error::AppResult<bool> {
    let (moved, gone, last_ms) = state
        .places
        .presence
        .lock()
        .map(|mut last| {
            let gone: Vec<String> = last.0.difference(&running).cloned().collect();
            let moved = last.0 != running;
            let last_ms = last.1;
            *last = (running, now);
            (moved, gone, last_ms)
        })
        .map_err(|_| crate::error::AppError::StatePoisoned)?;
    if !gone.is_empty() {
        let _ = crate::features::places::with_book(state, |book| book.note_stopped(&gone, last_ms));
    }
    if moved {
        crate::features::places::changed(state);
    }
    Ok(moved)
}

/// 0.5.11: a look at the desktop Apps running now in `table` (`home` the
/// user's), kept as [`reconcile`]'s is: what a guard reads
/// (`sessions::open_now`), never the last look's.
///
/// # Errors
///
/// [`crate::error::AppError::StatePoisoned`] when the last look's lock is
/// poisoned (then nothing is known of what runs).
pub fn look_now(
    state: &Arc<AppState>,
    table: &procs::Table,
    home: &std::path::Path,
    now: i64,
) -> crate::error::AppResult<std::collections::BTreeSet<String>> {
    let hosts = HostRegistry::of(&state.registry);
    let running: std::collections::BTreeSet<String> =
        crate::features::presence::running(table, &hosts, home)
            .into_keys()
            .collect();
    saw_checked(state, running.clone(), now)?;
    Ok(running)
}

/// ADR-0032: the desktop Apps running at the last reconcile (at most
/// [`RECONCILE_EVERY_MS`] old, sooner on a launch or quit), without a
/// look at the process table: the Floor's lit offices are the rail's
/// Open now.
pub fn running_at_last_look(state: &AppState) -> std::collections::BTreeSet<String> {
    state
        .places
        .presence
        .lock()
        .map(|last| last.0.clone())
        .unwrap_or_default()
}
