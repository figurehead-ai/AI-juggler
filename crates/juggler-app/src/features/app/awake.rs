//! AJ-E1509 Req.2, 3 and 5 — the Mac kept working for this Mac's
//! sessions, and This Mac saying so. Every 5 s (the This Mac cadence):
//! how many sessions here are working (running or starting; not waiting
//! for the user, stuck or at a limit) and supervised, the power source,
//! and Settings › Sessions decide what the supervisor's `AwakeKeeper`
//! holds. Settings changes apply on the next tick.

use std::sync::{Arc, Mutex};

use juggler_core::model::SessionStatus;
use juggler_supervisor::awake::{AwakeKeeper, AwakePlan};

use crate::features::conversations::still_running;
use crate::settings_policy::SessionPrefsInfo;
use crate::state::AppState;

/// This Mac's row: what keeps the Mac awake now, and why (or why not).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct AwakeInfo {
    /// Sessions working on this Mac now.
    pub working: u32,
    /// AI Juggler is keeping the Mac from idle sleep now.
    pub kept_awake: bool,
    /// On battery (the battery setting applies).
    pub on_battery: bool,
}

/// The keeper and what it last did.
#[derive(Debug, Default)]
pub struct Awake {
    keeper: AwakeKeeper,
    info: AwakeInfo,
}

/// Pure: what to hold, from the settings, the power source and the
/// sessions here.
#[must_use]
pub fn plan(
    prefs: &SessionPrefsInfo,
    on_battery: bool,
    working: u32,
    supervised: u32,
) -> AwakePlan {
    AwakePlan {
        working,
        supervised,
        // "On battery too": the battery switch adds to the main one.
        keep_awake: prefs.keep_awake_on_power && (!on_battery || prefs.keep_awake_on_battery),
    }
}

/// Sessions on this Mac: (working, supervised). Every session counts the
/// same, in a desktop app or a terminal (the maintainer's ruling,
/// 2026-12-06): the conversation index's open rows (a `claude` in a
/// terminal, a Claude app or Codex session) by the state its tool
/// records, next to the sessions read model's own. A conversation an AI
/// Juggler session runs is that session's row (`seen::outside_open`
/// leaves it out), so it counts once.
pub(crate) fn counts(state: &Arc<AppState>) -> (u32, u32) {
    let here = crate::commands::local_machine_id(state);
    // Read before the storage lock: the index takes it for a moment.
    let open = crate::features::sessions::seen::outside_open(state);
    let Ok(storage) = state.storage.lock() else {
        return (0, 0);
    };
    let sessions = storage.sessions().list(None).unwrap_or_default();
    drop(storage);
    let statuses = sessions
        .iter()
        .filter(|record| record.machine == here)
        .map(|record| record.status);
    tally(
        statuses,
        open.iter().map(|row| {
            let behind = row
                .still_running
                .as_ref()
                .is_some_and(|still| still.at_work);
            // Done or asking, a command it started still runs.
            if behind && row.state.as_deref() != Some("working") {
                Some(still_running::WORD)
            } else {
                row.state.as_deref()
            }
        }),
    )
}

/// Pure: (working, supervised) from the sessions read model's statuses
/// and each open conversation's state. Supervised = open (followed, so no
/// App Nap); working = running or starting, or a conversation its tool
/// says is `working`, or one with something of its own at work in the
/// background (0.5.16: the Mac asleep would stop it), never one waiting for
/// the user, idle or at a limit.
fn tally<'a>(
    statuses: impl Iterator<Item = SessionStatus>,
    open: impl Iterator<Item = Option<&'a str>>,
) -> (u32, u32) {
    let (mut working, mut supervised) = (0_u32, 0_u32);
    for status in statuses {
        if crate::features::sessions::read_model::is_active(status) {
            supervised = supervised.saturating_add(1);
        }
        if matches!(status, SessionStatus::Running | SessionStatus::Starting) {
            working = working.saturating_add(1);
        }
    }
    for state in open {
        supervised = supervised.saturating_add(1);
        if matches!(state, Some("working" | still_running::WORD)) {
            working = working.saturating_add(1);
        }
    }
    (working, supervised)
}

/// One tick: the keeper made to match the sessions, the power source
/// and the settings.
pub fn tick(state: &Arc<AppState>) {
    let (working, supervised) = counts(state);
    let on_battery = state
        .machine
        .lock()
        .ok()
        .and_then(|watch| watch.sampler.snapshot().power.map(|power| power.on_battery))
        .unwrap_or(false);
    let prefs = state
        .storage
        .lock()
        .map(|storage| crate::settings_policy::always_on(&storage))
        .unwrap_or_default();
    let wanted = plan(&prefs, on_battery, working, supervised);
    if let Ok(mut awake) = state.awake.lock() {
        awake.keeper.apply(wanted);
        awake.info = AwakeInfo {
            working,
            kept_awake: awake.keeper.awake_for().is_some(),
            on_battery,
        };
    }
}

/// What This Mac says now.
#[must_use]
pub fn current(awake: &Mutex<Awake>) -> AwakeInfo {
    awake.lock().map(|awake| awake.info).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_power_by_default_on_battery_only_when_asked() {
        let defaults = SessionPrefsInfo::default();
        assert!(plan(&defaults, false, 2, 2).keep_awake);
        assert!(!plan(&defaults, true, 2, 2).keep_awake);
        let battery_too = SessionPrefsInfo {
            keep_awake_on_battery: true,
            ..defaults.clone()
        };
        assert!(plan(&battery_too, true, 2, 2).keep_awake);
        let never = SessionPrefsInfo {
            keep_awake_on_power: false,
            keep_awake_on_battery: true,
            ..defaults
        };
        assert!(!plan(&never, false, 2, 2).keep_awake);
        assert!(
            !plan(&never, true, 2, 2).keep_awake,
            "battery too needs the main switch"
        );
    }

    /// 2026-12-06 ruling: a session working in the user's own terminal or
    /// desktop app keeps the Mac awake exactly as one in AI Juggler's
    /// terminal: both count as working, both as followed.
    #[test]
    fn every_working_session_counts_the_same() {
        let running = [SessionStatus::Running];
        assert_eq!(tally(running.into_iter(), std::iter::empty()), (1, 1));
        assert_eq!(
            tally(std::iter::empty(), [Some("working")].into_iter()),
            (1, 1)
        );
        // Waiting for the user: followed, not working, on both sides.
        assert_eq!(
            tally([SessionStatus::WaitingUser].into_iter(), std::iter::empty()),
            tally(std::iter::empty(), [Some("asks_you")].into_iter()),
        );
        assert_eq!(
            tally(std::iter::empty(), [Some("idle"), None].into_iter()),
            (0, 2)
        );
        assert_eq!(
            tally(
                running.into_iter(),
                [Some("working"), Some("idle")].into_iter()
            ),
            (2, 3)
        );
    }

    /// The same through the conversation index: a `claude` working in
    /// the user's own terminal (no AI Juggler session on it) is counted.
    #[test]
    fn a_session_in_the_users_own_terminal_keeps_the_mac_awake() {
        use crate::features::conversations::scan::State;
        let dir = tempfile::tempdir().unwrap();
        let (state, _, _) = crate::test_support::with_own_session(dir.path(), 5_000);
        assert_eq!(counts(&state), (0, 0));
        crate::test_support::own_session_is(&state, "acct-work", State::Working);
        assert_eq!(counts(&state), (1, 1));
        crate::test_support::own_session_is(&state, "acct-work", State::Idle);
        assert_eq!(counts(&state), (0, 1));
    }
}
