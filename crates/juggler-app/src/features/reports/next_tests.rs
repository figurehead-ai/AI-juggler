//! D-175: Home's Bot reports says when the next report comes and what it
//! waits for, and why none comes when reports can't be written.

use super::*;
use crate::features::observe::{EndKind, Observation, Observed};

const HOUR: i64 = 3_600_000;

fn state(dir: &std::path::Path) -> Arc<AppState> {
    let state = crate::test_support::bare_state(dir.join("data"));
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set("alert_quiet_hours", "0-0")
        .unwrap();
    state
}

fn hear(state: &Arc<AppState>, session: &str, event: Observed) {
    crate::features::digest::runtime::heard(
        state,
        &[Observation {
            at_ms: crate::commands::now_millis(),
            subject: crate::features::observe::Subject {
                session: Some(session.into()),
                ..Default::default()
            },
            event,
            replayed: false,
        }],
    );
}

#[test]
fn the_next_time_of_day_and_what_it_waits_for() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    let now = crate::commands::now_millis();
    let none = next(&state, now);
    assert_eq!(
        (none.state.as_str(), none.next_ms, none.waits.as_str()),
        ("on", None, "event"),
        "no time of day set: when something breaks or a lot gets done"
    );
    super::super::slots::ensure_from_prefs(&state, &crate::features::schedule::handlers());
    let quiet = next(&state, now);
    assert_eq!(
        (quiet.state.as_str(), quiet.waits.as_str()),
        ("on", "change")
    );
    let at = quiet.next_ms.expect("the next of 9 AM, 1 PM and 6 PM");
    assert!(at > now && at <= now + 24 * HOUR, "within a day");
    // Something changed: the same time, covering it.
    hear(
        &state,
        "conversation:acc-1:c-docs",
        Observed::TurnEnded {
            outcome: crate::features::observe::TurnOutcome::Completed,
        },
    );
    let changed = next(&state, now);
    assert_eq!(
        (
            changed.state.as_str(),
            changed.next_ms,
            changed.waits.as_str(),
            changed.changed
        ),
        ("on", Some(at), "slot", 1)
    );
    // An error ending makes one due a minute later: that time, said.
    hear(
        &state,
        "conversation:acc-1:c-docs",
        Observed::Ended {
            how: EndKind::Error,
        },
    );
    let due = next(&state, now);
    assert_eq!(due.waits, "due");
    assert_eq!(due.next_ms, state.digests.due_at());
}

#[test]
fn why_no_report_comes_off_away() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path());
    let now = crate::commands::now_millis();
    state
        .notifier
        .presence()
        .set_last_input_for_test(now - 3 * HOUR);
    let away = next(&state, now);
    assert_eq!((away.state.as_str(), away.next_ms), ("away", None));
    state.notifier.presence().set_last_input_for_test(now);
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set(crate::features::digest::runtime::ON_KEY, "false")
        .unwrap();
    let off = next(&state, now);
    assert_eq!((off.state.as_str(), off.next_ms), ("off", None));
}
