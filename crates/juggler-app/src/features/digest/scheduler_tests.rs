#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use proptest::prelude::*;

use super::*;

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;

#[test]
fn nothing_changed_nothing_due_and_no_timer() {
    let mut s = Scheduler::default();
    assert_eq!(s.due_at(0), None);
    assert_eq!(s.take(10 * HOUR, 0), None);
    s.slot(9 * HOUR);
    assert_eq!(
        s.due_at(0),
        None,
        "a time of day with nothing new posts nothing"
    );
}

#[test]
fn calm_news_waits_for_a_time_of_day_or_progress() {
    let mut s = Scheduler::default();
    s.heard("a", Heard::Change, 0);
    assert_eq!(s.due_at(0), None, "no cadence of its own");
    s.slot(2 * HOUR);
    assert_eq!(s.due_at(0), Some((2 * HOUR, Trigger::Scheduled)));
    let due = s.take(2 * HOUR, 0).unwrap();
    assert_eq!(due.trigger, Trigger::Scheduled);
    assert_eq!(due.agents, ["a"]);
    assert_eq!(
        due.start_ms, 0,
        "the first reaches back to its first change"
    );
    assert!(!due.long);
}

#[test]
fn an_important_burst_is_one_report_a_minute_later_and_five_after_the_last() {
    let mut s = Scheduler::default();
    s.heard("a", Heard::Stopped, 0);
    s.heard("b", Heard::Stopped, 20_000);
    s.heard("c", Heard::Change, 40_000);
    assert_eq!(s.due_at(0), Some((MIN, Trigger::Important)));
    let first = s.take(MIN, 0).unwrap();
    assert_eq!(first.agents.len(), 3);
    assert_eq!(first.important, ["a", "b"]);
    assert_eq!(
        first.trigger.lane(),
        crate::features::ai::broker::Lane::Attention
    );
    s.heard("d", Heard::Stopped, 2 * MIN);
    assert_eq!(
        s.due_at(0),
        Some((MIN + IMPORTANT_GAP_MS, Trigger::Important))
    );
    let second = s.take(MIN + IMPORTANT_GAP_MS, 0).unwrap();
    assert_eq!(second.start_ms, MIN, "it covers from the last report's end");
}

#[test]
fn a_need_is_important_after_ten_minutes_unanswered_or_at_once_when_cared_about() {
    let mut s = Scheduler::default();
    s.heard("a", Heard::Need { cared: false }, 0);
    assert_eq!(s.due_at(0), Some((NEED_WAIT_MS, Trigger::Important)));
    s.heard("a", Heard::Answered, 5 * MIN);
    assert_eq!(s.due_at(0), None, "answered in time: no report for it");
    let mut cared = Scheduler::default();
    cared.heard("web", Heard::Need { cared: true }, 0);
    assert_eq!(
        cared.due_at(0),
        Some((NOTABLE_DELAY_MS, Trigger::Important))
    );
}

#[test]
fn progress_settles_three_minutes_and_waits_at_most_fifteen_after_crossing() {
    let mut s = Scheduler::default();
    for i in 0..9 {
        s.heard("a", Heard::Progress(1), i * MIN);
    }
    assert_eq!(s.due_at(0), None, "9 points");
    s.heard("b", Heard::Progress(3), 10 * MIN);
    assert_eq!(s.due_at(0), Some((13 * MIN, Trigger::Progress)));
    // Work keeps finishing every 2 minutes: at most 15 after crossing.
    for i in 1..10 {
        s.heard("a", Heard::Progress(1), 10 * MIN + i * 2 * MIN);
    }
    assert_eq!(s.due_at(0), Some((25 * MIN, Trigger::Progress)));
    let due = s.take(25 * MIN, 0).unwrap();
    assert_eq!(
        due.trigger.lane(),
        crate::features::ai::broker::Lane::Background
    );
    assert_eq!(s.points(), 0);
}

#[test]
fn a_time_of_day_soon_after_a_report_folds_into_it() {
    let mut s = Scheduler::default();
    s.heard("a", Heard::Stopped, 0);
    s.take(MIN, 0).unwrap();
    s.heard("a", Heard::Change, 10 * MIN);
    s.slot(40 * MIN);
    assert_eq!(s.due_at(0), None, "within 45 minutes: folded");
    s.slot(MIN + SLOT_FOLD_MS);
    assert_eq!(s.due_at(0), Some((MIN + SLOT_FOLD_MS, Trigger::Scheduled)));
}

#[test]
fn away_stops_reports_and_the_return_makes_one_at_once() {
    let mut s = Scheduler::default();
    s.heard("a", Heard::Change, 0);
    s.set_away(true, MIN);
    s.heard("b", Heard::Stopped, 2 * MIN);
    s.slot(3 * HOUR);
    assert_eq!(s.due_at(0), None, "nothing is written for no one");
    s.set_away(false, 4 * HOUR);
    let (at, trigger) = s.due_at(0).unwrap();
    assert!(at <= 4 * HOUR);
    assert!(matches!(trigger, Trigger::Important | Trigger::Returned));
    let due = s.take(4 * HOUR, 0).unwrap();
    assert_eq!(due.agents, ["a", "b"], "the whole window in one");
}

#[test]
fn quiet_hours_hold_every_report_until_they_end() {
    let mut s = Scheduler::default();
    s.set_quiet(Some(7 * HOUR));
    s.heard("a", Heard::Stopped, 2 * HOUR);
    assert_eq!(s.due_at(0), Some((7 * HOUR, Trigger::Important)));
    assert_eq!(s.take(6 * HOUR, 0), None);
    s.set_quiet(None);
    assert!(
        s.take(7 * HOUR, 0).is_some(),
        "the first report after covers the night"
    );
}

#[test]
fn past_the_daily_cap_only_important_reports_are_written() {
    let mut s = Scheduler::new(Prefs {
        daily_cap: 2,
        ..Prefs::default()
    });
    for n in 0..2 {
        let at = n * HOUR;
        s.heard("a", Heard::Change, at);
        s.slot(at);
        assert!(s.take(at, 0).is_some());
    }
    s.heard("a", Heard::Progress(20), 3 * HOUR);
    s.slot(3 * HOUR);
    assert_eq!(s.due_at(0), None, "capped");
    s.heard("b", Heard::Stopped, 3 * HOUR + MIN);
    assert_eq!(s.due_at(0).unwrap().1, Trigger::Important);
    assert_eq!(
        s.due_at(DAY_MS).map(|(_, t)| t),
        Some(Trigger::Scheduled),
        "a new day lifts the cap: the time of day, earlier, fires first"
    );
}

#[test]
fn a_trigger_turned_off_never_fires() {
    let mut s = Scheduler::new(Prefs {
        important: false,
        progress: false,
        ..Prefs::default()
    });
    s.heard("a", Heard::Stopped, 0);
    s.heard("a", Heard::Progress(50), 0);
    assert_eq!(s.due_at(0), None);
    s.slot(HOUR);
    assert_eq!(s.due_at(0), Some((HOUR, Trigger::Scheduled)));
}

#[test]
fn a_window_over_36_hours_is_long() {
    let mut s = Scheduler::default();
    s.resume_from(Some(0));
    s.heard("a", Heard::Change, 40 * HOUR);
    s.slot(40 * HOUR);
    assert!(s.take(40 * HOUR, 0).unwrap().long);
}

#[test]
fn a_skip_keeps_what_changed_for_the_next_report() {
    let mut s = Scheduler::default();
    s.heard("a", Heard::Stopped, 0);
    s.defer(MIN);
    assert_eq!(
        s.due_at(0),
        Some((MIN + IMPORTANT_GAP_MS, Trigger::Important))
    );
    s.heard("b", Heard::Change, 3 * MIN);
    let due = s.take(MIN + IMPORTANT_GAP_MS, 0).unwrap();
    assert_eq!(due.agents, ["a", "b"]);
}

/// 0.5.7 (found on Dev): the evening's report was refused, the user left
/// and came back the next morning. The report on the return spans from
/// the refused report's start (the last window the user saw ended
/// there), with the evening's agents and the night's, never only the
/// last hour; and the refusal didn't count against the daily cap.
#[test]
fn a_refused_report_before_an_absence_leaves_its_window_to_the_next() {
    let evening = 18 * HOUR;
    let mut s = Scheduler::new(Prefs {
        daily_cap: 1,
        ..Prefs::default()
    });
    s.resume_from(Some(evening));
    s.heard("a", Heard::Stopped, evening + 30 * MIN);
    let refused = s.take(evening + HOUR, 0).unwrap();
    assert_eq!(refused.start_ms, evening);
    s.unshown(&refused);
    assert_eq!(s.window_start(), Some(evening));
    assert_eq!(s.due_at(0), None, "a refusal fires nothing again by itself");
    s.set_away(true, evening + 2 * HOUR);
    s.heard("b", Heard::Progress(POINTS_TURN), 26 * HOUR);
    s.set_away(false, 31 * HOUR);
    let due = s.take(31 * HOUR, 24 * HOUR).unwrap();
    assert_eq!(due.start_ms, evening, "from the last window shown");
    assert_eq!(due.agents, ["a", "b"]);
    assert_eq!(due.important, ["a"]);
    let mut capped = Scheduler::new(Prefs {
        daily_cap: 1,
        important: false,
        ..Prefs::default()
    });
    capped.resume_from(Some(0));
    capped.heard("a", Heard::Change, HOUR);
    capped.slot(2 * HOUR);
    let refused = capped.take(2 * HOUR, 0).unwrap();
    capped.unshown(&refused);
    capped.heard("b", Heard::Change, 3 * HOUR);
    capped.slot(4 * HOUR);
    assert!(
        capped.take(4 * HOUR, 0).is_some(),
        "the refused one didn't use the day's one report"
    );
}

/// 0.5.7 (found on Dev: Important reports at 7:35, 7:40, 7:45 and 7:50
/// over sessions going stuck and working again). Twenty minutes of
/// sessions getting stuck and finishing is one report; the next Important
/// one comes sooner than [`IMPORTANT_HOLD_MS`] only for a new failure or
/// a new ask, never for another stuck session or an agent just told.
#[test]
fn stuck_sessions_make_one_important_report_and_only_a_new_failure_or_ask_another() {
    let mut s = Scheduler::new(Prefs {
        progress: false,
        scheduled: false,
        ..Prefs::default()
    });
    s.resume_from(Some(0));
    type Made = Vec<(i64, Trigger, Vec<String>)>;
    let mut made: Made = Vec::new();
    let tick = |s: &mut Scheduler, made: &mut Made, now: i64| {
        if let Some(due) = s.take(now, 0) {
            made.push((due.end_ms, due.trigger, due.important.clone()));
        }
    };
    for minute in 0..20 {
        let now = HOUR + minute * MIN;
        let agent = ["jive-cli", "jive-gui", "nightly"][usize::try_from(minute % 3).unwrap()];
        if minute % 2 == 0 {
            s.heard(agent, Heard::Stuck, now);
        } else {
            s.heard(agent, Heard::Progress(POINTS_TURN), now);
        }
        tick(&mut s, &mut made, now);
    }
    assert_eq!(made.len(), 1, "one report for the stuck run: {made:?}");
    assert_eq!(made[0].1, Trigger::Important);
    let first = made[0].0;
    // An agent told in it gets stuck again, and fails: nothing new yet.
    s.heard("jive-cli", Heard::Stopped, HOUR + 25 * MIN);
    tick(&mut s, &mut made, HOUR + 30 * MIN);
    assert_eq!(made.len(), 1, "an agent just told waits");
    // A new failure comes at once (after its minute and the 5-minute gap).
    s.heard("billing", Heard::Stopped, HOUR + 31 * MIN);
    tick(&mut s, &mut made, HOUR + 32 * MIN);
    assert_eq!(made.len(), 2, "a new failure: {made:?}");
    assert!(made[1].2.contains(&"billing".to_owned()));
    // Another stuck session waits out the hold after that report.
    s.heard("docs", Heard::Stuck, HOUR + 33 * MIN);
    tick(&mut s, &mut made, HOUR + 50 * MIN);
    assert_eq!(made.len(), 2, "stuck waits out the hold");
    tick(&mut s, &mut made, HOUR + 32 * MIN + IMPORTANT_HOLD_MS);
    assert_eq!(made.len(), 3, "then it is told");
    // A new ask, unanswered ten minutes, comes without waiting the hold.
    s.heard("checkout", Heard::Need { cared: false }, HOUR + 80 * MIN);
    tick(&mut s, &mut made, HOUR + 90 * MIN);
    assert_eq!(made.len(), 4, "a new ask: {made:?}");
    assert!(first < made[1].0);
}

#[derive(Clone, Debug)]
enum Op {
    Heard(u8, u8),
    Slot,
    Away(bool),
    Quiet(Option<u8>),
    Tick,
}

fn op() -> impl Strategy<Value = (u16, Op)> {
    (
        0u16..90,
        prop_oneof![
            4 => (0u8..4, 0u8..7).prop_map(|(a, k)| Op::Heard(a, k)),
            1 => Just(Op::Slot),
            1 => any::<bool>().prop_map(Op::Away),
            1 => proptest::option::of(0u8..120).prop_map(Op::Quiet),
            3 => Just(Op::Tick),
        ],
    )
}

fn heard_of(kind: u8) -> Heard {
    match kind {
        0 => Heard::Change,
        1 => Heard::Stopped,
        2 => Heard::Need { cared: false },
        3 => Heard::Need { cared: true },
        4 => Heard::Answered,
        5 => Heard::Stuck,
        _ => Heard::Progress(3),
    }
}

proptest! {
    /// §2's rules over any sequence: whichever comes first, never sooner
    /// than the gaps allow, never while away or quiet, at most the cap a
    /// day besides Important ones, and every window follows the last.
    #[test]
    fn the_triggers_keep_their_rules(ops in proptest::collection::vec(op(), 1..80), cap in 1u32..6) {
        let mut s = Scheduler::new(Prefs { daily_cap: cap, ..Prefs::default() });
        let mut now = 0i64;
        let mut away = false;
        let mut quiet: Option<i64> = None;
        let mut last: Option<(i64, Trigger)> = None;
        // The calm reports' times: the cap holds over any 24 hours (the
        // day passed to `take` stays at 0, so a run longer than a day is
        // capped by the scheduler's own 24-hour memory, not by the day).
        let mut calm_made: Vec<i64> = Vec::new();
        for (step, op) in ops {
            now += i64::from(step) * MIN;
            match op {
                Op::Heard(agent, kind) => s.heard(&format!("s{agent}"), heard_of(kind), now),
                Op::Slot => s.slot(now),
                Op::Away(a) => { away = a; s.set_away(a, now); }
                Op::Quiet(q) => {
                    quiet = q.map(|m| now + i64::from(m) * MIN);
                    s.set_quiet(quiet);
                }
                Op::Tick => {}
            }
            if let Some((at, _)) = s.due_at(0) {
                prop_assert!(!away, "never due while away");
                prop_assert!(quiet.is_none_or(|q| at >= q), "never inside quiet hours");
            }
            if let Some(due) = s.take(now, 0) {
                prop_assert!(due.start_ms <= due.end_ms);
                if let Some((end, _)) = last {
                    prop_assert_eq!(due.start_ms, end, "each window follows the last");
                    let least = match due.trigger {
                        Trigger::Important | Trigger::Returned => IMPORTANT_GAP_MS,
                        Trigger::Scheduled | Trigger::Progress => MIN_GAP_MS,
                    };
                    prop_assert!(due.end_ms - end >= least, "{:?} too soon", due.trigger);
                }
                if matches!(due.trigger, Trigger::Scheduled | Trigger::Progress) {
                    calm_made.push(due.end_ms);
                }
                last = Some((due.end_ms, due.trigger));
            }
        }
        for at in &calm_made {
            let within = calm_made.iter().filter(|t| **t <= *at && at - **t < 24 * 60 * MIN).count();
            prop_assert!(within <= cap as usize, "the cap holds for calm reports");
        }
    }
}

/// 0.5.7 (D-175): the night as the maintainer works. The last report
/// closes at 11:26 PM; the user leaves; agents work all night (a failure
/// at 2 AM among them) and the 9:00 time of day fires while they are
/// still away. Back at 6:30, inside quiet hours: the one report waits for
/// 7:00. Back at 9:40: it comes at once. Either way it is one report from
/// 11:26 PM to the return, with every agent of the night, and the next
/// waits for something new.
#[test]
fn a_night_away_is_one_report_from_the_last_one_to_the_return() {
    let night = |back: i64, quiet_until: Option<i64>| {
        let last = 23 * HOUR + 26 * MIN;
        let mut s = Scheduler::default();
        s.resume_from(Some(last));
        s.set_away(true, last + 30 * MIN);
        for (n, agent) in ["a", "b", "c", "d"].iter().enumerate() {
            let at = last + HOUR + i64::try_from(n).unwrap() * HOUR;
            s.heard(agent, Heard::Progress(POINTS_TURN), at);
        }
        s.heard("e", Heard::Stopped, 26 * HOUR);
        if back > 33 * HOUR {
            s.slot(33 * HOUR);
        }
        assert_eq!(s.due_at(24 * HOUR), None, "nothing written for no one");
        s.set_quiet(quiet_until.filter(|until| back < *until));
        s.set_away(false, back);
        let (due_at, trigger) = s.due_at(24 * HOUR).unwrap();
        // The runtime fires a due time already past at once.
        let at = due_at.max(back);
        assert_eq!(at, quiet_until.map_or(back, |until| back.max(until)));
        assert!(matches!(
            trigger,
            Trigger::Returned | Trigger::Important | Trigger::Scheduled
        ));
        if at > back {
            assert_eq!(s.take(back, 24 * HOUR), None, "quiet hours hold it");
        }
        let due = s.take(at, 24 * HOUR).unwrap();
        assert_eq!(due.start_ms, last, "from the last report on");
        assert_eq!(due.end_ms, at);
        assert_eq!(
            due.agents,
            ["a", "b", "c", "d", "e"],
            "the whole night in one"
        );
        assert_eq!(due.important, ["e"]);
        s.set_quiet(None);
        assert_eq!(s.due_at(24 * HOUR), None, "one report, not a dozen");
    };
    night(30 * HOUR + 30 * MIN, Some(31 * HOUR));
    night(33 * HOUR + 40 * MIN, Some(31 * HOUR));
}
