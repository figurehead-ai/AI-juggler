//! AJ-E1505 integration: Settings › Sessions. "Stuck after" reaches the
//! running heuristics at once and survives a restart; the terminal's font
//! size and scrollback are kept; each has a range and resets to its
//! default.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use std::path::Path;
use std::sync::Arc;

use juggler_adapter::AdapterRegistry;
use juggler_app::settings_policy::{self, SessionPrefsInfo};
use juggler_app::state::AppState;

fn app_state(dir: &Path) -> Arc<AppState> {
    Arc::new(AppState::init_with_registry(dir.join("app-data"), AdapterRegistry::new()).unwrap())
}

#[test]
fn stuck_after_applies_live_survives_a_restart_and_resets() {
    let work = tempfile::tempdir().unwrap();
    let state = app_state(work.path());
    assert_eq!(
        settings_policy::session_prefs_get_impl(&state).unwrap(),
        SessionPrefsInfo::default()
    );
    assert_eq!(state.heuristics.thresholds().stuck_no_output_secs, 300);

    let quiet_builds = SessionPrefsInfo {
        stuck_after_minutes: 10,
        terminal_font_size: 14.0,
        terminal_scrollback_lines: 8_000,
        // AJ-E1509: the always-on switches survive a restart too.
        restart_on_crash: true,
        keep_awake_on_power: false,
        keep_awake_on_battery: true,
        reopen_after_crash: false,
    };
    let saved = settings_policy::session_prefs_set_impl(&state, &quiet_builds).unwrap();
    assert_eq!(saved, quiet_builds);
    // Live: the same engine, no restart.
    let thresholds = state.heuristics.thresholds();
    assert_eq!(thresholds.stuck_no_output_secs, 600);
    assert_eq!(thresholds.stuck_transcript_stale_secs, 600);
    assert_eq!(
        thresholds.waiting_prompt_secs, 120,
        "the other thresholds stay"
    );

    drop(state);
    let state = app_state(work.path());
    assert_eq!(
        settings_policy::session_prefs_get_impl(&state).unwrap(),
        quiet_builds
    );
    assert_eq!(state.heuristics.thresholds().stuck_no_output_secs, 600);

    // Reset: the defaults, saved.
    let reset =
        settings_policy::session_prefs_set_impl(&state, &SessionPrefsInfo::default()).unwrap();
    assert_eq!(reset, SessionPrefsInfo::default());
    assert_eq!(state.heuristics.thresholds().stuck_no_output_secs, 300);
}

#[test]
fn each_value_keeps_to_its_range() {
    let work = tempfile::tempdir().unwrap();
    let state = app_state(work.path());
    let base = SessionPrefsInfo::default();
    for (prefs, words) in [
        (
            SessionPrefsInfo {
                stuck_after_minutes: 0,
                ..base.clone()
            },
            "1 to 120 minutes",
        ),
        (
            SessionPrefsInfo {
                stuck_after_minutes: 121,
                ..base.clone()
            },
            "1 to 120 minutes",
        ),
        (
            SessionPrefsInfo {
                terminal_font_size: 8.5,
                ..base.clone()
            },
            "9 to 24 points",
        ),
        (
            SessionPrefsInfo {
                terminal_scrollback_lines: 100,
                ..base.clone()
            },
            "500 to 10000 lines",
        ),
        (
            SessionPrefsInfo {
                terminal_scrollback_lines: 20_000,
                ..base.clone()
            },
            "500 to 10000 lines",
        ),
    ] {
        let refused = settings_policy::session_prefs_set_impl(&state, &prefs).unwrap_err();
        assert!(refused.to_string().contains(words), "{refused}");
    }
    // Nothing was half-saved.
    assert_eq!(
        settings_policy::session_prefs_get_impl(&state).unwrap(),
        base
    );
    assert_eq!(state.heuristics.thresholds().stuck_no_output_secs, 300);
}

#[test]
fn a_scrollback_saved_above_the_maximum_reads_as_the_maximum() {
    // 0.5.5 J20: the range went up to 100,000 lines before; a value saved
    // then reads as 10,000, never more than the setting now offers.
    assert_eq!(settings_policy::scrollback_in_range(Some(100_000)), 10_000);
    assert_eq!(settings_policy::scrollback_in_range(Some(10_001)), 10_000);
    assert_eq!(settings_policy::scrollback_in_range(Some(10_000)), 10_000);
    assert_eq!(settings_policy::scrollback_in_range(Some(7_000)), 7_000);
    assert_eq!(settings_policy::scrollback_in_range(Some(100)), 500);
    assert_eq!(
        settings_policy::scrollback_in_range(None),
        settings_policy::TERMINAL_SCROLLBACK_DEFAULT
    );
}

/// The Privacy page's list of what starts by itself: on a fresh Mac,
/// Reopen AI Juggler if it quits unexpectedly is on and Restart sessions
/// that crash is off, as the screen shows them and as the restarter and
/// the watchdog read them.
#[test]
fn reopening_ai_juggler_is_on_and_restarting_sessions_is_off_until_changed() {
    let work = tempfile::tempdir().unwrap();
    let state = app_state(work.path());
    let shown = settings_policy::session_prefs_get_impl(&state).unwrap();
    assert!(shown.reopen_after_crash);
    assert!(!shown.restart_on_crash);
    let read = settings_policy::always_on(&state.storage.lock().unwrap());
    assert!(read.reopen_after_crash);
    assert!(!read.restart_on_crash);
}
