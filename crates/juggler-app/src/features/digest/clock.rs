//! The report's local clock (ADR-0042 §2.2 and §2.3): the local day's
//! start (the daily cap) and the end of quiet hours when now is inside
//! them, read fresh from the user's zone and Settings › Notifications.

use jiff::civil::Time;
use jiff::tz::TimeZone;

use crate::features::schedule::trigger::{CalendarRule, ClockTime, calendar_after, in_window};
use crate::features::schedule::trigger::{instant_of, local};
use crate::state::AppState;

/// The local facts the trigger state needs now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clock {
    /// The local day's start, epoch ms.
    pub day_start_ms: i64,
    /// When quiet hours end, while now is inside them (or the report's
    /// active hours begin, while now is outside them).
    pub quiet_until: Option<i64>,
    /// The report preferences' triggers and cap (ADR-0042 §6.1).
    pub prefs: super::scheduler::Prefs,
}

impl Clock {
    /// Now's facts in the user's zone with their quiet hours.
    #[must_use]
    pub fn now(state: &AppState, now_ms: i64) -> Self {
        let zone = crate::features::schedule::zone::local();
        let (quiet, prefs) = state.storage.lock().ok().map_or((None, None), |storage| {
            (
                Some(crate::settings_policy::quiet_hours(&storage)),
                crate::features::reports::prefs::read(&storage).ok(),
            )
        });
        let quiet = quiet.and_then(|hours| {
            let from = ClockTime::new(u8::try_from(hours.start).ok()?, 0);
            let until = ClockTime::new(u8::try_from(hours.end).ok()?, 0);
            Some((from, until))
        });
        let mut clock = Self::of(now_ms, &zone, quiet);
        if let Some(prefs) = prefs {
            clock.with_active(now_ms, &zone, prefs.active);
            clock.prefs = prefs.triggers;
        }
        clock
    }

    /// §2.3: outside the report's active hours nothing is written until
    /// they begin, as in quiet hours.
    pub fn with_active(
        &mut self,
        now_ms: i64,
        zone: &TimeZone,
        active: Option<(ClockTime, ClockTime)>,
    ) {
        let Some((from, until)) = active.filter(|(from, until)| from != until) else {
            return;
        };
        if in_window(now_ms, from, until, zone) {
            return;
        }
        let begins = calendar_after(&CalendarRule::Daily { at: from }, now_ms, zone);
        self.quiet_until = self.quiet_until.max(begins);
    }

    /// `now_ms`'s facts in `zone`, with quiet hours `from..until` (none, or
    /// equal ends: no quiet hours).
    #[must_use]
    pub fn of(now_ms: i64, zone: &TimeZone, quiet: Option<(ClockTime, ClockTime)>) -> Self {
        Self {
            prefs: super::scheduler::Prefs::default(),
            day_start_ms: day_start(now_ms, zone),
            quiet_until: quiet
                .filter(|(from, until)| from != until)
                .filter(|(from, until)| in_window(now_ms, *from, *until, zone))
                .and_then(|(_, until)| {
                    calendar_after(&CalendarRule::Daily { at: until }, now_ms, zone)
                }),
        }
    }
}

/// The start of `now_ms`'s local day in `zone` (`now_ms` itself when it
/// can't be read).
#[must_use]
pub fn day_start(now_ms: i64, zone: &TimeZone) -> i64 {
    local(now_ms, zone)
        .and_then(|dt| instant_of(dt.date().to_datetime(Time::midnight()), zone))
        .unwrap_or(now_ms)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test")]

    use super::*;

    const HOUR: i64 = 3_600_000;

    #[test]
    fn quiet_hours_across_midnight_end_at_their_end_and_the_day_starts_at_midnight() {
        let zone = TimeZone::UTC;
        let quiet = Some((ClockTime::new(22, 0), ClockTime::new(7, 0)));
        let night = Clock::of(10 * 24 * HOUR + 23 * HOUR, &zone, quiet);
        assert_eq!(night.quiet_until, Some(11 * 24 * HOUR + 7 * HOUR));
        assert_eq!(night.day_start_ms, 10 * 24 * HOUR);
        let early = Clock::of(11 * 24 * HOUR + 3 * HOUR, &zone, quiet);
        assert_eq!(early.quiet_until, Some(11 * 24 * HOUR + 7 * HOUR));
        let day = Clock::of(11 * 24 * HOUR + 9 * HOUR, &zone, quiet);
        assert_eq!(day.quiet_until, None);
        assert_eq!(Clock::of(3 * HOUR, &zone, None).quiet_until, None);
        // "No reports before 9": at 8 nothing until 9; at 10 nothing held.
        let active = Some((ClockTime::new(9, 0), ClockTime::new(19, 0)));
        let mut eight = Clock::of(11 * 24 * HOUR + 8 * HOUR, &zone, None);
        eight.with_active(11 * 24 * HOUR + 8 * HOUR, &zone, active);
        assert_eq!(eight.quiet_until, Some(11 * 24 * HOUR + 9 * HOUR));
        let mut ten = Clock::of(11 * 24 * HOUR + 10 * HOUR, &zone, None);
        ten.with_active(11 * 24 * HOUR + 10 * HOUR, &zone, active);
        assert_eq!(ten.quiet_until, None);
    }
}
