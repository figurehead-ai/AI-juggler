//! 0.5.7 (the Bot persona bank, `docs/qa/bot-personas/`): the five
//! personas' fixtures as seeded data, and the real-engine harness that
//! asks the bank's must-pass items and conversations against them.
//!
//! Each fixture follows its persona file's "Data setup" table, built
//! through the stores and commands the app itself writes with (sessions,
//! the conversation index, Apps, Accounts and their usage, pools, tasks,
//! Bot reports, memory, watches, reminders, settings). Generic names only;
//! everything lives in a temporary data folder.
//!
//! Time: 0.5.11 (D-200, the gate made reproducible): each fixture pins its
//! thread's clock and zone to its persona's "Now" ([`pin_clock`]): the
//! weekday, time and zone the persona file gives, in one fixed week
//! ([`WEEK_OF`]); the fixtures with no clock in their spec (the gate's,
//! the maintainer-shaped and the long-running ones) to [`RUN_CLOCK`].
//! Every time in the spec is placed the same distance from it, and the app
//! reads that clock, so two runs give the model the same requests. Each
//! fixture keeps an anchor per spec time ([`Fixture::anchors`]): the review
//! file prints the map from the spec's clock to the clock the run shows.
//!
//! What a store can't hold (or the app can't read) is not faked: it goes
//! into [`Fixture::notes`], which the review file prints with the persona.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test fixture: a failed seed step fails the run"
)]

#[cfg(test)]
mod ablation_tests;
#[cfg(test)]
mod answers_tests;
#[cfg(test)]
mod audit;
pub(crate) mod bank;
#[cfg(test)]
mod clock_tests;
mod devon;
#[cfg(test)]
mod dump;
#[cfg(test)]
mod first_minutes_tests;
mod gate;
#[cfg(test)]
mod guide_cases;
mod harness;
pub(crate) mod install;
#[cfg(test)]
mod item7;
/// What the window sends from a screen (AJ-E3888: the real-model memory
/// rows ask from their screens too).
pub(crate) use harness::here_of;
pub(crate) mod longrun;
pub(crate) mod maintainer;
mod maya;
pub(crate) mod memory_rows;
#[cfg(test)]
mod near_calibration;
mod priya;
mod rosa;
mod sam;
#[cfg(test)]
mod screen_counts_tests;
mod seed;
mod seed_more;

/// What each persona's fixture is written with.
mod prelude {
    pub(super) use super::seed::{AccountSpec, Runs, Seeder, SessionSpec};
    pub(super) use super::{DAY, Fixture, HOUR, MIN};
    pub(super) use crate::features::conversations::scan::State;
    pub(super) use juggler_core::model::SessionStatus;
    pub(super) use juggler_core::tasks::TaskStatus;
}

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::state::AppState;

/// One minute, in ms.
pub(crate) const MIN: i64 = 60_000;
/// One hour, in ms.
pub(crate) const HOUR: i64 = 60 * MIN;
/// One day, in ms.
pub(crate) const DAY: i64 = 24 * HOUR;

/// Noon, local, on the day `at` (epoch ms) falls on: where hits meant to
/// share a day go, so a run just before midnight can't split them over
/// two (0.5.10: a run at 23:42 counted Work's burst on 6 days, not 5).
pub(crate) fn midday_of(at: i64) -> i64 {
    jiff::Timestamp::from_millisecond(at)
        .ok()
        .and_then(|t| {
            t.to_zoned(crate::features::schedule::zone::local())
                .start_of_day()
                .ok()
        })
        .map_or(at - at.rem_euclid(DAY), |z| z.timestamp().as_millisecond())
        + 12 * HOUR
}

/// 0.5.11 (D-200): the Monday of the week every fixture's clock is pinned
/// in (a persona's "Tuesday 1:05 PM" is that week's Tuesday).
pub(crate) const WEEK_OF: (i16, i8, i8) = (2026, 12, 7);

/// 0.5.11 (D-200): the now of the fixtures whose spec names no clock (the
/// gate's first fixture, the maintainer-shaped and the long-running ones):
/// a weekday afternoon, outside quiet hours. The run facts give it (the
/// gate fixture's truth judges the time and the day by them).
pub(crate) const RUN_CLOCK: &str = "Wednesday 2:30 PM, Europe/London";

/// The instant `spec_now` names in [`WEEK_OF`] ("Tuesday 1:05 PM,
/// Europe/Lisbon": that Tuesday, 13:05 in Lisbon), epoch ms, and its zone;
/// [`RUN_CLOCK`]'s for a spec with no weekday, clock or zone.
pub(crate) fn pinned_now(spec_now: &str) -> (i64, String) {
    const DAYS: [&str; 7] = [
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ];
    let named = |spec: &str| -> Option<(i64, String)> {
        let lower = spec.to_ascii_lowercase();
        let day = DAYS
            .iter()
            .position(|d| lower.split_whitespace().any(|w| w == *d))?;
        let clock = seed::spec_clock(spec)?;
        let zone = spec.rsplit_once(',')?.1.trim().to_owned();
        let (y, m, d) = WEEK_OF;
        let date = jiff::civil::date(y, m, d)
            .checked_add(jiff::Span::new().days(i64::try_from(day).ok()?))
            .ok()?;
        let at = date
            .at(
                i8::try_from(clock / HOUR).ok()?,
                i8::try_from(clock % HOUR / MIN).ok()?,
                0,
                0,
            )
            .in_tz(&zone)
            .ok()?;
        Some((at.timestamp().as_millisecond(), zone))
    };
    named(spec_now)
        .or_else(|| named(RUN_CLOCK))
        .expect("the run's clock names a weekday, a time and a zone")
}

/// The pinned now of `spec_now` as the run facts and truth lines give it
/// ("Wed 9 Dec 2026 2:30 PM, Europe/London").
pub(crate) fn clock_words(spec_now: &str) -> String {
    let (at, zone) = pinned_now(spec_now);
    jiff::Timestamp::from_millisecond(at)
        .ok()
        .and_then(|t| t.in_tz(&zone).ok())
        .map(|z| format!("{}, {zone}", z.strftime("%a %-d %b %Y %-I:%M %p")))
        .unwrap_or_default()
}

/// Pins this thread's clock and zone to `spec_now` ([`pinned_now`]) while
/// the guard lives: what a fixture is built and asked under. With the
/// pinned instant: the fixture's now, every spec time placed from it.
pub(crate) fn pin_clock(spec_now: &str) -> (juggler_core::clock::Pinned, i64) {
    let (at, zone) = pinned_now(spec_now);
    (juggler_core::clock::pin(at, Some(&zone)), at)
}

/// A persona's seeded world.
pub(crate) struct Fixture {
    /// The persona's file name (`maya`, …).
    pub persona: &'static str,
    /// The spec's "Now" (as the persona file says it).
    pub spec_now: &'static str,
    /// The temporary folder everything lives in (kept while this lives).
    pub _dir: tempfile::TempDir,
    /// The app state over it.
    pub state: Arc<AppState>,
    /// The run's now, epoch ms (the spec's "Now").
    pub now: i64,
    /// Each spec time and where it landed, in seeding order.
    pub anchors: Vec<(String, i64)>,
    /// Session name → the id a Session page sends as its `about`.
    pub sessions: BTreeMap<String, String>,
    /// Pool name → its id.
    pub pools: BTreeMap<String, String>,
    /// How each record was seeded, and what couldn't be.
    pub notes: Vec<String>,
    /// 0.5.11 (D-200): the clock pinned while the fixture lives
    /// ([`pin_clock`]).
    pub _clock: juggler_core::clock::Pinned,
}

/// A fresh fixture for `persona` (`maya`, `devon`, `priya`, `rosa`,
/// `sam`, `maintainer`, `gate`, `longrun`); `None` for any other name.
pub(crate) fn fixture(persona: &str) -> Option<Fixture> {
    Some(match persona {
        "maya" => maya::build(),
        "devon" => devon::build(),
        "priya" => priya::build(),
        "rosa" => rosa::build(),
        "sam" => sam::build(),
        // 0.5.10 (AJ-E3888): the maintainer-shaped fixture of Bot memory
        // v2's gates, beside the five personas (never one of them).
        "maintainer" => maintainer::build(),
        // 0.5.11 (D-200): the gate's first fixture and the long-running
        // one, beside the personas.
        "gate" => gate::build(),
        "longrun" => longrun::build(),
        // 0.5.11: the install-shaped fixture, in a new conversation and
        // in its old one.
        "install" | "install_old" => install::build(if persona == "install" {
            "install"
        } else {
            "install_old"
        }),
        _ => return None,
    })
}

/// The five personas, in the bank's order.
pub(crate) const PERSONAS: [&str; 5] = ["maya", "devon", "priya", "rosa", "sam"];

/// 0.5.11 (D-200): every fixture the bank asks on, in its order: the five
/// personas, then the maintainer-shaped one, the gate's first fixture and
/// the long-running one; 0.5.11: the install-shaped one, in a new
/// conversation and in its old one.
pub(crate) const FIXTURES: [&str; 10] = [
    "maya",
    "devon",
    "priya",
    "rosa",
    "sam",
    "maintainer",
    "gate",
    "longrun",
    "install",
    "install_old",
];
