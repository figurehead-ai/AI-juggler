//! 0.5.5 J24 (the maintainer's 0.5.4 Nightly, honest usage): an Account's
//! week read "Hit its limit at 7:41 PM" five days after the hit, while the
//! Claude app said 30% used. The vendor had given the week back (its reset
//! unchanged) and Claude Code's `/usage` read 15% to 30% since, but inside
//! one window the highest reading stood. Shapes from the real readings
//! (read-only, 2026-12-03); every value here is invented.
//!
//! The rule now ([`current_reading`]): inside one window the highest
//! reading so far, a lagging source a point or two lower changing nothing,
//! until a newer reading says the use was taken back (room after a
//! used-up reading, or a drop of `EARLY_RESET_DROP` or more); a newer
//! reading of the app's meter stands as the app read it; the reading
//! returned is always one a source read, so it names its source.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    reason = "a test (QUALITY.md §2): its fixtures unwrap and panic on a broken setup"
)]

use juggler_core::model::Confidence;
use juggler_core::quota::{
    QuotaCap, QuotaSample, QuotaState, WindowKind, current_reading, evaluate_window,
    limit_reset_at, use_taken_back,
};

const NOW: i64 = 1_796_300_000_000;
const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;
const DAY: i64 = 24 * HOUR;
const WEEK: WindowKind = WindowKind::Weekly { anchor_ms: None };

fn reading(ts: i64, used_pct: f64, resets_at: i64) -> QuotaSample {
    QuotaSample {
        ts,
        used_pct,
        resets_at: Some(resets_at),
        confidence: Confidence::Measured,
        held_until: None,
    }
}

fn meter(ts: i64, used_pct: f64) -> QuotaSample {
    QuotaSample {
        ts,
        used_pct,
        resets_at: None,
        confidence: Confidence::Measured,
        held_until: None,
    }
}

fn weekly(samples: &[QuotaSample]) -> juggler_core::quota::WindowReading {
    evaluate_window(&[], samples, "acc", WEEK, QuotaCap::default(), NOW)
}

/// The real shape: the week used up on Saturday (the app's meter at 94,
/// 95, then 100; the hit, resetting Friday 7 AM), the meter at 0% the
/// next morning, then Claude Code's `/usage` at 15% to 30% with the same
/// reset (written a second early, as the vendor does at times).
fn the_reported_week() -> Vec<QuotaSample> {
    let reset = NOW + DAY - 88 * MIN;
    let saturday = NOW - 5 * DAY + 11 * HOUR;
    let mut samples = vec![
        meter(saturday - 3 * HOUR, 94.0),
        meter(saturday - 2 * HOUR, 95.0),
        reading(saturday - 52 * MIN, 100.0, reset),
        meter(saturday - 52 * MIN, 100.0),
        reading(saturday, 100.0, reset),
        meter(saturday + 11 * HOUR, 0.0),
    ];
    for (at, used) in [
        (NOW - 2 * DAY, 15.0),
        (NOW - DAY, 29.0),
        (NOW - 22 * MIN, 30.0),
        (NOW - 7 * MIN, 30.0),
    ] {
        samples.push(reading(at, used, reset - 1_000));
    }
    samples
}

#[test]
fn the_reported_week_reads_the_newer_30_percent_never_the_old_hit() {
    let samples = the_reported_week();
    let window = weekly(&samples);
    assert_eq!(window.state, QuotaState::Tracking);
    assert_eq!(window.percentage, Some(30.0));
    assert_eq!(
        window.measured_at,
        Some(NOW - 7 * MIN),
        "the newest check's age, so its source is named"
    );
    assert_eq!(window.resets_at, Some(NOW + DAY - 88 * MIN - 1_000));
}

#[test]
fn a_hit_past_its_reset_is_never_current() {
    let hit = reading(NOW - 6 * DAY, 100.0, NOW - HOUR);
    let window = weekly(&[hit]);
    assert_eq!(window.state, QuotaState::ResetSinceReading);
    assert_eq!(window.percentage, None);
    assert_eq!(window.resets_at, None);
    assert_eq!(window.last_used_pct, Some(100.0), "kept as history only");
}

#[test]
fn any_newer_reading_with_room_clears_a_hit() {
    let reset = NOW + 2 * DAY;
    // Even one point under: the newer reading says there's room.
    let window = weekly(&[
        reading(NOW - HOUR, 100.0, reset),
        reading(NOW - MIN, 98.0, reset),
    ]);
    assert_eq!(window.state, QuotaState::Tracking);
    assert_eq!(window.percentage, Some(98.0));
    // Still used up: still out, to its reset.
    let window = weekly(&[
        reading(NOW - HOUR, 100.0, reset),
        reading(NOW - MIN, 100.0, reset),
    ]);
    assert_eq!(window.state, QuotaState::Exhausted);
    assert_eq!(window.resets_at, Some(reset));
    // A reading OLDER than the hit changes nothing.
    let window = weekly(&[
        reading(NOW - 2 * HOUR, 40.0, reset),
        reading(NOW - HOUR, 100.0, reset),
    ]);
    assert_eq!(window.state, QuotaState::Exhausted);
}

#[test]
fn a_big_drop_with_the_same_reset_is_the_use_taken_back() {
    let reset = NOW + 3 * DAY;
    let samples = [
        reading(NOW - DAY, 80.0, reset),
        reading(NOW - MIN, 30.0, reset),
    ];
    assert_eq!(current_reading(&samples).unwrap().used_pct, 30.0);
    // A lagging source a point or two lower stays the same reading.
    let samples = [
        reading(NOW - 3 * MIN, 50.0, reset),
        reading(NOW - 2 * MIN, 51.0, reset),
        reading(NOW - MIN, 50.0, reset),
    ];
    let chosen = current_reading(&samples).unwrap();
    assert_eq!((chosen.used_pct, chosen.ts), (51.0, NOW - 2 * MIN));
    assert!(use_taken_back(100.0, 99.0));
    assert!(use_taken_back(60.0, 50.0));
    assert!(!use_taken_back(60.0, 51.0));
    assert!(!use_taken_back(99.6, 99.6), "rounds to used up both times");
}

/// The source rule: the newer reading wins and is the one returned (its
/// time names its source); the Claude app's own meter, when newer, stands
/// as the app read it over Claude Code's check, keeping the known reset.
#[test]
fn the_newer_source_wins_and_the_apps_meter_stands_as_read() {
    let reset = NOW + 3 * DAY;
    // Claude Code's check, then the app's meter a point lower.
    let samples = [
        reading(NOW - 20 * MIN, 30.0, reset),
        meter(NOW - 5 * MIN, 29.0),
    ];
    let chosen = current_reading(&samples).unwrap();
    assert_eq!(
        (chosen.ts, chosen.used_pct, chosen.resets_at),
        (NOW - 5 * MIN, 29.0, Some(reset))
    );
    // The meter, then Claude Code's newer check.
    let samples = [
        meter(NOW - 20 * MIN, 29.0),
        reading(NOW - 5 * MIN, 30.0, reset),
    ];
    let chosen = current_reading(&samples).unwrap();
    assert_eq!((chosen.ts, chosen.used_pct), (NOW - 5 * MIN, 30.0));
}

/// A session that ended at the week's limit waits to be resumed from when
/// the week was given back, not from the vendor's reset five days on.
#[test]
fn a_limit_taken_back_has_reset_for_the_sessions_it_stopped() {
    let samples = the_reported_week();
    let saturday = NOW - 5 * DAY + 11 * HOUR;
    let at = limit_reset_at(&[(WEEK, &samples[..])], saturday, NOW);
    assert_eq!(
        at,
        Some(saturday + 11 * HOUR),
        "the meter's 0% the next morning"
    );
    // Out now: no reset yet.
    let reset = NOW + DAY;
    let out = [reading(NOW - HOUR, 100.0, reset)];
    assert_eq!(limit_reset_at(&[(WEEK, &out[..])], NOW - HOUR, NOW), None);
}
