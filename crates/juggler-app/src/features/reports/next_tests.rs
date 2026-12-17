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

/// One time of day's run at `at` with `outcome`, as the scheduler records
/// it.
fn ran(state: &Arc<AppState>, at: i64, outcome: &str) {
    let storage = state.storage.lock().unwrap();
    let row = storage
        .schedules()
        .of_handler(super::super::slots::OWNER, super::super::slots::HANDLER)
        .unwrap()
        .into_iter()
        .next()
        .expect("a time of day");
    let timing = juggler_core::storage::ScheduleTiming {
        next_due_ms: row.next_due_ms,
        occurrence_ms: row.occurrence_ms,
        base_ms: row.base_ms,
        armed_ms: row.armed_ms,
    };
    storage
        .schedules()
        .record_run(&row.id, Some(at), outcome, 0, timing, None)
        .unwrap();
}

/// A report written at `at`, then posted or held back (`refused`).
/// A state with the default times of day set, and the time now.
fn with_slots(dir: &std::path::Path) -> (Arc<AppState>, i64) {
    let state = state(dir);
    super::super::slots::ensure_from_prefs(&state, &crate::features::schedule::handlers());
    (state, crate::commands::now_millis())
}

fn wrote(state: &Arc<AppState>, id: &str, at: i64, refused: Option<&str>) {
    use juggler_core::storage::memory::reports::{NewReport, PostedReport};
    let storage = state.storage.lock().unwrap();
    let topic = storage.chat().reports_topic(0).unwrap();
    let repo = storage.bot_reports();
    repo.insert_writing(&NewReport {
        id,
        conversation_id: &topic,
        trigger: "scheduled",
        trigger_ids: "[]",
        window_start_ms: at - HOUR,
        window_end_ms: at,
        prompt_version: 1,
        now_ms: at,
        ..NewReport::default()
    })
    .unwrap();
    match refused {
        Some(code) => {
            repo.refuse(id, code, at).unwrap();
        }
        None => {
            repo.post(
                id,
                &PostedReport {
                    needs: "[]",
                    sentences: r#"[{"text":"x.","cites":[0]}]"#,
                    cites: "[]",
                    now_ms: at,
                    ..PostedReport::default()
                },
            )
            .unwrap();
        }
    }
}

/// 0.5.7 (the coordinator's ruling on silent slots): the header says when
/// the last time of day's check ran and what it found: nothing new since
/// the last report, a report posted or held back (and why), or that the
/// check itself didn't finish (and why), never "nothing new" then.
#[test]
fn the_last_check_says_when_it_ran_and_what_it_found() {
    let dir = tempfile::tempdir().unwrap();
    let (state, now) = with_slots(dir.path());
    assert_eq!(next(&state, now).checked, None, "no check ran yet");

    // A report at 11:30, then the 1 PM check found nothing new.
    let half_past = now - 90 * 60_000;
    wrote(&state, "r-1130", half_past, None);
    let one = now - 5 * 60_000;
    ran(&state, one, "ok");
    let checked = next(&state, now).checked.unwrap();
    assert_eq!(
        (
            checked.at_ms,
            checked.found.as_str(),
            checked.why,
            checked.since_ms
        ),
        (one, "nothing_new", None, Some(half_past))
    );

    // The next check wrote a report that went out.
    let later = now - 60_000;
    wrote(&state, "r-later", later, None);
    ran(&state, later, "ok");
    assert_eq!(next(&state, now).checked.unwrap().found, "posted");

    // One held back by its check says why.
    let held = now - 30_000;
    wrote(&state, "r-held", held, Some("check"));
    ran(&state, held, "ok");
    let checked = next(&state, now).checked.unwrap();
    assert_eq!(checked.found, "not_posted");
    assert!(
        checked
            .why
            .unwrap()
            .contains("didn't match what AI Juggler knows")
    );

    // A check that didn't finish says so, never "nothing new".
    ran(&state, now, "timeout");
    let checked = next(&state, now).checked.unwrap();
    assert_eq!(
        (checked.found.as_str(), checked.why.as_deref()),
        ("failed", Some("it took too long and was stopped"))
    );
    ran(&state, now, "failed");
    assert_eq!(
        next(&state, now).checked.unwrap().why.as_deref(),
        Some("it stopped with an error")
    );
}

/// 0.5.10 (the maintainer: "Checked at yesterday 6:00 PM: nothing new
/// since the yesterday 5:04 PM report" stood above a 7:00 AM report): a
/// report posted after the last time of day's check, by an event or the
/// user's return, is the latest word, and the line reads it.
#[test]
fn a_report_after_the_last_check_is_the_latest_word() {
    let dir = tempfile::tempdir().unwrap();
    let (state, now) = with_slots(dir.path());
    // Yesterday's 5:04 PM report, then its 6 PM check found nothing new.
    let five = now - 14 * HOUR;
    wrote(&state, "r-five", five, None);
    let six = now - 13 * HOUR;
    ran(&state, six, "ok");
    assert_eq!(next(&state, now).checked.unwrap().found, "nothing_new");
    // This morning's report, written on the user's return (no check ran).
    let seven = now - 5 * 60_000;
    wrote(&state, "r-seven", seven, None);
    let checked = next(&state, now).checked.unwrap();
    assert_eq!(
        (checked.at_ms, checked.found.as_str(), checked.since_ms),
        (seven, "posted", None)
    );
}
