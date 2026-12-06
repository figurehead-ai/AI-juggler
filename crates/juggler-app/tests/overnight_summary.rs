//! D-118 / 0.5.7 (D-176): Home's last look. None kept reads as the 12 h
//! default window (no away boundary); a look moves the window to it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use juggler_adapter::AdapterRegistry;
use juggler_app::overnight;
use juggler_app::state::AppState;
use juggler_core::model::Timestamp;

#[test]
fn no_look_kept_is_the_default_window_and_a_look_moves_it() {
    let dir = tempfile::tempdir().unwrap();
    let state = Arc::new(
        AppState::init_with_registry(dir.path().join("app-data"), AdapterRegistry::new()).unwrap(),
    );
    let first = overnight::overnight_summary_impl(&state, None).unwrap();
    assert!(first.default_window, "no look was ever kept");
    assert_eq!(first.generated_ms - first.since_ms, 12 * 3_600_000);

    let before = Timestamp::now().millis();
    overnight::overnight_summary_seen_impl(&state).unwrap();
    let after = overnight::overnight_summary_impl(&state, None).unwrap();
    assert!(!after.default_window, "the look is kept");
    assert!(after.since_ms >= before && after.since_ms <= after.generated_ms);

    let asked = overnight::overnight_summary_impl(&state, Some(42)).unwrap();
    assert_eq!(asked.since_ms, 42, "an asked-for start wins");
    assert!(!asked.default_window);
}
