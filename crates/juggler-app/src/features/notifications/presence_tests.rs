//! D-175: away means away from the Mac (no input for two hours, the screen
//! locked, the Mac asleep), never AI Juggler's window behind others.

use super::*;

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;

#[test]
fn the_user_at_the_mac_with_ai_juggler_behind_is_not_away() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().join("data"));
    let now = crate::commands::now_millis();
    // AI Juggler's window left the front three hours ago (the old rule's
    // "away"), while the user kept typing in their own apps.
    state.notifier.set_in_front(true);
    state.notifier.set_in_front(false);
    state
        .notifier
        .presence()
        .set_last_input_for_test(now - 3 * HOUR);
    assert!(state.notifier.away(now), "three hours without input: away");
    assert!(
        state.notifier.presence().input(now, 5_000),
        "input five seconds ago ends the absence"
    );
    assert!(!state.notifier.away(now), "at the Mac, AI Juggler behind");
    assert!(
        !state.notifier.away(now + HOUR),
        "an hour on: still at the Mac"
    );
}

#[test]
fn two_idle_hours_are_away_and_the_first_input_after_is_one_return() {
    let start = 1_000 * HOUR;
    let presence = Presence::new(start);
    assert!(!presence.away(start), "the app starts with the user there");
    assert!(
        !presence.input(start + 30 * MIN, 0),
        "input within the hour"
    );
    assert!(
        !presence.away(start + 2 * HOUR),
        "1 h 30 m since the last input"
    );
    assert!(
        presence.away(start + 30 * MIN + 2 * HOUR),
        "two hours idle: away"
    );
    // A Mac asleep runs nothing: the first look after the night sees input
    // a minute old, and that is the return.
    let morning = start + 10 * HOUR;
    assert!(presence.input(morning, MIN), "back after the night");
    assert!(!presence.away(morning));
    assert!(!presence.input(morning + MIN, 0), "one return, not two");
    // An older reading never moves the last input back.
    assert!(!presence.input(morning + 2 * MIN, 5 * HOUR));
    assert!(!presence.away(morning + HOUR));
}

#[test]
fn the_idle_time_is_read_from_ioregs_nanoseconds() {
    let text = "+-o IOHIDSystem  <class IOHIDSystem>\n    {\n      \"HIDIdleTime\" = 13879583000\n      \"HIDParameters\" = {}\n    }\n";
    assert_eq!(idle_of(text), Some(13_879));
    assert_eq!(idle_of("\"HIDIdleTime\" = 999"), Some(0));
    assert_eq!(idle_of("nothing here"), None);
    assert_eq!(idle_of("\"HIDIdleTime\" = <data>"), None);
}
